//! Read-only client for the official [MySkoda Public API](https://public.api.connect.skoda-auto.cz/docs).
//!
//! ```no_run
//! use skoda::{Client, Include};
//!
//! let client = Client::new("your-api-key")?;
//! let response = client.vehicle("TMBJB9NY6RF123456", &[Include::Info, Include::Charging])?;
//!
//! if let Some(name) = &response.vehicle.name {
//!     println!("{name}");
//! }
//! if let Some(state) = response.vehicle.charging.as_ref().and_then(|c| c.status.as_ref()).and_then(|s| s.state.as_deref()) {
//!     println!("{state}");
//! }
//! println!("requests remaining: {:?}", response.metadata.rate_limit_remaining);
//! for partial_err in &response.errors {
//!     println!("{}", partial_err.r#type);
//! }
//! # Ok::<(), skoda::Error>(())
//! ```
//!
//! Besides reading, the client can change charging settings (see
//! [`Client::set_charging_limit`] and its siblings). It never sends start/stop
//! commands, and it never follows redirects, so the API key cannot leak to
//! another host.

mod air_conditioning;
mod charging;
mod charging_settings;
mod client;
mod error;
mod models;
mod operations;
mod vehicle;

pub use air_conditioning::{
    active_ventilation_state, air_conditioning_state, auxiliary_heating_start_mode,
    auxiliary_heating_state,
};
pub use charging::{
    charge_type, charging_error_reason, charging_state, charging_timer_type, plug_connection_state,
    plug_lock_state, weekday,
};
pub use charging_settings::{ChargingCurrent, charge_mode, charging_current};
pub use client::{Client, ClientBuilder, DEFAULT_BASE_URL, ResponseMetadata};
pub use error::{ApiError, Error, VehicleDataError};
pub use models::*;
pub use operations::{operation, vehicle_dependent_parameter};
pub use vehicle::{Include, ParseIncludeError, VehicleResponse, vehicle_error};
