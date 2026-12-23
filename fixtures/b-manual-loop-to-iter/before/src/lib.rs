#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reading {
    pub sensor: String,
    pub value: i32,
    pub valid: bool,
}

pub fn active_sensor_names(readings: &[Reading], min_value: i32) -> Vec<String> {
    let mut names = Vec::new();
    let mut i = 0;
    while i < readings.len() {
        let reading = &readings[i];
        if reading.valid {
            if reading.value >= min_value {
                names.push(reading.sensor.clone());
            }
        }
        i += 1;
    }
    names
}

pub fn sum_valid_readings(readings: &[Reading]) -> i64 {
    let mut total: i64 = 0;
    let mut idx = 0;
    while idx < readings.len() {
        if readings[idx].valid {
            total += i64::from(readings[idx].value);
        }
        idx += 1;
    }
    total
}

pub fn has_alert(readings: &[Reading], threshold: i32) -> bool {
    let mut found = false;
    let mut i = 0;
    while i < readings.len() {
        if readings[i].valid && readings[i].value > threshold {
            found = true;
            break;
        }
        i += 1;
    }
    found
}
