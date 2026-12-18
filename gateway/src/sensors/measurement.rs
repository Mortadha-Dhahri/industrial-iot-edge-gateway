use chrono::{DateTime, SecondsFormat, Utc};
use serde::Serialize;
use std::time::SystemTime;

#[derive(Debug, Serialize)]
#[derive(Clone)]
pub struct Measurement {
    pub sensor: String,
    pub value: f32,
    pub unit: String,
    pub timestamp: SystemTime,
}

impl Measurement {
    pub fn is_valid(&self) -> bool {
        self.value.is_finite()
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        let timestamp: DateTime<Utc> = self.timestamp.into();
        let timestamp = timestamp.to_rfc3339_opts(SecondsFormat::Millis, true);

        serde_json::to_string(&serde_json::json!({
            "sensor": self.sensor,
            "value": self.value,
            "unit": self.unit,
            "timestamp": timestamp,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn measurement(value: f32) -> Measurement {
        Measurement {
            sensor: "TestSensor".to_string(),
            value,
            unit: "unit".to_string(),
            timestamp: SystemTime::now(),
        }
    }

    #[test]
    fn accepts_finite_values() {
        assert!(measurement(25.5).is_valid());
        assert!(measurement(0.0).is_valid());
        assert!(measurement(-10.0).is_valid());
    }

    #[test]
    fn rejects_non_finite_values() {
        assert!(!measurement(f32::NAN).is_valid());
        assert!(!measurement(f32::INFINITY).is_valid());
        assert!(!measurement(f32::NEG_INFINITY).is_valid());
    }

    use std::time::UNIX_EPOCH;

    #[test]
    fn serializes_measurement_to_json() {
        let measurement = Measurement {
            sensor: "Temperature".to_string(),
            value: 25.5,
            unit: "°C".to_string(),
            timestamp: UNIX_EPOCH,
        };

        let json = measurement.to_json().unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();

        assert_eq!(parsed["sensor"], "Temperature");
        assert_eq!(parsed["value"], 25.5);
        assert_eq!(parsed["unit"], "°C");
        assert_eq!(parsed["timestamp"], "1970-01-01T00:00:00.000Z");
    }
}
