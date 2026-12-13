# Industrial IoT Edge Gateway

A Rust-based industrial IoT gateway connecting virtual industrial
devices to MQTT and OPC UA infrastructure.

## Architecture

- Device simulation: Python
- Gateway: Rust
- Industrial communication: Modbus TCP
- Telemetry: MQTT
- Industrial interoperability: OPC UA
- Local persistence: SQLite
- Infrastructure: Docker