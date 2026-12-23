use serde::{Deserialize, Serialize};

use std::error::Error;
use std::fs;
use std::path::Path;

#[derive(Debug, Serialize, Deserialize)]
pub struct DeviceState {
    pub active_slot: String,
    pub firmware_version: String,
}

impl DeviceState {
    pub fn inactive_slot(&self) -> &str {
        match self.active_slot.as_str() {
            "A" => "B",
            "B" => "A",
            _ => panic!("Invalid active firmware slot"),
        }
    }
}

impl DeviceState {
    pub fn load(path: &Path) -> Result<Self, Box<dyn Error>> {
        let contents = fs::read_to_string(path)?;
        Ok(serde_json::from_str(&contents)?)
    }

    pub fn save(&self, path: &Path) -> Result<(), Box<dyn Error>> {
        let contents = serde_json::to_string_pretty(self)?;

        let temporary_path = path.with_extension("json.tmp");

        std::fs::write(&temporary_path, contents)?;
        std::fs::rename(&temporary_path, path)?;

        Ok(())
    }

    pub fn validate(&self) -> Result<(), Box<dyn Error>> {
        if self.active_slot != "A" && self.active_slot != "B" {
            return Err("Invalid active firmware slot".into());
        }

        let version = self.firmware_version.split('.').collect::<Vec<_>>();

        if version.len() != 3
            || version
                .iter()
                .any(|part| part.is_empty() || !part.chars().all(|c| c.is_ascii_digit()))
        {
            return Err("Invalid firmware version in device state".into());
        }

        Ok(())
    }
    pub fn activate_slot(&mut self, slot: &str) -> Result<(), Box<dyn Error>> {
        if slot != "A" && slot != "B" {
            return Err("Invalid firmware slot".into());
        }

        self.active_slot = slot.to_string();

        Ok(())
    }
}
