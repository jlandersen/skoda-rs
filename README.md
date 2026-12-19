# skoda-rs

A Rust client and CLI for the official [MySkoda Public API](https://public.api.connect.skoda-auto.cz/docs). The crate is named `skoda`. It is a port of [go-skoda](https://github.com/jlandersen/go-skoda) and has the same scope.

- API-key authentication. Redirects are never followed, so the key cannot be sent to another host.
- Full vehicle state: doors, windows, lights, fuel, odometer, parking position, climate, charging, charging profiles, and supported remote operations.
- Selective reads through the `include` parameter.
- Partial-data errors and API-key/rate-limit response headers.
- Charging settings: charge mode, charging limit, charging current, and charging profiles.
- No start/stop commands. It never starts charging, climate, heating, or ventilation.

The client is blocking and uses [ureq](https://crates.io/crates/ureq) with rustls. The only other dependencies are `serde` and `serde_json`.

## API key

Create an API key in the MySkoda app. Keys are restricted to the vehicles selected when they are created, and they expire. The API returns the expiry in `X-API-Key-Expires-At`, available as `metadata.api_key_expires_at`.

The public API has no garage or vehicle-list endpoint. Keep the VINs you selected for the key.

## Installation

```toml
[dependencies]
skoda = { git = "https://github.com/jlandersen/skoda-rs" }
```

## Library usage

```rust
use skoda::{Client, Include};

fn main() -> Result<(), skoda::Error> {
    let client = Client::new("your-api-key")?;
    let response = client.vehicle("TMBJB9NY6RF123456", &[Include::Info, Include::Charging])?;

    if let Some(name) = &response.vehicle.name {
        println!("{name}");
    }
    if let Some(state) = response
        .vehicle
        .charging
        .as_ref()
        .and_then(|charging| charging.status.as_ref())
        .and_then(|status| status.state.as_deref())
    {
        println!("{state}");
    }
    println!("requests remaining: {:?}", response.metadata.rate_limit_remaining);

    for partial_err in &response.errors {
        println!("{}", partial_err.r#type);
    }
    Ok(())
}
```

Pass an empty slice to request all supported data. The API currently permits 20 requests per hour for each key. Read `response.metadata` instead of assuming that limit.

`Client::charging`, `Client::air_conditioning`, and `Client::operations` request only their section and return `Error::VehicleData` if the API omits it.

Enum-like values (charging state, air-conditioning state, partial-data error types) are string constants in modules such as `skoda::charging_state` and `skoda::vehicle_error`. The API adds values over time, so always handle unknown strings.

## Changing charging settings

```rust
let metadata = client.set_charging_limit("TMBJB9NY6RF123456", 80)?;
println!("requests remaining: {:?}", metadata.rate_limit_remaining);
```

`set_charge_mode`, `set_charging_limit`, `set_charging_current`, and `update_charging_profile` change the vehicle's charging settings. Each call wakes the vehicle, which drains its 12V battery, and counts against the rate limit. A call returns when the API accepts the request, not when the vehicle has applied it, so read the vehicle again later to confirm.

`set_charging_current` takes a `ChargingCurrent`: either `Level` (see `skoda::charging_current`) or `MaxAmpere`. Which one a vehicle accepts is listed in the `vehicle_dependent_parameters` of its `setChargingCurrent` operation, from `Client::operations`. `update_charging_profile` replaces the whole profile, so start from the profile returned with `Include::ChargingProfiles` and change only what you need.

## Models

The response models in `src/models.rs` are written by hand from the official schema, pinned in `api/openapi.json`. Timestamps are kept as the ISO 8601 strings the API returns.

To update, download the current schema and update the models to match:

```sh
curl -fsSL https://public.api.connect.skoda-auto.cz/v3/api-docs -o api/openapi.json
```

## CLI

```sh
cargo install --git https://github.com/jlandersen/skoda-rs

export SKODA_API_KEY=your-api-key
export SKODA_VIN=TMBJB9NY6RF123456

skoda vehicle
skoda charging
skoda ac --vin=TMBJB9NY6RF123456
skoda operations

skoda set-charge-limit --percent=80
skoda set-charge-mode --mode=MANUAL
skoda set-charging-current --current=REDUCED
skoda update-charging-profile --file=profile.json
```

## Development

```sh
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

## Disclaimer

This project is not affiliated with, endorsed by, or associated with Skoda Auto or any of its subsidiaries.

Use this project at your own risk. Ensure compliance with Skoda Auto's terms of service and applicable laws.

## License

[MIT](LICENSE)
