use loop_iter::{active_sensor_names, has_alert, sum_valid_readings, Reading};

fn sample_readings() -> Vec<Reading> {
    vec![
        Reading {
            sensor: "north".to_string(),
            value: 18,
            valid: true,
        },
        Reading {
            sensor: "south".to_string(),
            value: 99,
            valid: false,
        },
        Reading {
            sensor: "east".to_string(),
            value: 32,
            valid: true,
        },
        Reading {
            sensor: "west".to_string(),
            value: -5,
            valid: true,
        },
    ]
}

#[test]
fn filters_active_sensor_names_in_order() {
    let readings = sample_readings();
    assert_eq!(active_sensor_names(&readings, 18), vec!["north", "east"]);
    assert!(active_sensor_names(&readings, 40).is_empty());
}

#[test]
fn sums_only_valid_readings() {
    let readings = sample_readings();
    assert_eq!(sum_valid_readings(&readings), 45);
    assert_eq!(sum_valid_readings(&[]), 0);
}

#[test]
fn detects_alerts_above_threshold() {
    let readings = sample_readings();
    assert!(has_alert(&readings, 30));
    assert!(!has_alert(&readings, 32));
    assert!(!has_alert(&[], 0));
}
