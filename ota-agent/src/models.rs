use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct UpdateResponse {
    pub update_available: bool,
    pub manifest: Option<FirmwareManifest>,
}

#[derive(Debug, Deserialize)]
pub struct FirmwareManifest {
    pub device_id: String,
    pub firmware_version: String,
    pub firmware_filename: String,
    pub firmware_url: String,
    pub sha256: String,
    pub signature: String,
    pub signature_algorithm: String,
    pub minimum_version: String,
}
