use std::collections::BTreeMap;
use std::error::Error;
use std::path::Path;

use base64::{Engine, engine::general_purpose::STANDARD};
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use pkcs8::DecodePublicKey;
use sha2::{Digest, Sha256};

use crate::models::FirmwareManifest;

const PUBLIC_KEY_PATH: &str = "keys/firmware-signing-public.pem";

pub fn canonical_manifest_payload(manifest: &FirmwareManifest) -> Vec<u8> {
    let mut fields = BTreeMap::new();

    fields.insert("device_id", manifest.device_id.as_str());
    fields.insert("firmware_version", manifest.firmware_version.as_str());
    fields.insert("firmware_filename", manifest.firmware_filename.as_str());
    fields.insert("sha256", manifest.sha256.as_str());
    fields.insert("minimum_version", manifest.minimum_version.as_str());

    serde_json::to_vec(&fields).expect("Canonical manifest serialization should not fail")
}

pub fn verify_manifest_signature(manifest: &FirmwareManifest) -> Result<(), Box<dyn Error>> {
    if manifest.signature_algorithm != "Ed25519" {
        return Err("Unsupported signature algorithm".into());
    }

    let public_key_pem =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(PUBLIC_KEY_PATH))?;

    let verifying_key = VerifyingKey::from_public_key_pem(&public_key_pem)?;

    let signature_bytes = STANDARD.decode(&manifest.signature)?;
    let signature = Signature::from_slice(&signature_bytes)?;

    verifying_key.verify(&canonical_manifest_payload(manifest), &signature)?;

    Ok(())
}

pub fn verify_firmware_hash(firmware: &[u8], expected_hash: &str) -> Result<(), Box<dyn Error>> {
    let actual_hash = format!("{:x}", Sha256::digest(firmware));

    if actual_hash != expected_hash {
        return Err(format!(
            "Firmware SHA-256 mismatch: expected {expected_hash}, got {actual_hash}"
        )
        .into());
    }

    Ok(())
}
