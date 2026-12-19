use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::thread;

use skoda::{
    ChargingCurrent, ChargingProfile, ChargingProfileSettings, Client, Error, Include,
    air_conditioning_state, charge_mode, charging_current, charging_error_reason, charging_state,
    operation, plug_connection_state, plug_lock_state, vehicle_dependent_parameter, vehicle_error,
};

const TEST_VIN: &str = "TMBJB9NY6RF123456";

#[derive(Debug, Clone)]
struct Request {
    method: String,
    target: String,
    headers: Vec<(String, String)>,
    body: String,
}

impl Request {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }

    fn query(&self) -> &str {
        self.target.split_once('?').map_or("", |(_, query)| query)
    }
}

struct Response {
    status: u16,
    headers: Vec<(&'static str, String)>,
    body: String,
}

impl Response {
    fn json(body: &str) -> Self {
        Response {
            status: 200,
            headers: Vec::new(),
            body: body.to_owned(),
        }
    }
}

struct TestServer {
    url: String,
    requests: Arc<Mutex<Vec<Request>>>,
}

impl TestServer {
    fn start(handler: impl Fn(&Request) -> Response + Send + 'static) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let requests = Arc::new(Mutex::new(Vec::new()));
        let recorded = Arc::clone(&requests);

        thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { continue };
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                let mut parts = line.split_whitespace();
                let method = parts.next().unwrap_or_default().to_owned();
                let target = parts.next().unwrap_or_default().to_owned();

                let mut headers = Vec::new();
                loop {
                    line.clear();
                    reader.read_line(&mut line).unwrap();
                    let trimmed = line.trim_end();
                    if trimmed.is_empty() {
                        break;
                    }
                    if let Some((name, value)) = trimmed.split_once(':') {
                        headers.push((name.trim().to_owned(), value.trim().to_owned()));
                    }
                }

                let length = headers
                    .iter()
                    .find(|(name, _)| name.eq_ignore_ascii_case("Content-Length"))
                    .map_or(0, |(_, value)| value.parse().unwrap());
                let mut body = vec![0; length];
                reader.read_exact(&mut body).unwrap();

                let request = Request {
                    method,
                    target,
                    headers,
                    body: String::from_utf8(body).unwrap(),
                };
                let response = handler(&request);
                recorded.lock().unwrap().push(request);

                let mut raw = format!(
                    "HTTP/1.1 {} Test\r\nContent-Length: {}\r\nConnection: close\r\n",
                    response.status,
                    response.body.len()
                );
                let has_content_type = response
                    .headers
                    .iter()
                    .any(|(name, _)| name.eq_ignore_ascii_case("Content-Type"));
                if !has_content_type {
                    raw.push_str("Content-Type: application/json\r\n");
                }
                for (name, value) in &response.headers {
                    raw.push_str(&format!("{name}: {value}\r\n"));
                }
                raw.push_str("\r\n");
                raw.push_str(&response.body);
                let _ = stream.write_all(raw.as_bytes());
            }
        });

        TestServer { url, requests }
    }

    fn client(&self) -> Client {
        Client::builder("test-api-key")
            .base_url(&self.url)
            .build()
            .unwrap()
    }

    fn requests(&self) -> Vec<Request> {
        self.requests.lock().unwrap().clone()
    }
}

