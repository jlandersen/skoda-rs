use crate::client::Client;
use crate::error::{Error, VehicleDataError};
use crate::models::AirConditioning;
use crate::vehicle::Include;

/// Values of [`AirConditioning::state`](crate::AirConditioning::state).
pub mod air_conditioning_state {
    pub const COOLING: &str = "COOLING";
    pub const HEATING: &str = "HEATING";
    pub const HEATING_AUXILIARY: &str = "HEATING_AUXILIARY";
    pub const OFF: &str = "OFF";
    pub const VENTILATION: &str = "VENTILATION";
    pub const COMPLETED: &str = "COMPLETED";
    pub const UNKNOWN: &str = "UNKNOWN";
    pub const UNSUPPORTED: &str = "UNSUPPORTED";
}

/// Values of [`AuxiliaryHeating::state`](crate::AuxiliaryHeating::state).
pub mod auxiliary_heating_state {
    pub use super::air_conditioning_state::*;
    pub const PREHEATING: &str = "PREHEATING";
}

/// Values of [`ActiveVentilation::state`](crate::ActiveVentilation::state).
pub mod active_ventilation_state {
    pub const OFF: &str = "OFF";
    pub const PREHEATING: &str = "PREHEATING";
    pub const VENTILATION: &str = "VENTILATION";
    pub const UNKNOWN: &str = "UNKNOWN";
    pub const UNSUPPORTED: &str = "UNSUPPORTED";
}

/// Values of [`AuxiliaryHeating::start_mode`](crate::AuxiliaryHeating::start_mode).
pub mod auxiliary_heating_start_mode {
    pub const HEATING: &str = "HEATING";
    pub const VENTILATION: &str = "VENTILATION";
}

impl Client {
    /// Retrieves only the air-conditioning section for a vehicle.
    ///
    /// Returns [`Error::VehicleData`] if the API omits the section.
    pub fn air_conditioning(&self, vin: &str) -> Result<AirConditioning, Error> {
        let response = self.vehicle(vin, &[Include::AirConditioning])?;
        response.vehicle.air_conditioning.ok_or_else(|| {
            Error::VehicleData(VehicleDataError {
                include: Include::AirConditioning,
                errors: response.errors,
            })
        })
    }
}
