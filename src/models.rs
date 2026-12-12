//! Response models for `GET /api/v1/vehicles/{vin}`.
//!
//! These mirror the `getVehicle` schemas in the pinned official schema,
//! `api/openapi.json`. Keep them in step with the schema when it changes. Timestamps are kept as the ISO 8601 strings the
//! API returns. Every struct decodes leniently: a missing field takes its default.

use serde::{Deserialize, Serialize};

/// The vehicle and its current state.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Vehicle {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_ventilation: Option<ActiveVentilation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub air_conditioning: Option<AirConditioning>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auxiliary_heating: Option<AuxiliaryHeating>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub charging: Option<Charging>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub charging_profiles: Option<ChargingProfiles>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fuel_status: Option<FuelStatus>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub license_plate: Option<String>,
    /// User-defined vehicle name, or the model name when the user has not named it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub odometer: Option<Odometer>,
    /// Remote operations the vehicle supports. Omitted, with an
    /// `OPERATIONS_UNAVAILABLE` error, when they could not be determined.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operations: Option<Vec<VehicleOperation>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parking_position: Option<ParkingPosition>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub render_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<VehicleStatus>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vin: Option<String>,
}

/// A part of the vehicle data that could not be retrieved, is not supported, or is
/// currently disabled. See [`vehicle_error`](crate::vehicle_error) for known types.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct VehicleError {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub r#type: String,
}

/// The aggregated and detailed state of doors, windows, and lights.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct VehicleStatus {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub car_captured_timestamp: Option<String>,
    pub detail: VehicleStatusDetail,
    pub overall: OverallVehicleStatus,
}

/// Aggregated door, window, lock, and light states.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct OverallVehicleStatus {
    pub doors: String,
    pub doors_locked: String,
    pub lights: String,
    pub locked: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reliable_lock_status: Option<String>,
    pub windows: String,
}

/// Individual body-opening states.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct VehicleStatusDetail {
    pub bonnet: String,
    pub sunroof: String,
    pub trunk: String,
}

/// Fuel, charge, and range values for one engine.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct EngineRange {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_fuel_level_in_percent: Option<f32>,
    #[serde(
        rename = "currentSoCInPercent",
        skip_serializing_if = "Option::is_none"
    )]
    pub current_soc_in_percent: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub engine_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remaining_range_in_km: Option<f32>,
}

/// Fuel and range data for a combustion or hybrid vehicle.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct FuelStatus {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ad_blue_range: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub car_captured_timestamp: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub car_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_engine_range: Option<EngineRange>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secondary_engine_range: Option<EngineRange>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_range_in_km: Option<f32>,
}

/// The vehicle mileage.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Odometer {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub car_captured_timestamp: Option<String>,
    pub mileage_in_km: i64,
}

/// The vehicle's last known parking position. While the vehicle is in motion only
/// `state` is set.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ParkingPosition {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub formatted_address: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gps_coordinates: Option<GpsCoordinates>,
    pub state: String,
}

/// Latitude and longitude in decimal degrees.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct GpsCoordinates {
    pub latitude: f64,
    pub longitude: f64,
}

/// A cabin temperature and its unit.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TargetTemperature {
    pub unit: String,
    pub value: f64,
}

/// The electric window-heating state.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct WindowHeating {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub front: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rear: Option<String>,
}

/// The air-conditioning state and settings.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AirConditioning {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub air_conditioning_at_unlock: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub air_conditioning_without_external_power: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub car_captured_timestamp: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimated_reach_of_target_temperature_at: Option<String>,
    /// See [`air_conditioning_state`](crate::air_conditioning_state).
    pub state: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_temperature: Option<TargetTemperature>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_heating: Option<WindowHeating>,
}

/// The auxiliary heater state and settings.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AuxiliaryHeating {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub car_captured_timestamp: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_in_seconds: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimated_reach_of_target_temperature_at: Option<String>,
    /// See [`auxiliary_heating_start_mode`](crate::auxiliary_heating_start_mode).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_mode: Option<String>,
    /// See [`auxiliary_heating_state`](crate::auxiliary_heating_state).
    pub state: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_temperature: Option<TargetTemperature>,
}

