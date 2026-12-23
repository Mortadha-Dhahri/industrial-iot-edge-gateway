mod client;
mod device;
mod installer;
mod models;
mod signing;
use client::OtaClient;
use device::DeviceState;
use std::path::Path;

const DEVICE_ID: &str = "industrial-gateway-001";

const OTA_SERVER_URL: &str = "http://127.0.0.1:8001";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let state_path = Path::new("device/state/device.json");
    let mut device_state = DeviceState::load(state_path)?;
    device_state.validate()?;
    let current_version = device_state.firmware_version.as_str();

    println!("Active slot: {}", device_state.active_slot);
    println!("Installed firmware: {}", device_state.firmware_version);
    let client = OtaClient::new(OTA_SERVER_URL);

    println!("Industrial IoT OTA Agent");
    println!("Device ID: {DEVICE_ID}");
    println!("Current firmware: {current_version}");
    println!("Checking for firmware updates...");

    let response = client.check_for_update(DEVICE_ID, current_version).await?;

    if response.update_available {
        let manifest = response
            .manifest
            .ok_or("Server reported an update without a manifest")?;

        println!("Verifying firmware manifest signature...");

        signing::verify_manifest_signature(&manifest)?;

        println!("Manifest signature: VALID");

        println!("Downloading firmware...");

        let firmware = client.download_firmware(&manifest.firmware_url).await?;

        println!("Downloaded {} bytes", firmware.len());

        println!("Verifying firmware SHA-256...");

        signing::verify_firmware_hash(&firmware, &manifest.sha256)?;

        println!("Firmware SHA-256: VALID");

        println!("Installing firmware into inactive slot...");

        let installed_slot = installer::install_firmware(&firmware, &device_state)?;

        println!("Firmware written to slot {installed_slot}");
        println!("Running simulated boot health check...");

        installer::boot_health_check(&installed_slot)?;

        println!("Boot health check: PASSED");

        device_state.activate_slot(&installed_slot)?;
        device_state.firmware_version = manifest.firmware_version.clone();
        device_state.save(state_path)?;

        println!("Firmware activated successfully.");
        println!("Active slot: {}", device_state.active_slot);
        println!("Installed version: {}", device_state.firmware_version);

        println!("Update available!");
        println!("Device: {}", manifest.device_id);
        println!("New firmware: {}", manifest.firmware_version);
        println!("Filename: {}", manifest.firmware_filename);
        println!("Download URL: {}", manifest.firmware_url);
        println!("SHA-256: {}", manifest.sha256);
        println!("Signature algorithm: {}", manifest.signature_algorithm);
        println!(
            "Signature: received ({} characters)",
            manifest.signature.len()
        );
        println!("Minimum version: {}", manifest.minimum_version);
    } else {
        println!("Firmware is up to date.");
    }

    Ok(())
}
