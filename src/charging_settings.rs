//! Writes that change the vehicle's charging settings.
//!
//! Each call wakes the vehicle, which drains its 12V battery, and counts against
//! the API key's rate limit. A call returns when the API has accepted the request
//! (`202 Accepted`), not when the vehicle has applied it: read the vehicle again
//! later to confirm.

use serde_json::json;

use crate::client::{Client, ResponseMetadata};
use crate::error::Error;
use crate::models::ChargingProfile;
use crate::vehicle::vehicle_path;

/// Values for [`Client::set_charge_mode`].
pub mod charge_mode {
    pub const MANUAL: &str = "MANUAL";
    pub const TIMER: &str = "TIMER";
    pub const TIMER_CHARGING_WITH_CLIMATISATION: &str = "TIMER_CHARGING_WITH_CLIMATISATION";
    pub const PREFERRED_CHARGING_TIMES: &str = "PREFERRED_CHARGING_TIMES";
    pub const ONLY_OWN_CURRENT: &str = "ONLY_OWN_CURRENT";
    pub const IMMEDIATE_DISCHARGING: &str = "IMMEDIATE_DISCHARGING";
    pub const HOME_STORAGE_CHARGING: &str = "HOME_STORAGE_CHARGING";
}

/// Values for [`ChargingCurrent::Level`] and
/// [`ChargingProfileSettings::max_charging_current`](crate::ChargingProfileSettings::max_charging_current).
pub mod charging_current {
    pub const REDUCED: &str = "REDUCED";
    pub const MAXIMUM: &str = "MAXIMUM";
}

/// A charging current for [`Client::set_charging_current`]. Use the variant the
/// vehicle's `setChargingCurrent` operation lists in its vehicle-dependent
/// parameters: `chargingCurrent` for [`Level`](Self::Level),
/// `maxChargingCurrentAmpere` for [`MaxAmpere`](Self::MaxAmpere).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChargingCurrent {
    /// A level. See [`charging_current`].
    Level(String),
    /// A maximum in amperes. The API allows 5, 10, 13, and 32.
    MaxAmpere(i32),
}

impl Client {
    /// Changes the vehicle's charge mode. See [`charge_mode`] for values.
    pub fn set_charge_mode(&self, vin: &str, mode: &str) -> Result<ResponseMetadata, Error> {
        let path = vehicle_path(vin)? + "/charging/mode";
        if mode.is_empty() {
            return Err(Error::InvalidRequest("charge mode is required".to_owned()));
        }
        self.put(&path, &json!({ "chargeMode": mode }))
    }

    /// Sets the target state of charge. Vehicles typically accept 50 to 100 in
    /// steps of 10 and reject other values.
    pub fn set_charging_limit(
        &self,
        vin: &str,
        target_state_of_charge_in_percent: u8,
    ) -> Result<ResponseMetadata, Error> {
        let path = vehicle_path(vin)? + "/charging/limit";
        if !(1..=100).contains(&target_state_of_charge_in_percent) {
            return Err(Error::InvalidRequest(
                "charging limit must be between 1 and 100 percent".to_owned(),
            ));
        }
        self.put(
            &path,
            &json!({ "targetStateOfChargeInPercent": target_state_of_charge_in_percent }),
        )
    }

    /// Sets the charging current, either as a level or as a maximum in amperes,
    /// depending on what the vehicle supports.
    pub fn set_charging_current(
        &self,
        vin: &str,
        current: &ChargingCurrent,
    ) -> Result<ResponseMetadata, Error> {
        let path = vehicle_path(vin)? + "/charging/current";
        let body = match current {
            ChargingCurrent::Level(level) if level.is_empty() => {
                return Err(Error::InvalidRequest(
                    "charging current level is required".to_owned(),
                ));
            }
            ChargingCurrent::Level(level) => json!({ "chargingCurrent": level }),
            ChargingCurrent::MaxAmpere(ampere) => json!({ "maxChargingCurrentAmpere": ampere }),
        };
        self.put(&path, &body)
    }

    /// Replaces a saved charging profile. The vehicle applies the profile as a
    /// whole, so pass the complete profile as returned by
    /// [`vehicle`](Self::vehicle) with [`Include::ChargingProfiles`](crate::Include::ChargingProfiles),
    /// with the desired fields changed. The profile's `id` selects which profile
    /// is updated.
    pub fn update_charging_profile(
        &self,
        vin: &str,
        profile: &ChargingProfile,
    ) -> Result<ResponseMetadata, Error> {
        let path = format!("{}/charging-profiles/{}", vehicle_path(vin)?, profile.id);
        self.put(&path, profile)
    }
}