/// The active ventilation state and duration.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ActiveVentilation {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub car_captured_timestamp: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_in_seconds: Option<i32>,
    /// See [`active_ventilation_state`](crate::active_ventilation_state).
    pub state: String,
}

/// Charging and battery status for a vehicle.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Charging {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub car_captured_timestamp: Option<String>,
    pub is_vehicle_in_saved_location: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settings: Option<ChargingSettings>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ChargingStatus>,
}

/// The current high-voltage battery state.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ChargingBattery {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remaining_cruising_range_in_meters: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state_of_charge_in_percent: Option<i32>,
}

/// The current charging status.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ChargingStatus {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub battery: Option<ChargingBattery>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub charge_power_in_kw: Option<f64>,
    /// Set only when `state` is `CHARGING_ERROR` and the vehicle reports a cause.
    /// See [`charging_error_reason`](crate::charging_error_reason).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub charging_error_reason: Option<String>,
    /// See [`charge_type`](crate::charge_type).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub charge_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub charging_rate_in_kilometers_per_hour: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fully_charged_at: Option<String>,
    /// See [`plug_connection_state`](crate::plug_connection_state).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plug_connection_state: Option<String>,
    /// See [`plug_lock_state`](crate::plug_lock_state).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plug_lock_state: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remaining_time_to_fully_charged_in_minutes: Option<i32>,
    /// See [`charging_state`](crate::charging_state). Omitted when the vehicle
    /// reports a combination with no published name: treat that as unknown, and
    /// read `plug_connection_state` to tell whether the cable is plugged in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
}

/// The vehicle's charging configuration.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ChargingSettings {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_unlock_plug_when_charged: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub available_charge_modes: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub battery_care_mode_target_value_in_percent: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub charging_care_mode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_charge_current_ac: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_charge_current_ac_ampere: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preferred_charge_mode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_state_of_charge_in_percent: Option<i32>,
}

/// All saved charging locations for a vehicle.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ChargingProfiles {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub car_captured_timestamp: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_vehicle_position_profile: Option<CurrentVehiclePositionProfile>,
    pub profiles: Vec<ChargingProfile>,
}

/// A saved charging location and its schedule.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ChargingProfile {
    pub id: i64,
    pub name: String,
    pub preferred_charging_times: Vec<ChargingTime>,
    pub settings: ChargingProfileSettings,
    pub timers: Vec<ChargingTimer>,
}

/// Settings for a saved charging location.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ChargingProfileSettings {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_unlock_plug_when_charged: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_charging_current: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_battery_state_of_charge: Option<MinBatteryStateOfCharge>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_state_of_charge_in_percent: Option<i32>,
}

/// Immediate charging below a battery threshold.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct MinBatteryStateOfCharge {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum_battery_state_of_charge_in_percent: Option<i32>,
}

/// A preferred charging time window (`HH:mm`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ChargingTime {
    pub enabled: bool,
    pub end_time: String,
    pub id: i64,
    pub start_time: String,
}

/// A one-off or recurring charging timer.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ChargingTimer {
    pub enabled: bool,
    pub id: i64,
    /// Weekday of a one-off timer. See [`weekday`](crate::weekday).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub one_off_day: Option<String>,
    /// Weekdays a recurring timer repeats on. See [`weekday`](crate::weekday).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recurring_on: Option<Vec<String>>,
    /// Start time in `HH:mm`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time: Option<String>,
    /// See [`charging_timer_type`](crate::charging_timer_type).
    pub r#type: String,
}

/// The saved location containing the vehicle.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct CurrentVehiclePositionProfile {
    pub id: i64,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_charging_time: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_state_of_charge_in_percent: Option<i32>,
}

/// A remote operation the vehicle supports. A listed operation may still be
/// rejected, for example while the vehicle is in workshop mode.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct VehicleOperation {
    /// See [`operation`](crate::operation).
    pub name: String,
    /// Whether a request for the operation must carry the user's S-PIN.
    pub requires_spin: bool,
    /// Request fields of the operation that this vehicle supports.
    pub vehicle_dependent_parameters: Vec<VehicleDependentParameter>,
}

/// A request field of an operation that the vehicle supports.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct VehicleDependentParameter {
    /// See [`vehicle_dependent_parameter`](crate::vehicle_dependent_parameter).
    pub name: String,
}

/// An RFC 9457 error response from the public API.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ProblemDetail {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instance: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
}
