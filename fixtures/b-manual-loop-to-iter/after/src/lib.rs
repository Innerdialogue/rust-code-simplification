#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reading {
    pub sensor: String,
    pub value: i32,
    pub valid: bool,
}

pub fn active_sensor_names(readings: &[Reading], min_value: i32) -> Vec<String> {
    readings
        .iter()
        .filter(|r| r.valid && r.value >= min_value)
        .map(|r| r.sensor.clone())
        .collect()
}

pub fn sum_valid_readings(readings: &[Reading]) -> i64 {
    readings
        .iter()
        .filter(|r| r.valid)
        .map(|r| i64::from(r.value))
        .sum()
}

pub fn has_alert(readings: &[Reading], threshold: i32) -> bool {
    readings
        .iter()
        .any(|r| r.valid && r.value > threshold)
}
