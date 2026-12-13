use std::time::SystemTime;

#[derive(Debug)]
pub struct Measurement {
    pub sensor: String,
    pub value: f32,
    pub unit: String,
    pub timestamp: SystemTime,
}