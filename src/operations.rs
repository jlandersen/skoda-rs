use crate::client::Client;
use crate::error::{Error, VehicleDataError};
use crate::models::VehicleOperation;
use crate::vehicle::Include;

/// Values of [`VehicleOperation::name`](crate::VehicleOperation::name). They match
/// the operation IDs of the API's command endpoints, which this crate does not call.
pub mod operation {
    pub const START_CHARGING: &str = "startCharging";
    pub const STOP_CHARGING: &str = "stopCharging";
    pub const SET_CHARGING_CURRENT: &str = "setChargingCurrent";
    pub const SET_CHARGING_LIMIT: &str = "setChargingLimit";
    pub const SET_CHARGE_MODE: &str = "setChargeMode";
    pub const UPDATE_CHARGING_PROFILE: &str = "updateChargingProfile";
    pub const START_AIR_CONDITIONING: &str = "startAirConditioning";
    pub const STOP_AIR_CONDITIONING: &str = "stopAirConditioning";
    pub const START_AUXILIARY_HEATING: &str = "startAuxiliaryHeating";
    pub const STOP_AUXILIARY_HEATING: &str = "stopAuxiliaryHeating";
    pub const START_ACTIVE_VENTILATION: &str = "startActiveVentilation";
    pub const STOP_ACTIVE_VENTILATION: &str = "stopActiveVentilation";
}

/// Values of [`VehicleDependentParameter::name`](crate::VehicleDependentParameter::name).
pub mod vehicle_dependent_parameter {
    pub const TARGET_TEMPERATURE: &str = "targetTemperature";
    pub const START_MODE: &str = "startMode";
    pub const CHARGING_CURRENT: &str = "chargingCurrent";
    pub const MAX_CHARGING_CURRENT_AMPERE: &str = "maxChargingCurrentAmpere";
}

impl Client {
    /// Retrieves only the remote operations the vehicle supports.
    ///
    /// Returns [`Error::VehicleData`] if the API omits them.
    pub fn operations(&self, vin: &str) -> Result<Vec<VehicleOperation>, Error> {
        let response = self.vehicle(vin, &[Include::Operations])?;
        response.vehicle.operations.ok_or_else(|| {
            Error::VehicleData(VehicleDataError {
                include: Include::Operations,
                errors: response.errors,
            })
        })
    }
}
