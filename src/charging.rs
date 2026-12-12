use crate::client::Client;
use crate::error::{Error, VehicleDataError};
use crate::models::Charging;
use crate::vehicle::Include;

/// Values of [`ChargingStatus::state`](crate::ChargingStatus::state).
pub mod charging_state {
    pub const READY_FOR_CHARGING: &str = "READY_FOR_CHARGING";
    pub const CONNECT_CABLE: &str = "CONNECT_CABLE";
    pub const CONSERVING: &str = "CONSERVING";
    pub const CHARGING: &str = "CHARGING";
    pub const DISCHARGING: &str = "DISCHARGING";
    pub const CHARGING_INTERRUPTED: &str = "CHARGING_INTERRUPTED";
}

/// Values of [`ChargingStatus::charge_type`](crate::ChargingStatus::charge_type).
pub mod charge_type {
    pub const AC: &str = "AC";
    pub const DC: &str = "DC";
    pub const OFF: &str = "OFF";
}

/// Values of [`ChargingTimer::type`](crate::ChargingTimer::type).
pub mod charging_timer_type {
    pub const ONE_OFF: &str = "ONE_OFF";
    pub const RECURRING: &str = "RECURRING";
}

/// Weekdays used by charging timers.
pub mod weekday {
    pub const MONDAY: &str = "MONDAY";
    pub const TUESDAY: &str = "TUESDAY";
    pub const WEDNESDAY: &str = "WEDNESDAY";
    pub const THURSDAY: &str = "THURSDAY";
    pub const FRIDAY: &str = "FRIDAY";
    pub const SATURDAY: &str = "SATURDAY";
    pub const SUNDAY: &str = "SUNDAY";
}

impl Client {
    /// Retrieves only the charging section for a vehicle.
    ///
    /// Returns [`Error::VehicleData`] if the API omits the section.
    pub fn charging(&self, vin: &str) -> Result<Charging, Error> {
        let response = self.vehicle(vin, &[Include::Charging])?;
        response.vehicle.charging.ok_or_else(|| {
            Error::VehicleData(VehicleDataError {
                include: Include::Charging,
                errors: response.errors,
            })
        })
    }
}
