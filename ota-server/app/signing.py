import json
from pathlib import Path

from cryptography.hazmat.primitives import serialization


PRIVATE_KEY_PATH = (
    Path(__file__).resolve().parents[1]
    / "keys"
    / "firmware-signing-private.pem"
)


def canonical_manifest_payload(manifest: dict) -> bytes:
    signed_fields = {
        "device_id": manifest["device_id"],
        "firmware_version": manifest["firmware_version"],
        "firmware_filename": manifest["firmware_filename"],
        "sha256": manifest["sha256"],
        "minimum_version": manifest["minimum_version"],
    }

    return json.dumps(
        signed_fields,
        sort_keys=True,
        separators=(",", ":"),
        ensure_ascii=False,
    ).encode("utf-8")


def sign_manifest(manifest: dict) -> str:
    private_key = serialization.load_pem_private_key(
        PRIVATE_KEY_PATH.read_bytes(),
        password=None,
    )

    signature = private_key.sign(canonical_manifest_payload(manifest))

    import base64
    return base64.b64encode(signature).decode("ascii")
