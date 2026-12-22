import re
from base64 import b64decode, b64encode, binascii

from pydantic import BaseModel, Field, field_validator


class FirmwareManifest(BaseModel):
    device_id: str = Field(pattern=r"^[a-zA-Z0-9_-]{1,64}$")
    firmware_version: str
    firmware_filename: str
    firmware_url: str
    sha256: str = Field(pattern=r"^[a-f0-9]{64}$")
    signature: str
    signature_algorithm: str = "Ed25519"
    minimum_version: str = "0.0.0"

    @field_validator("firmware_version", "minimum_version")
    @classmethod
    def validate_version(cls, value: str) -> str:
        if not re.fullmatch(r"0|[1-9]\d*\.(0|[1-9]\d*)\.(0|[1-9]\d*)", value):
            raise ValueError("Version must follow MAJOR.MINOR.PATCH format")
        return value

    @field_validator("firmware_filename")
    @classmethod
    def validate_filename(cls, value: str) -> str:
        if not re.fullmatch(r"[a-zA-Z0-9][a-zA-Z0-9._-]{0,127}\.bin", value):
            raise ValueError("Invalid firmware filename")
        return value

    @field_validator("signature")
    @classmethod
    def validate_signature(cls, value: str) -> str:
        try:
            decoded = b64decode(value, validate=True)
        except (ValueError, binascii.Error):
            raise ValueError("Signature must be valid Base64")

        if len(decoded) != 64 or b64encode(decoded).decode("ascii") != value:
            raise ValueError("Invalid Ed25519 signature")

        return value

    @field_validator("signature_algorithm")
    @classmethod
    def validate_algorithm(cls, value: str) -> str:
        if value != "Ed25519":
            raise ValueError("Unsupported signature algorithm")
        return value