const FULL_VEHICLE: &str = r#"{
    "vehicle": {
        "vin": "TMBJB9NY6RF123456",
        "name": "My Enyaq",
        "licensePlate": "AB 12345",
        "status": {
            "overall": {"doorsLocked":"YES","locked":"YES","doors":"CLOSED","windows":"CLOSED","lights":"OFF","reliableLockStatus":"LOCKED"},
            "detail": {"sunroof":"CLOSED","trunk":"CLOSED","bonnet":"CLOSED"},
            "carCapturedTimestamp": "2026-08-31T12:00:00Z"
        },
        "charging": {
            "isVehicleInSavedLocation": true,
            "status": {
                "state": "CHARGING_ERROR",
                "chargingErrorReason": "NO_GRID_VOLTAGE",
                "plugConnectionState": "CONNECTED",
                "plugLockState": "LOCKED",
                "chargeType": "AC",
                "chargePowerInKw": 11,
                "remainingTimeToFullyChargedInMinutes": 90,
                "fullyChargedAt": "2026-08-31T13:30:00Z",
                "battery": {"stateOfChargeInPercent":75,"remainingCruisingRangeInMeters":310000}
            },
            "settings": {"targetStateOfChargeInPercent":80,"maxChargeCurrentAc":"MAXIMUM","maxChargeCurrentAcAmpere":32}
        },
        "airConditioning": {
            "state": "OFF",
            "targetTemperature": {"value":21.5,"unit":"CELSIUS"},
            "airConditioningWithoutExternalPower": true,
            "windowHeating": {"enabled":false,"front":"OFF","rear":"OFF"}
        },
        "fuelStatus": {
            "carType":"HYBRID",
            "totalRangeInKm":520,
            "primaryEngineRange":{"engineType":"GASOLINE","currentFuelLevelInPercent":87,"remainingRangeInKm":350,"currentSoCInPercent":40}
        },
        "odometer":{"mileageInKm":12753},
        "parkingPosition":{"state":"PARKED","gpsCoordinates":{"latitude":37.4224428,"longitude":-122.0842467},"formattedAddress":"Prazska 4A"},
        "auxiliaryHeating":{"state":"OFF","startMode":"HEATING","durationInSeconds":600},
        "activeVentilation":{"state":"OFF","durationInSeconds":300},
        "chargingProfiles": {
            "profiles":[{
                "id":123456,
                "name":"Home",
                "settings":{"maxChargingCurrent":"MAXIMUM","minBatteryStateOfCharge":{"enabled":true,"minimumBatteryStateOfChargeInPercent":20}},
                "preferredChargingTimes":[{"id":1,"enabled":true,"startTime":"22:00","endTime":"06:00"}],
                "timers":[{"id":2,"enabled":true,"time":"07:30","type":"RECURRING","recurringOn":["MONDAY","FRIDAY"]}]
            }],
            "currentVehiclePositionProfile":{"id":123456,"name":"Home","targetStateOfChargeInPercent":80,"nextChargingTime":"22:00"}
        },
        "operations": [
            {"name":"startCharging","requiresSpin":false,"vehicleDependentParameters":[]},
            {"name":"startAuxiliaryHeating","requiresSpin":true,"vehicleDependentParameters":[{"name":"targetTemperature"},{"name":"startMode"}]}
        ]
    },
    "errors": [{"type":"RENDER_UNAVAILABLE","description":"The render could not be retrieved."}]
}"#;

