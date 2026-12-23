use std::error::Error;
use std::fs;
use std::path::Path;

use crate::device::DeviceState;

pub fn install_firmware(firmware: &[u8], state: &DeviceState) -> Result<String, Box<dyn Error>> {
    let inactive_slot = state.inactive_slot();

    let slot_path = Path::new("device/slots")
        .join(inactive_slot)
        .join("firmware.bin");

    fs::create_dir_all(slot_path.parent().unwrap())?;

    let temporary_path = slot_path.with_extension("bin.tmp");

    fs::write(&temporary_path, firmware)?;
    fs::rename(&temporary_path, &slot_path)?;

    Ok(inactive_slot.to_string())
}

pub fn boot_health_check(slot: &str) -> Result<(), Box<dyn Error>> {
    let firmware_path = Path::new("device/slots").join(slot).join("firmware.bin");

    if !firmware_path.is_file() {
        return Err("Firmware file missing from active slot".into());
    }

    if fs::metadata(&firmware_path)?.len() == 0 {
        return Err("Firmware file is empty".into());
    }

    Ok(())
}
