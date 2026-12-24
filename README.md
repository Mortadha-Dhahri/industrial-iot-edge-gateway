# Industrial IoT Edge Gateway

![Rust](https://img.shields.io/badge/Rust-edition%202024-000000?logo=rust)
![Python](https://img.shields.io/badge/Python-3.12-3776AB?logo=python&logoColor=white)
![Docker Compose](https://img.shields.io/badge/Docker-Compose-2496ED?logo=docker&logoColor=white)

A Rust gateway that reads a simulated industrial device over Modbus TCP, stores each reading in SQLite, and shares it over MQTT and OPC UA. Prometheus, Grafana and Alertmanager watch it, and a separate FastAPI server and Rust agent demonstrate signed firmware updates.

> This is a demonstration project. The device is simulated, the OTA flow writes to ordinary files, and the security settings are meant for a local machine.

**Contents:** [Overview](#project-overview) · [Architecture](#architecture) · [Capabilities](#main-capabilities) · [Stack](#technology-stack) · [Structure](#repository-structure) · [Components](#component-responsibilities) · [Interfaces](#data-interfaces) · [Alerting](#observability-and-alerting) · [OTA](#firmware-ota-mechanism) · [Deployment](#deployment-instructions) · [Testing](#automated-testing) · [Ports](#service-endpoints-and-ports) · [Limitations](#engineering-decisions-and-limitations)

## Project overview

Factory devices usually speak field protocols such as Modbus, while dashboards, historians and SCADA systems expect something else. An edge gateway sits between the two. It polls the device close to where it lives, keeps a local record, and translates the data for its consumers.

This repository walks through that lifecycle on one machine:

| Stage | What happens here |
|---|---|
| Acquisition | Three float values are polled from holding registers every 2 s |
| Processing | Non-finite values (NaN, infinity) are rejected, the rest get a unit and a timestamp |
| Persistence | Readings go into a local SQLite table |
| Communication | MQTT publishes events, OPC UA exposes current values |
| Monitoring | Prometheus scrapes the gateway, Grafana charts it |
| Alerting | Three rules, routed through Alertmanager to Discord |
| Recovery | Modbus reconnection, MQTT retry, OPC UA server restart, container restart policy |
| Firmware updates | Signed manifest, checksum, A/B slot files |

## Architecture

### System overview

```mermaid
flowchart LR
    subgraph Field["Field layer"]
        SIM["Device simulator<br/>Python"]
    end

    subgraph Edge["Edge layer"]
        GW["Gateway<br/>Rust"]
        DB[("SQLite")]
    end

    subgraph Comms["Consumers"]
        MQ["Mosquitto"]
        UA["OPC UA clients"]
    end

    subgraph Obs["Observability"]
        PR["Prometheus"]
        GF["Grafana"]
        AM["Alertmanager"]
        RL["Discord relay"]
    end

    DC["Discord"]

    GW -- "Modbus TCP :5020" --> SIM
    GW --> DB
    GW -- "MQTT :1883" --> MQ
    UA -- "OPC UA :4840" --> GW
    PR -- "HTTP scrape :9000" --> GW
    GF -- "PromQL" --> PR
    PR -- "alerts" --> AM
    AM -- "webhook" --> RL
    RL -- "HTTPS" --> DC
```

Arrows point from the side that opens the connection. The OTA server and agent run separately and don't talk to the gateway process.

### Telemetry acquisition and processing

```mermaid
sequenceDiagram
    participant S as Simulator
    participant G as Gateway loop
    participant U as OPC UA task
    participant D as SQLite
    participant M as Mosquitto

    loop Every 2 s, for each of the 3 sensors
        G->>S: Read 2 holding registers
        S-->>G: float32, high word first
        alt Value is finite
            G->>U: Broadcast measurement
            G->>D: INSERT
            alt Insert succeeded
                Note over G: Update Prometheus counter and gauge
                G->>M: Publish JSON, QoS 1
            else Insert failed
                Note over G: Log error, no metric, no publish
            end
        else NaN or infinity
            Note over G: Log warning and drop
        end
    end
```

If a Modbus read fails, the gateway drops the connection and tries again every 5 s.

### Monitoring and alerting

```mermaid
flowchart LR
    subgraph Source["Source"]
        GW["Gateway /metrics"]
    end
    subgraph Metrics["Metrics and rules"]
        PR["Prometheus<br/>scrape and evaluate every 5 s"]
        GF["Grafana<br/>3 panels"]
    end
    subgraph Notify["Notification"]
        AM["Alertmanager<br/>group by alertname"]
        RL["Flask relay"]
        DC["Discord channel"]
    end

    PR -- "scrapes" --> GW
    GF -- "queries" --> PR
    PR -- "firing and resolved" --> AM
    AM -- "POST /" --> RL
    RL -- "embeds" --> DC
```

### OTA update lifecycle

```mermaid
sequenceDiagram
    participant A as OTA agent (Rust)
    participant S as OTA server (FastAPI)
    participant F as Local files

    A->>F: Load device.json
    A->>S: GET /updates/{device_id}?current_version=1.0.0
    S-->>A: Manifest with SHA-256 and Ed25519 signature
    A->>A: Verify signature with public key
    A->>S: GET /firmware/firmware-1.1.0.bin
    S-->>A: Firmware bytes
    A->>A: Compare SHA-256
    A->>F: Write to inactive slot
    A->>F: Simulated health check (exists, not empty)
    A->>F: Save new active slot and version
```

Any failed step ends the run before `device.json` is updated, so the previous slot stays active.

## Main capabilities

| Capability | Implementation | Notes |
|---|---|---|
| Modbus TCP acquisition | `tokio-modbus` client, unit ID 1 | 3 sensors, 2 s interval |
| Rust edge gateway | Async Tokio application | Configured by environment variables |
| SQLite persistence | `sqlx`, one table | Append only |
| MQTT | `rumqttc`, one topic per sensor | QoS 1, not retained |
| OPC UA | `async-opcua` server | Read-only nodes, no security |
| Prometheus metrics | 1 counter, 1 gauge | Port 9000 |
| Grafana | Provisioned data source and dashboard | 3 panels |
| Alertmanager | 3 alert rules, 1 receiver | Sends resolved notices |
| Discord notifications | Flask webhook relay | Needs your webhook URL |
| OTA updates | FastAPI server, Rust agent | Filesystem simulation |
| Automated testing | Rust unit tests, 2 Robot Framework suites | See [Testing](#automated-testing) |
| Recovery | Reconnect and restart logic | Robot covers alert recovery only |

## Technology stack

| Layer | Technology | Why it's here |
|---|---|---|
| Device | Python 3.12, `pymodbus` 3.6.9, `http.server` | Quick to script a Modbus server with a small control panel |
| Field protocol | Modbus TCP | Common, simple register-based access |
| Gateway | Rust (edition 2024), Tokio | Memory safety and concurrent I/O without a garbage collector |
| Gateway libraries | `tokio-modbus`, `rumqttc`, `async-opcua`, `sqlx`, `serde`, `serde_json`, `chrono` | Protocol clients and servers, storage, JSON, timestamps |
| Logging and metrics | `tracing` (JSON output), `metrics`, `metrics-exporter-prometheus` | Structured logs and a scrape endpoint |
| Storage | SQLite | Embedded, no database server to run |
| Messaging | Eclipse Mosquitto 2 | Lightweight MQTT broker |
| Industrial interop | OPC UA | Typed, browsable address space |
| Monitoring | Prometheus, Grafana, Alertmanager | Time series, dashboards, alert routing |
| Notifications | Python, Flask 3.1.0, Requests | Converts Alertmanager JSON into Discord embeds |
| OTA server | FastAPI, Uvicorn, Pydantic, `cryptography` | Small typed API plus Ed25519 signing |
| OTA agent | Rust, `reqwest`, `ed25519-dalek`, `sha2` | HTTP client and local verification |
| Infrastructure | Docker, Docker Compose | One command for the whole stack |
| Testing | `cargo test`, Robot Framework 7.5.1, `asyncua` | Unit checks and live-stack scenarios |

## Repository structure

```text
.
├── compose.yaml                  # Main 7-service stack
├── gateway/
│   ├── Dockerfile                # Multi-stage build with OPC UA healthcheck
│   └── src/
│       ├── main.rs               # Configuration, polling loop, supervision
│       ├── modbus/               # Connection and float32 decoding
│       ├── mqtt/                 # Client, event loop, topic naming
│       ├── opcua/                # Server and sensor node manager
│       ├── database/             # SQLite schema and inserts
│       ├── metrics/              # Prometheus exporter setup
│       ├── sensors/              # Measurement type, validation, JSON
│       └── bin/opcua-healthcheck.rs  # Container health probe
├── simulator/
│   ├── device.py                 # Modbus server and web control panel
│   ├── test_client.py            # Manual Modbus read script
│   └── opcua_client_test.py      # Manual OPC UA subscription script
├── infrastructure/
│   ├── mqtt/                     # Broker config and a broker-only Compose file
│   ├── prometheus/               # Scrape config and alert rules
│   ├── grafana/provisioning/     # Data source and dashboard
│   └── alertmanager/             # Routing config and discord-relay/
├── ota-server/
│   ├── app/                      # API, manifest model, signing
│   └── firmware/                 # Sample firmware-1.1.0.bin
├── ota-agent/
│   ├── src/                      # Client, verification, installer, state
│   ├── keys/                     # Public verification key
│   └── device/                   # Simulated state and A/B slots
└── demos/robot/
    ├── tests/                    # Smoke and end-to-end suites
    └── resources/                # Shared keywords and Python helpers
```

## Component responsibilities

### 1. Device simulator
`simulator/device.py` stands in for a field device.

- **Inputs:** manual temperature commands from its web panel.
- **Outputs:** register values over Modbus TCP (`:5020`) and current state over HTTP (`:8080`).
- **Behaviour:** temperature follows `25 + 3·sin(t/10)` unless overridden (0 to 120 °C). Pressure is random between 995 and 1005 hPa, humidity between 53 and 57 %.
- **Role:** a repeatable data source, plus a way to trigger alerts on demand.

| Method and path | Purpose |
|---|---|
| `GET /` | Control panel |
| `GET /api/state` | Current values and manual flag |
| `POST /api/temperature` | Override, body `{"temperature": 90}` |
| `POST /api/automatic` | Return to the sine wave |

### 2. Rust edge gateway
`gateway/src/main.rs` ties everything together.

- **Inputs:** Modbus registers and environment variables.
- **Outputs:** SQLite rows, MQTT messages, OPC UA values, metrics, JSON logs.
- **Communication:** the polling loop hands values to the OPC UA task through a Tokio broadcast channel (capacity 100). The OPC UA server restarts after 5 s if it returns an error.
- **Role:** the only component that touches the device.

| Variable | Code default | Value in Compose |
|---|---|---|
| `MODBUS_ADDRESS` | `127.0.0.1:5020` | `simulator:5020` |
| `MQTT_HOST` | `127.0.0.1` | `mosquitto` |
| `MQTT_PORT` | `1883` | `1883` |
| `DATABASE_PATH` | `gateway.db` | `/data/gateway.db` |
| `RUST_LOG` | `info` | `info` |

### 3. Modbus communication
`gateway/src/modbus/client.rs` resolves the address, connects as unit 1 and reads two holding registers per value.

- **Input:** register address.
- **Output:** an `f32`.
- **Role:** keeps wire-format details away from the rest of the gateway.

### 4. SQLite persistence
`gateway/src/database/sqlite.rs` creates the file and table if needed, then inserts through a pool of up to 5 connections.

- **Input:** validated measurements.
- **Output:** rows in `measurements`, kept in the `gateway_data` volume.
- **Role:** local history. A reading is only counted and published after its insert succeeds.

### 5. MQTT publisher and broker
The gateway publishes with client ID `industrial-iot-gateway`. A separate task drives the connection and waits 2 s after an error. Mosquitto accepts anonymous clients and persists to `mqtt_data`.

- **Input:** measurements.
- **Output:** JSON on `industrial/sensors/<name>`.
- **Role:** event distribution to any number of subscribers.

### 6. OPC UA server
`gateway/src/opcua/` serves three `Float` variables under the Objects folder.

- **Input:** measurements from the broadcast channel.
- **Output:** current values for clients that read or subscribe.
- **Role:** interoperability with industrial clients.

### 7. Prometheus metrics
The gateway runs its own HTTP exporter. Prometheus pulls from it, stores the series and evaluates the rules.

- **Input:** counter and gauge updates.
- **Output:** text exposition on `:9000/metrics`, alerts to Alertmanager.
- **Role:** health and trend visibility.

### 8. Grafana dashboard
**Industrial IoT Gateway** is provisioned into the *Industrial IoT* folder and refreshes every 5 s.

- **Input:** PromQL results from `http://prometheus:9090`.
- **Output:** total measurements, ingestion rate, and one line per sensor.
- **Role:** the human view.

### 9. Alertmanager
Groups alerts and posts them to the relay.

- **Input:** alerts from Prometheus.
- **Output:** webhook calls to `http://discord-relay:8080/`.
- **Role:** decides when and how often to notify, apart from the rules that decide what's wrong.

### 10. Discord notification relay
`infrastructure/alertmanager/discord-relay/app.py` adapts Alertmanager's payload to Discord.

- **Input:** `POST /` with an `alerts` array, and `DISCORD_WEBHOOK_URL`.
- **Output:** up to 10 embeds per request. Firing is red, anything else green.
- **Errors:** 400 for an empty list, 502 if Discord rejects the call or can't be reached.
- **Role:** keeps the webhook secret out of the Alertmanager config.

### 11. OTA backend
`ota-server/app/` knows one device, `industrial-gateway-001`, hardcoded in `main.py`.

- **Input:** device ID and installed version.
- **Output:** update decision, signed manifest, firmware file.
- **Role:** the release authority. It holds the private key.

### 12. Rust OTA agent
`ota-agent/src/` runs once per invocation and exits.

- **Input:** `device/state/device.json`, the public key, the server's responses.
- **Output:** firmware in the inactive slot and updated state.
- **Role:** trusts nothing it downloads until the signature and hash check out.

### 13. Robot Framework test suite
`demos/robot/` drives the running stack through HTTP APIs, Docker Compose and protocol clients.

- **Input:** a live stack.
- **Output:** pass or fail results and console evidence.
- **Role:** system-level checks and a guided demo.

## Data interfaces

### Modbus

Holding registers, unit ID `1`, IEEE 754 float32, big-endian with the high word first.

| Sensor | Registers | Simulator value | Unit label in gateway |
|---|---|---|---|
| Temperature | 100 to 101 | about 22 to 28 °C, or manual | `°C` |
| Pressure | 102 to 103 | 995 to 1005 **hPa** | `bar` |
| Humidity | 104 to 105 | 53 to 57 % | `%` |

> **Known unit mismatch:** the simulator produces hPa, but the gateway labels the same number `bar` without converting it. SQLite, MQTT, metrics and Grafana all carry the wrong label.

For example, `25.5` is sent as registers `0x41CC`, `0x0000`.

### MQTT

| Topic | QoS | Retained |
|---|---|---|
| `industrial/sensors/temperature` | 1 | No |
| `industrial/sensors/pressure` | 1 | No |
| `industrial/sensors/humidity` | 1 | No |

```json
{
  "sensor": "Temperature",
  "timestamp": "2026-01-15T10:30:00.000Z",
  "unit": "°C",
  "value": 25.5
}
```

Values are converted from `f32`, so real payloads often show more decimals.

### OPC UA

| Item | Value |
|---|---|
| Endpoint | `opc.tcp://127.0.0.1:4840` |
| Security | Policy `None`, mode `None`, anonymous |
| Namespace URI | `urn:industrial-iot:gateway:sensors` |
| Nodes | `ns=<index>;s=Temperature`, `s=Pressure`, `s=Humidity` |
| Type and access | `Float`, read-only, initial value `0.0` |

Clients should look up the namespace index from the URI instead of hardcoding it.

### SQLite

```sql
CREATE TABLE IF NOT EXISTS measurements (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    sensor TEXT NOT NULL,
    value REAL NOT NULL,
    unit TEXT NOT NULL,
    timestamp TEXT NOT NULL   -- RFC 3339, UTC, milliseconds
);
```

### Prometheus

| Metric | Type | Labels set by the gateway |
|---|---|---|
| `gateway_measurements_total` | Counter | none |
| `gateway_measurement_value` | Gauge | `sensor`, `unit` |

```text
gateway_measurements_total 42
gateway_measurement_value{sensor="Temperature",unit="°C"} 25.5
```

Prometheus adds `job="industrial-iot-gateway"` and `instance="gateway:9000"` when it scrapes.

## Observability and alerting

| Alert | Severity | Condition | Must hold for |
|---|---|---|---|
| `GatewayDown` | critical | `up{job="industrial-iot-gateway"} == 0` | 15 s |
| `NoMeasurements` | warning | counter absent for 1 m, or no increase over 1 m | 30 s |
| `HighTemperature` | warning | `gateway_measurement_value{sensor="Temperature"} > 80` | 30 s |

Alertmanager routes everything to one `discord` receiver:

| Setting | Value |
|---|---|
| `group_by` | `alertname` |
| `group_wait` | 10 s |
| `group_interval` | 30 s |
| `repeat_interval` | 4 h |
| `resolve_timeout` | 5 m |
| `send_resolved` | `true` |

### Alert lifecycle

```mermaid
stateDiagram-v2
    [*] --> Inactive
    Inactive --> Pending: condition true
    Pending --> Inactive: condition clears early
    Pending --> Firing: "for" duration elapsed
    Firing --> Resolved: condition clears
    Resolved --> Inactive

    note right of Firing
        Alertmanager waits 10 s, then
        the relay posts a red FIRING embed
    end note
    note right of Resolved
        The relay posts a green
        RESOLVED embed
    end note
```

Two things to know when reading alerts:

- The temperature gauge keeps its last value if acquisition stops, so `HighTemperature` can stay firing on stale data.
- A stopped gateway can raise `NoMeasurements` as well as `GatewayDown`.

## Firmware OTA mechanism

This is a **filesystem simulation**. A slot is a folder holding `firmware.bin`, and "activating" it means editing a JSON file. Nothing is flashed or executed, there's no bootloader or reboot, and there's no rollback after activation. The [lifecycle diagram](#ota-update-lifecycle) shows the sequence.

### Server: decides and signs

1. Checks the device ID (404 if unknown) and version format.
2. Returns 409 if the installed version is below `minimum_version` (`1.0.0`).
3. Returns `{"update_available": false}` if the device is at or above `1.1.0`.
4. Otherwise hashes the firmware and signs the manifest.

| Endpoint | Purpose |
|---|---|
| `GET /health` | Liveness |
| `GET /updates/{device_id}?current_version=X.Y.Z` | Update check |
| `GET /firmware/{filename}` | Download, `.bin` files inside `firmware/` only |

```json
{
  "update_available": true,
  "manifest": {
    "device_id": "industrial-gateway-001",
    "firmware_version": "1.1.0",
    "firmware_filename": "firmware-1.1.0.bin",
    "firmware_url": "/firmware/firmware-1.1.0.bin",
    "sha256": "<64 hex characters>",
    "signature": "<Base64 Ed25519 signature>",
    "signature_algorithm": "Ed25519",
    "minimum_version": "1.0.0"
  }
}
```

### Agent: verifies and installs

1. Loads and validates `device.json`, then asks for an update.
2. Verifies the Ed25519 signature before downloading anything.
3. Downloads only from a relative `/firmware/...bin` path.
4. Compares the SHA-256 of the bytes with the signed value.
5. Writes `firmware.bin.tmp` in the inactive slot, then renames it.
6. Checks that the file exists and isn't empty.
7. Saves the new slot and version, again through a temporary file and rename.

### What the checks protect against

The signature shows the manifest came from the holder of the private key and wasn't edited. Since the SHA-256 is inside the signed data, the hash check ties the downloaded bytes to that signature.

Signed fields are `device_id`, `firmware_version`, `firmware_filename`, `sha256` and `minimum_version`, serialized as compact JSON with sorted keys.

### Gaps in the current checks

- The agent doesn't compare the manifest's `device_id` with its own.
- It doesn't check that the offered version is newer, so an old signed manifest could be replayed.
- `firmware_url` and `signature_algorithm` aren't signed. The hash still protects the content.
- Downloads have no size limit or explicit timeout, and the server URL is plain HTTP.
- The server's manifest model rejects versions with a major number of 0, such as `0.1.0`.

## Deployment instructions

### Prerequisites

- Git, Docker and Docker Compose v2
- A Discord webhook URL, for notifications
- For OTA: a Rust toolchain with edition 2024 support (1.85+), Python 3, OpenSSL 3

### Start the stack

```bash
git clone https://github.com/Mortadha-Dhahri/industrial-iot-edge-gateway.git
cd industrial-iot-edge-gateway
```

Create `.env` in the repository root. Compose won't start without the file, and the relay exits if the variable is missing.

```dotenv
DISCORD_WEBHOOK_URL=<your Discord webhook URL>
```

`.env` is ignored by Git. Then:

```bash
docker compose up -d --build
docker compose ps
docker compose logs -f gateway
docker compose logs -f discord-relay
```

Open the simulator panel at <http://127.0.0.1:8080> and Grafana at <http://127.0.0.1:3000>. The Compose file sets no Grafana credentials, so the image's defaults apply on a fresh volume.

Watch the MQTT stream:

```bash
docker compose exec mosquitto mosquitto_sub -v -t 'industrial/sensors/#'
```

### Stop

```bash
docker compose down        # keeps data
docker compose down -v     # also deletes all volumes
```

### Run the OTA demo

The private signing key isn't in the repository, so create your own pair first. This **overwrites the tracked public key**.

```bash
mkdir -p ota-server/keys
openssl genpkey -algorithm ed25519 -out ota-server/keys/firmware-signing-private.pem
openssl pkey -in ota-server/keys/firmware-signing-private.pem \
  -pubout -out ota-agent/keys/firmware-signing-public.pem
```

Terminal 1, the server (the agent expects port 8001):

```bash
cd ota-server
python3 -m venv .venv
source .venv/bin/activate
pip install -r requirements.txt
uvicorn app.main:app --host 127.0.0.1 --port 8001
```

Terminal 2, the agent. Run it from `ota-agent/` because its state paths are relative:

```bash
cd ota-agent
cargo run
```

The first run moves the device from `1.0.0` in slot A to `1.1.0` in slot B. A second run reports that it's up to date. To reset the demo and restore the original key:

```bash
git restore ota-agent/device/state/device.json ota-agent/keys/firmware-signing-public.pem
```

## Automated testing

### Rust unit tests

Seven tests in the gateway cover topic naming, value validation, JSON serialization and an in-memory SQLite insert. The OTA agent and server have no tests.

```bash
cd gateway
cargo test
```

### Robot Framework suites

`resources/common.robot` holds the shared keywords. Python helpers handle alert polling, Discord log checks, OPC UA reads and SQLite inspection.

| Suite | What it does |
|---|---|
| `tests/alerting_smoke.robot` | Raises temperature to 90 °C, waits for the alert in Prometheus and Alertmanager, restores 25 °C, waits for it to clear |
| `tests/industrial_iot_e2e_demo.robot` | One ordered test case with seven visual scenes, including Discord delivery |

| Group | Coverage |
|---|---|
| Infrastructure | Required Compose services are running |
| Protocol communication | Gateway acquisition log, all three MQTT topics, OPC UA reads |
| Persistence | Copies the database out and lists recent rows |
| Observability | Metrics exposed, Prometheus and Grafana health endpoints |
| Alerting | Firing in Prometheus, received by Alertmanager, delivered to Discord |
| Recovery | Alert clears and Discord receives the resolved notice |
| End to end | The seven scenes in sequence |

Not covered: container restarts, Modbus or broker outages, and OTA.

Both suites need Linux, the stack running, and a user in the `docker` group (they call `sg docker`). The end-to-end demo also needs a desktop session with `gnome-terminal`, `xdg-open`, `curl`, `watch` and a working Discord webhook.

From the repository root (the virtual environment path matters):

```bash
python3 -m venv demos/robot/.venv
demos/robot/.venv/bin/pip install -r demos/robot/requirements.txt

demos/robot/.venv/bin/robot --outputdir demos/robot/results \
  demos/robot/tests/alerting_smoke.robot

demos/robot/.venv/bin/robot --outputdir demos/robot/results \
  demos/robot/tests/industrial_iot_e2e_demo.robot
```

## Service endpoints and ports

All published ports bind to `127.0.0.1`.

| Service | Started by | Address | Purpose |
|---|---|---|---|
| Mosquitto | Compose | `127.0.0.1:1883` | MQTT |
| Simulator | Compose | `127.0.0.1:5020` | Modbus TCP |
| Simulator | Compose | `http://127.0.0.1:8080` | Control panel and API |
| Gateway | Compose | `opc.tcp://127.0.0.1:4840` | OPC UA |
| Gateway | Compose | `http://127.0.0.1:9000/metrics` | Metrics |
| Prometheus | Compose | `http://127.0.0.1:9090` | Queries, rules, alerts |
| Alertmanager | Compose | `http://127.0.0.1:9093` | Alert routing |
| Grafana | Compose | `http://127.0.0.1:3000` | Dashboard |
| Discord relay | Compose | `discord-relay:8080`, internal only | Webhook receiver |
| OTA server | Manually | `http://127.0.0.1:8001` | Update API |
| OTA agent | Manually | no listening port | One-shot client |

## Engineering decisions and limitations

### Decisions

**Rust for the gateway and agent.** Both handle external input and may run unattended. Rust rules out whole classes of memory bugs at compile time, and Tokio covers concurrent protocol work in one process. It doesn't prevent design mistakes, as the first limitation below shows.

**SQLite at the edge.** One writer, modest volume, no separate server. Data stays on the device when consumers are offline. It isn't a replay queue, though: nothing republishes stored rows.

**MQTT and OPC UA together.** MQTT pushes each reading as an event through a broker. OPC UA offers a typed address space that a client can browse to ask for current values.

**Monitoring separate from alerting.** Prometheus decides whether something is wrong. Alertmanager decides who hears about it and how often. Changing the notification channel doesn't touch the rules.

**Testing recovery.** An alert that fires but never clears, or a gateway that doesn't come back, is easy to miss on the happy path. Today only alert recovery is automated.

### Current limitations

| Area | Limitation | Toward production |
|---|---|---|
| **MQTT outage** | With no reachable broker, the publish queue (10) fills and blocks the polling loop. Acquisition, storage and Ctrl+C handling stall | Publish without blocking, add a store-and-forward queue |
| Units | Pressure is labelled `bar`, data is hPa | Convert the value or fix the label |
| Data quality | OPC UA and gauges keep the last value with no stale flag | Publish quality status and age |
| Modbus | No explicit read timeout, hardcoded register map | Timeouts, configurable map |
| Shutdown | Only SIGINT is handled, not the SIGTERM Docker sends | Handle SIGTERM |
| Storage | No retention, rotation or index | Retention policy and backups |
| Health | Container check only tests OPC UA. An unhealthy state alone doesn't restart it | Check acquisition and publishing too |
| Security | Anonymous MQTT, unsecured OPC UA and Modbus, open simulator API | TLS, authentication, access control, network segmentation |
| OTA | Simulation with the gaps [listed above](#gaps-in-the-current-checks) | Bootloader, real A/B partitions, boot confirmation and rollback, anti-rollback, key management |
| Reproducibility | `latest` tags for Prometheus, Alertmanager and Grafana | Pin versions |
| Delivery | No CI workflow in the repository | Build and test on every change |

The MQTT stall was reproduced by running the gateway and simulator natively with no broker: ingestion stopped after 11 rows. A broker failure in the middle of a Compose run, and recovery after it, weren't tested.