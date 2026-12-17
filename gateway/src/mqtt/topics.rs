pub fn sensor_topic(sensor: &str) -> String {
    format!("industrial/sensors/{}", sensor.to_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_temperature_topic() {
        assert_eq!(
            sensor_topic("Temperature"),
            "industrial/sensors/temperature"
        );
    }

    #[test]
    fn generates_pressure_topic() {
        assert_eq!(sensor_topic("Pressure"), "industrial/sensors/pressure");
    }

    #[test]
    fn generates_humidity_topic() {
        assert_eq!(sensor_topic("Humidity"), "industrial/sensors/humidity");
    }
}
