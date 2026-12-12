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
    pub const CHARGING_ERROR: &str = "CHARGING_ERROR";
}

/// Values of [`ChargingStatus::charging_error_reason`](crate::ChargingStatus::charging_error_reason).
pub mod charging_error_reason {
    pub const OFF: &str = "OFF";
    pub const CHARGING_TO_DEPARTURE_TIME_FINISHED: &str = "CHARGING_TO_DEPARTURE_TIME_FINISHED";
    pub const IMMEDIATELY_CHARGING_FINISHED: &str = "IMMEDIATELY_CHARGING_FINISHED";
    pub const OPTIMISED_CHARGING_FINISHED: &str = "OPTIMISED_CHARGING_FINISHED";
    pub const CHARGING_TO_DEPARTURE_TIME_ACTIVE: &str = "CHARGING_TO_DEPARTURE_TIME_ACTIVE";
    pub const IMMEDIATELY_CHARGING_ACTIVE: &str = "IMMEDIATELY_CHARGING_ACTIVE";
    pub const OPTIMISED_CHARGING_ACTIVE: &str = "OPTIMISED_CHARGING_ACTIVE";
    pub const CHARGING_TO_DEPARTURE_TIME_WAITING: &str = "CHARGING_TO_DEPARTURE_TIME_WAITING";
    pub const OPTIMISED_CHARGING_WAITING: &str = "OPTIMISED_CHARGING_WAITING";
    pub const NO_GRID_VOLTAGE: &str = "NO_GRID_VOLTAGE";
    pub const ERROR_LOCK: &str = "ERROR_LOCK";
    pub const ERROR_CHARGING_SYSTEM: &str = "ERROR_CHARGING_SYSTEM";
    pub const INITIALIZATION_CHARGING_COMMUNICATION: &str = "INITIALIZATION_CHARGING_COMMUNICATION";
    pub const IMMEDIATELY_OPTIMISED_CHARGING_ACTIVE: &str = "IMMEDIATELY_OPTIMISED_CHARGING_ACTIVE";
    pub const IMMEDIATELY_OPTIMISED_CHARGING_FINISHED: &str =
        "IMMEDIATELY_OPTIMISED_CHARGING_FINISHED";
    pub const EMERGENCY_CHARGING: &str = "EMERGENCY_CHARGING";
    pub const CHARGING_INTERRUPT_BY_USER: &str = "CHARGING_INTERRUPT_BY_USER";
    pub const PLUG_RELEASABLE: &str = "PLUG_RELEASABLE";
}

/// Values of [`ChargingStatus::plug_connection_state`](crate::ChargingStatus::plug_connection_state).
pub mod plug_connection_state {
    pub const CONNECTED: &str = "CONNECTED";
    pub const DISCONNECTED: &str = "DISCONNECTED";
}

/// Values of [`ChargingStatus::plug_lock_state`](crate::ChargingStatus::plug_lock_state).
pub mod plug_lock_state {
    pub const LOCKED: &str = "LOCKED";
    pub const UNLOCKED: &str = "UNLOCKED";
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
