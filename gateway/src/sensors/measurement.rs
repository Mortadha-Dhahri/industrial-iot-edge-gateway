use std::time::SystemTime;

#[derive(Debug)]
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
}
