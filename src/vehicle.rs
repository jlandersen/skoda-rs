use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::client::{Client, ResponseMetadata};
use crate::error::Error;
use crate::models::{Vehicle, VehicleError};

/// A section of the vehicle response, used for the `include` query parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Include {
    Info,
    Status,
    FuelStatus,
    Odometer,
    ParkingPosition,
    AirConditioning,
    AuxiliaryHeating,
    ActiveVentilation,
    Charging,
    ChargingProfiles,
    Operations,
}

impl Include {
    pub const ALL: [Include; 11] = [
        Include::Info,
        Include::Status,
        Include::FuelStatus,
        Include::Odometer,
        Include::ParkingPosition,
        Include::AirConditioning,
        Include::AuxiliaryHeating,
        Include::ActiveVentilation,
        Include::Charging,
        Include::ChargingProfiles,
        Include::Operations,
    ];

    /// The value sent in the `include` query parameter.
    pub fn as_str(self) -> &'static str {
        match self {
            Include::Info => "info",
            Include::Status => "status",
            Include::FuelStatus => "fuelStatus",
            Include::Odometer => "odometer",
            Include::ParkingPosition => "parkingPosition",
            Include::AirConditioning => "airConditioning",
            Include::AuxiliaryHeating => "auxiliaryHeating",
            Include::ActiveVentilation => "activeVentilation",
            Include::Charging => "charging",
            Include::ChargingProfiles => "chargingProfiles",
            Include::Operations => "operations",
        }
    }
}

impl fmt::Display for Include {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Returned when parsing an unknown [`Include`] value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseIncludeError(pub String);

impl fmt::Display for ParseIncludeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid vehicle include {:?}", self.0)
    }
}

impl std::error::Error for ParseIncludeError {}

impl FromStr for Include {
    type Err = ParseIncludeError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Include::ALL
            .into_iter()
            .find(|include| include.as_str() == s)
            .ok_or_else(|| ParseIncludeError(s.to_owned()))
    }
}

/// Known values of [`VehicleError::type`](crate::VehicleError::type). The API adds
/// values over time.
pub mod vehicle_error {
    pub const RENDER_UNAVAILABLE: &str = "RENDER_UNAVAILABLE";
    pub const STATUS_UNSUPPORTED: &str = "VEHICLE_STATUS_UNSUPPORTED";
    pub const STATUS_DISABLED: &str = "VEHICLE_STATUS_DISABLED";
    pub const STATUS_UNAVAILABLE: &str = "VEHICLE_STATUS_UNAVAILABLE";
    pub const FUEL_STATUS_UNSUPPORTED: &str = "FUEL_STATUS_UNSUPPORTED";
    pub const FUEL_STATUS_DISABLED: &str = "FUEL_STATUS_DISABLED";
    pub const FUEL_STATUS_UNAVAILABLE: &str = "FUEL_STATUS_UNAVAILABLE";
    pub const ODOMETER_UNSUPPORTED: &str = "ODOMETER_UNSUPPORTED";
    pub const ODOMETER_DISABLED: &str = "ODOMETER_DISABLED";
    pub const ODOMETER_UNAVAILABLE: &str = "ODOMETER_UNAVAILABLE";
    pub const PARKING_POSITION_UNSUPPORTED: &str = "PARKING_POSITION_UNSUPPORTED";
    pub const PARKING_POSITION_DISABLED: &str = "PARKING_POSITION_DISABLED";
    pub const PARKING_POSITION_UNAVAILABLE: &str = "PARKING_POSITION_UNAVAILABLE";
    pub const AIR_CONDITIONING_UNSUPPORTED: &str = "AIR_CONDITIONING_UNSUPPORTED";
    pub const AIR_CONDITIONING_DISABLED: &str = "AIR_CONDITIONING_DISABLED";
    pub const AIR_CONDITIONING_UNAVAILABLE: &str = "AIR_CONDITIONING_UNAVAILABLE";
    pub const AUXILIARY_HEATING_UNSUPPORTED: &str = "AUXILIARY_HEATING_UNSUPPORTED";
    pub const AUXILIARY_HEATING_DISABLED: &str = "AUXILIARY_HEATING_DISABLED";
    pub const AUXILIARY_HEATING_UNAVAILABLE: &str = "AUXILIARY_HEATING_UNAVAILABLE";
    pub const ACTIVE_VENTILATION_UNSUPPORTED: &str = "ACTIVE_VENTILATION_UNSUPPORTED";
    pub const ACTIVE_VENTILATION_DISABLED: &str = "ACTIVE_VENTILATION_DISABLED";
    pub const ACTIVE_VENTILATION_UNAVAILABLE: &str = "ACTIVE_VENTILATION_UNAVAILABLE";
    pub const CHARGING_UNSUPPORTED: &str = "CHARGING_UNSUPPORTED";
    pub const CHARGING_DISABLED: &str = "CHARGING_DISABLED";
    pub const CHARGING_UNAVAILABLE: &str = "CHARGING_UNAVAILABLE";
    pub const CHARGING_PROFILES_UNSUPPORTED: &str = "CHARGING_PROFILES_UNSUPPORTED";
    pub const CHARGING_PROFILES_DISABLED: &str = "CHARGING_PROFILES_DISABLED";
    pub const CHARGING_PROFILES_UNAVAILABLE: &str = "CHARGING_PROFILES_UNAVAILABLE";
    pub const OPERATIONS_UNAVAILABLE: &str = "OPERATIONS_UNAVAILABLE";
}

/// The vehicle, the partial-data errors returned with it, and response metadata.
///
/// A non-empty `errors` list does not mean the request failed: it describes the
/// sections the API omitted.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VehicleResponse {
    pub vehicle: Vehicle,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub errors: Vec<VehicleError>,
    #[serde(skip)]
    pub metadata: ResponseMetadata,
}

impl Client {
    /// Returns vehicle information and the selected state sections for a VIN.
    /// An empty `includes` requests every section the vehicle supports.
    pub fn vehicle(&self, vin: &str, includes: &[Include]) -> Result<VehicleResponse, Error> {
        let mut path = vehicle_path(vin)?;
        if !includes.is_empty() {
            let values: Vec<&str> = includes.iter().map(|include| include.as_str()).collect();
            path.push_str("?include=");
            path.push_str(&values.join("%2C"));
        }

        let (mut response, metadata): (VehicleResponse, _) = self.get(&path)?;
        response.metadata = metadata;
        Ok(response)
    }
}

/// Validates the VIN and returns `/api/v1/vehicles/{vin}`.
pub(crate) fn vehicle_path(vin: &str) -> Result<String, Error> {
    if vin.chars().count() != 17 {
        return Err(Error::InvalidVin);
    }
    Ok(format!("/api/v1/vehicles/{}", escape_path_segment(vin)))
}

fn escape_path_segment(segment: &str) -> String {
    let mut escaped = String::with_capacity(segment.len());
    for byte in segment.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            escaped.push(byte as char);
        } else {
            escaped.push_str(&format!("%{byte:02X}"));
        }
    }
    escaped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn include_round_trips() {
        for include in Include::ALL {
            assert_eq!(include.as_str().parse::<Include>(), Ok(include));
        }
        assert!("unknown".parse::<Include>().is_err());
    }

    #[test]
    fn escapes_path_segment() {
        assert_eq!(
            escape_path_segment("TMBJB9NY6RF123456"),
            "TMBJB9NY6RF123456"
        );
        assert_eq!(escape_path_segment("a/b?c d"), "a%2Fb%3Fc%20d");
    }
}