#[test]
fn vehicle() {
    let server = TestServer::start(|_| Response {
        status: 200,
        headers: vec![
            ("X-API-Key-Expires-At", "2026-09-30T00:00:00Z".into()),
            ("RateLimit-Limit", "20".into()),
            ("RateLimit-Remaining", "19".into()),
            ("RateLimit-Reset", "3600".into()),
        ],
        body: FULL_VEHICLE.to_owned(),
    });

    let response = server.client().vehicle(TEST_VIN, &Include::ALL).unwrap();

    let requests = server.requests();
    assert_eq!(requests.len(), 1);
    let request = &requests[0];
    assert_eq!(request.method, "GET");
    assert!(
        request
            .target
            .starts_with(&format!("/api/v1/vehicles/{TEST_VIN}?"))
    );
    assert_eq!(
        request.query(),
        "include=info%2Cstatus%2CfuelStatus%2Codometer%2CparkingPosition%2CairConditioning%2CauxiliaryHeating%2CactiveVentilation%2Ccharging%2CchargingProfiles%2Coperations"
    );
    assert_eq!(request.header("X-API-Key"), Some("test-api-key"));
    assert_eq!(request.header("Authorization"), None);

    let vehicle = &response.vehicle;
    assert_eq!(vehicle.name.as_deref(), Some("My Enyaq"));
    assert_eq!(vehicle.status.as_ref().unwrap().overall.doors_locked, "YES");

    let charging_status = vehicle.charging.as_ref().unwrap().status.as_ref().unwrap();
    assert_eq!(
        charging_status.state.as_deref(),
        Some(charging_state::CHARGING_ERROR)
    );
    assert_eq!(
        charging_status.charging_error_reason.as_deref(),
        Some(charging_error_reason::NO_GRID_VOLTAGE)
    );
    assert_eq!(
        charging_status.plug_connection_state.as_deref(),
        Some(plug_connection_state::CONNECTED)
    );
    assert_eq!(
        charging_status.plug_lock_state.as_deref(),
        Some(plug_lock_state::LOCKED)
    );
    assert_eq!(charging_status.charge_power_in_kw, Some(11.0));
    assert_eq!(
        charging_status
            .battery
            .as_ref()
            .unwrap()
            .state_of_charge_in_percent,
        Some(75)
    );

    let air_conditioning = vehicle.air_conditioning.as_ref().unwrap();
    assert_eq!(
        air_conditioning.target_temperature.as_ref().unwrap().value,
        21.5
    );

    let engine = vehicle
        .fuel_status
        .as_ref()
        .unwrap()
        .primary_engine_range
        .as_ref()
        .unwrap();
    assert_eq!(engine.current_fuel_level_in_percent, Some(87.0));
    assert_eq!(engine.current_soc_in_percent, Some(40.0));

    assert_eq!(vehicle.odometer.as_ref().unwrap().mileage_in_km, 12753);
    let gps = vehicle
        .parking_position
        .as_ref()
        .unwrap()
        .gps_coordinates
        .as_ref()
        .unwrap();
    assert_eq!(gps.latitude, 37.4224428);
    assert_eq!(
        vehicle
            .auxiliary_heating
            .as_ref()
            .unwrap()
            .duration_in_seconds,
        Some(600)
    );
    assert_eq!(
        vehicle
            .active_ventilation
            .as_ref()
            .unwrap()
            .duration_in_seconds,
        Some(300)
    );

    let profiles = &vehicle.charging_profiles.as_ref().unwrap().profiles;
    assert_eq!(profiles.len(), 1);
    assert_eq!(profiles[0].preferred_charging_times.len(), 1);
    assert_eq!(
        profiles[0].timers[0].recurring_on.as_deref(),
        Some(&["MONDAY".to_owned(), "FRIDAY".to_owned()][..])
    );

    let operations = vehicle.operations.as_ref().unwrap();
    assert_eq!(operations.len(), 2);
    assert_eq!(operations[1].name, operation::START_AUXILIARY_HEATING);
    assert!(operations[1].requires_spin);
    assert_eq!(
        operations[1].vehicle_dependent_parameters[1].name,
        vehicle_dependent_parameter::START_MODE
    );

    assert_eq!(response.errors.len(), 1);
    assert_eq!(response.errors[0].r#type, vehicle_error::RENDER_UNAVAILABLE);

    assert_eq!(
        response.metadata.api_key_expires_at.as_deref(),
        Some("2026-09-30T00:00:00Z")
    );
    assert_eq!(
        response.metadata.rate_limit_remaining.as_deref(),
        Some("19")
    );
    assert_eq!(response.metadata.retry_after, None);
}

#[test]
fn vehicle_round_trips_to_api_json() {
    let server = TestServer::start(|_| Response::json(FULL_VEHICLE));
    let response = server.client().vehicle(TEST_VIN, &[]).unwrap();

    let expected: serde_json::Value = serde_json::from_str(FULL_VEHICLE).unwrap();
    let actual = serde_json::to_value(&response).unwrap();
    assert_eq!(
        actual["vehicle"]["chargingProfiles"],
        expected["vehicle"]["chargingProfiles"]
    );
    assert_eq!(actual["vehicle"]["status"], expected["vehicle"]["status"]);
    assert_eq!(
        actual["vehicle"]["operations"],
        expected["vehicle"]["operations"]
    );
    assert_eq!(actual["errors"], expected["errors"]);
}

#[test]
fn vehicle_without_includes() {
    let server = TestServer::start(|_| {
        Response::json(r#"{"vehicle":{"vin":"TMBJB9NY6RF123456"},"errors":[]}"#)
    });
    let response = server.client().vehicle(TEST_VIN, &[]).unwrap();

    assert_eq!(
        server.requests()[0].target,
        format!("/api/v1/vehicles/{TEST_VIN}")
    );
    assert_eq!(response.vehicle.vin.as_deref(), Some(TEST_VIN));
    assert!(response.errors.is_empty());
}

#[test]
fn vehicle_validates_vin() {
    let server = TestServer::start(|_| Response {
        status: 500,
        headers: Vec::new(),
        body: String::new(),
    });

    let err = server.client().vehicle("123", &[]).unwrap_err();
    assert!(matches!(err, Error::InvalidVin));
    assert!(err.to_string().contains("17 characters"));
    assert!(server.requests().is_empty());
}

#[test]
fn vehicle_does_not_follow_redirects() {
    let elsewhere =
        TestServer::start(|_| Response::json(r#"{"vehicle":{"vin":"TMBJB9NY6RF123456"}}"#));
    let target = elsewhere.url.clone();
    let server = TestServer::start(move |request| Response {
        status: 302,
        headers: vec![("Location", format!("{target}{}", request.target))],
        body: String::new(),
    });

    let err = server.client().vehicle(TEST_VIN, &[]).unwrap_err();
    let Error::Api(api_err) = err else {
        panic!("error = {err:?}, want Error::Api");
    };
    assert_eq!(api_err.status, 302);
    assert!(
        elsewhere.requests().is_empty(),
        "redirect target was contacted"
    );
}

#[test]
fn client_requires_api_key() {
    let err = Client::new("  ").unwrap_err();
    assert!(matches!(err, Error::MissingApiKey));
    assert!(err.to_string().contains("API key is required"));
}

#[test]
fn client_rejects_invalid_base_url() {
    let err = Client::builder("key")
        .base_url("not a url")
        .build()
        .unwrap_err();
    assert!(matches!(err, Error::InvalidBaseUrl(_)));
}

#[test]
fn api_error() {
    let server = TestServer::start(|_| Response {
        status: 429,
        headers: vec![
            ("Content-Type", "application/problem+json".into()),
            ("RateLimit-Limit", "20".into()),
            ("RateLimit-Remaining", "0".into()),
            ("RateLimit-Reset", "1800".into()),
            ("Retry-After", "1800".into()),
        ],
        body: r#"{
            "type":"https://public.api.connect.skoda-auto.cz/problems/rate-limit-exceeded",
            "title":"Too Many Requests",
            "status":429,
            "detail":"The API rate limit has been exceeded.",
            "instance":"/api/v1/vehicles/TMBJB9NY6RF123456"
        }"#
        .to_owned(),
    });

    let err = server.client().vehicle(TEST_VIN, &[]).unwrap_err();
    assert!(err.to_string().contains("API rate limit has been exceeded"));
    let Error::Api(api_err) = err else {
        panic!("error = {err:?}, want Error::Api");
    };
    assert_eq!(api_err.status, 429);
    let problem = api_err.problem.as_ref().unwrap();
    assert!(
        problem
            .r#type
            .as_deref()
            .unwrap()
            .ends_with("/rate-limit-exceeded")
    );
    assert_eq!(problem.status, Some(429));
    assert_eq!(api_err.metadata.retry_after.as_deref(), Some("1800"));
}

#[test]
fn convenience_reads() {
    let server = TestServer::start(|request| match request.query() {
        "include=charging" => Response::json(
            r#"{"vehicle":{"vin":"TMBJB9NY6RF123456","charging":{"isVehicleInSavedLocation":false,"status":{"state":"READY_FOR_CHARGING"}}}}"#,
        ),
        "include=airConditioning" => Response::json(
            r#"{"vehicle":{"vin":"TMBJB9NY6RF123456","airConditioning":{"state":"OFF"}}}"#,
        ),
        "include=operations" => Response::json(
            r#"{"vehicle":{"vin":"TMBJB9NY6RF123456","operations":[{"name":"stopCharging","requiresSpin":false,"vehicleDependentParameters":[]}]}}"#,
        ),
        query => panic!("unexpected query {query:?}"),
    });
    let client = server.client();

    let charging = client.charging(TEST_VIN).unwrap();
    assert_eq!(
        charging.status.unwrap().state.as_deref(),
        Some(charging_state::READY_FOR_CHARGING)
    );

    let air_conditioning = client.air_conditioning(TEST_VIN).unwrap();
    assert_eq!(air_conditioning.state, air_conditioning_state::OFF);

    let operations = client.operations(TEST_VIN).unwrap();
    assert_eq!(operations.len(), 1);
    assert_eq!(operations[0].name, operation::STOP_CHARGING);
}

#[test]
fn convenience_read_reports_partial_data_error() {
    let server = TestServer::start(|_| {
        Response::json(
            r#"{
                "vehicle":{"vin":"TMBJB9NY6RF123456"},
                "errors":[{"type":"CHARGING_UNSUPPORTED","description":"Charging is not supported."}]
            }"#,
        )
    });

    let err = server.client().charging(TEST_VIN).unwrap_err();
    let Error::VehicleData(data_err) = err else {
        panic!("error = {err:?}, want Error::VehicleData");
    };
    assert_eq!(data_err.include, Include::Charging);
    assert_eq!(data_err.errors.len(), 1);
    assert_eq!(
        data_err.errors[0].r#type,
        vehicle_error::CHARGING_UNSUPPORTED
    );
    assert!(
        data_err
            .to_string()
            .ends_with("charging data was omitted: CHARGING_UNSUPPORTED")
    );
}

fn accepted() -> Response {
    Response {
        status: 202,
        headers: vec![("RateLimit-Remaining", "17".into())],
        body: String::new(),
    }
}

#[test]
fn writes() {
    let profile = ChargingProfile {
        id: 123456,
        name: "Home".to_owned(),
        settings: ChargingProfileSettings {
            target_state_of_charge_in_percent: Some(90),
            ..Default::default()
        },
        ..Default::default()
    };
    type Write = Box<dyn Fn(&Client) -> Result<skoda::ResponseMetadata, Error>>;
    let cases: Vec<(Write, &str, &str)> = vec![
        (
            Box::new(|c| c.set_charge_mode(TEST_VIN, charge_mode::MANUAL)),
            "/charging/mode",
            r#"{"chargeMode":"MANUAL"}"#,
        ),
        (
            Box::new(|c| c.set_charging_limit(TEST_VIN, 80)),
            "/charging/limit",
            r#"{"targetStateOfChargeInPercent":80}"#,
        ),
        (
            Box::new(|c| {
                c.set_charging_current(
                    TEST_VIN,
                    &ChargingCurrent::Level(charging_current::REDUCED.to_owned()),
                )
            }),
            "/charging/current",
            r#"{"chargingCurrent":"REDUCED"}"#,
        ),
        (
            Box::new(|c| c.set_charging_current(TEST_VIN, &ChargingCurrent::MaxAmpere(10))),
            "/charging/current",
            r#"{"maxChargingCurrentAmpere":10}"#,
        ),
        (
            Box::new(move |c| c.update_charging_profile(TEST_VIN, &profile)),
            "/charging-profiles/123456",
            r#"{"id":123456,"name":"Home","preferredChargingTimes":[],"settings":{"targetStateOfChargeInPercent":90},"timers":[]}"#,
        ),
    ];

    for (call, path, body) in cases {
        let server = TestServer::start(|_| accepted());
        let metadata = call(&server.client()).unwrap();
        assert_eq!(metadata.rate_limit_remaining.as_deref(), Some("17"));

        let requests = server.requests();
        assert_eq!(requests.len(), 1);
        let request = &requests[0];
        assert_eq!(request.method, "PUT");
        assert_eq!(request.target, format!("/api/v1/vehicles/{TEST_VIN}{path}"));
        assert_eq!(request.header("X-API-Key"), Some("test-api-key"));
        assert_eq!(request.header("Content-Type"), Some("application/json"));
        let got: serde_json::Value = serde_json::from_str(&request.body).unwrap();
        let want: serde_json::Value = serde_json::from_str(body).unwrap();
        assert_eq!(got, want, "{path}");
    }
}

#[test]
fn write_rejected_by_vehicle() {
    let server = TestServer::start(|_| {
        Response {
        status: 422,
        headers: vec![("Content-Type", "application/problem+json".into())],
        body: r#"{"type":"https://public.api.connect.skoda-auto.cz/problems/operation-not-supported","title":"Unprocessable Entity","status":422,"detail":"The vehicle does not support the operation."}"#.to_owned(),
    }
    });

    let err = server
        .client()
        .set_charging_limit(TEST_VIN, 80)
        .unwrap_err();
    assert!(err.to_string().contains("does not support the operation"));
    let Error::Api(api_err) = err else {
        panic!("error = {err:?}, want Error::Api");
    };
    assert_eq!(api_err.status, 422);
}

#[test]
fn writes_validate_request() {
    let server = TestServer::start(|_| accepted());
    let client = server.client();

    assert!(matches!(
        client.set_charge_mode("123", charge_mode::MANUAL),
        Err(Error::InvalidVin)
    ));
    assert!(matches!(
        client.set_charge_mode(TEST_VIN, ""),
        Err(Error::InvalidRequest(_))
    ));
    for percent in [0, 101] {
        let err = client.set_charging_limit(TEST_VIN, percent).unwrap_err();
        assert!(err.to_string().contains("between 1 and 100"));
    }
    assert!(matches!(
        client.set_charging_current(TEST_VIN, &ChargingCurrent::Level(String::new())),
        Err(Error::InvalidRequest(_))
    ));
    assert!(server.requests().is_empty());
}
