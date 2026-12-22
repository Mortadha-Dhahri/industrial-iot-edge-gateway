mod client;
mod models;

use client::OtaClient;

const DEVICE_ID: &str = "industrial-gateway-001";
const CURRENT_FIRMWARE_VERSION: &str = "1.0.0";
const OTA_SERVER_URL: &str = "http://127.0.0.1:8001";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = OtaClient::new(OTA_SERVER_URL);

    println!("Industrial IoT OTA Agent");
    println!("Device ID: {DEVICE_ID}");
    println!("Current firmware: {CURRENT_FIRMWARE_VERSION}");
    println!("Checking for firmware updates...");

    let response = client
        .check_for_update(DEVICE_ID, CURRENT_FIRMWARE_VERSION)
        .await?;

    if response.update_available {
        let manifest = response
            .manifest
            .ok_or("Server reported an update without a manifest")?;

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
