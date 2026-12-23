import hashlib
from pathlib import Path

from fastapi import FastAPI, HTTPException, Query
from fastapi.responses import FileResponse

from app.models import FirmwareManifest
from app.signing import sign_manifest


app = FastAPI(
    title="Industrial IoT OTA Update Server",
    version="1.0.0",
)

FIRMWARE_DIR = Path(__file__).resolve().parents[1] / "firmware"

# Initial simulated device registry.
DEVICES = {
    "industrial-gateway-001": {
        "firmware_version": "1.1.0",
        "minimum_version": "1.0.0",
        "firmware_filename": "firmware-1.1.0.bin",
    }
}


def parse_version(version: str) -> tuple[int, int, int]:
    try:
        parts = tuple(int(part) for part in version.split("."))
        if len(parts) != 3 or any(part < 0 for part in parts):
            raise ValueError
        return parts
    except ValueError:
        raise HTTPException(
            status_code=400,
            detail="Invalid firmware version. Expected MAJOR.MINOR.PATCH.",
        )


@app.get("/health")
def health():
    return {"status": "ok"}


@app.get("/updates/{device_id}")
def check_for_update(
    device_id: str,
    current_version: str = Query(
        pattern=r"^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$"
    ),
):
    device = DEVICES.get(device_id)

    if device is None:
        raise HTTPException(status_code=404, detail="Unknown device")

    installed_version = parse_version(current_version)
    minimum_version = parse_version(device["minimum_version"])
    available_version = parse_version(device["firmware_version"])

    if installed_version < minimum_version:
        raise HTTPException(
            status_code=409,
            detail="Installed firmware version is below the minimum supported version",
        )

    if installed_version >= available_version:
        return {"update_available": False}

    firmware_path = FIRMWARE_DIR / device["firmware_filename"]

    if not firmware_path.is_file():
        raise HTTPException(status_code=404, detail="Firmware package not found")

    sha256 = hashlib.sha256(firmware_path.read_bytes()).hexdigest()

    manifest_data = {
        "device_id": device_id,
        "firmware_version": device["firmware_version"],
        "firmware_filename": device["firmware_filename"],
        "sha256": sha256,
        "minimum_version": device["minimum_version"],
    }

    manifest_data["signature"] = sign_manifest(manifest_data)

    manifest = FirmwareManifest(
        **manifest_data,
        firmware_url=f"/firmware/{device['firmware_filename']}",
    )

    return {
        "update_available": True,
        "manifest": manifest.model_dump(),
    }

@app.get("/firmware/{filename}")
def download_firmware(filename: str):
    if not filename.endswith(".bin") or "/" in filename or "\\" in filename:
        raise HTTPException(status_code=400, detail="Invalid firmware filename")

    firmware_path = (FIRMWARE_DIR / filename).resolve()

    if firmware_path.parent != FIRMWARE_DIR.resolve():
        raise HTTPException(status_code=400, detail="Invalid firmware path")

    if not firmware_path.is_file():
        raise HTTPException(status_code=404, detail="Firmware package not found")

    return FileResponse(
        path=firmware_path,
        media_type="application/octet-stream",
        filename=filename,
    )
