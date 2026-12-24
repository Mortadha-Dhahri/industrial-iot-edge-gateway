import asyncio
import json
import logging
import math
import random
import struct
import threading
import time

from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

from pymodbus.server import ModbusTcpServer
from pymodbus.datastore import (
    ModbusSlaveContext,
    ModbusServerContext,
    ModbusSequentialDataBlock,
)

logging.basicConfig(
    level=logging.INFO,
    format="%(asctime)s [%(levelname)s] %(message)s",
)

HOST = "0.0.0.0"
PORT = 5020
GUI_PORT = 8080


HTML = r"""
<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Industrial Simulator Control</title>
<style>
* { box-sizing: border-box; }
body {
    margin: 0;
    padding: 40px 20px;
    background: #10151e;
    color: #e8edf5;
    font-family: system-ui, sans-serif;
}
main { max-width: 850px; margin: auto; }
h1 { margin-bottom: 5px; }
.subtitle { color: #8996a9; margin-bottom: 30px; }
.card {
    background: #1a2330;
    border: 1px solid #303c4d;
    border-radius: 12px;
    padding: 24px;
    margin-bottom: 20px;
}
.label { color: #9aa9bc; font-size: 14px; }
.temperature {
    font-size: 64px;
    font-weight: 700;
    margin: 12px 0;
}
input[type=range] { width: 100%; margin: 25px 0; }
input[type=number] {
    background: #10151e;
    border: 1px solid #45546a;
    color: white;
    padding: 12px;
    border-radius: 6px;
    width: 120px;
    font-size: 18px;
}
button {
    background: #2878d0;
    color: white;
    border: 0;
    padding: 12px 18px;
    margin: 5px;
    border-radius: 6px;
    cursor: pointer;
    font-weight: 600;
}
button:hover { filter: brightness(1.15); }
button.secondary { background: #354458; }
button.danger { background: #b43b42; }
.readings {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 15px;
}
.reading {
    background: #101923;
    padding: 18px;
    border-radius: 8px;
}
.reading strong { display: block; font-size: 27px; margin-top: 8px; }
.status { color: #69cf9b; margin-top: 15px; }
#message { min-height: 24px; color: #69cf9b; }
</style>
</head>
<body>
<main>
    <h1>Industrial IoT Simulator</h1>
    <p class="subtitle">Live Modbus device control panel</p>

    <section class="card">
        <div class="label">CURRENT TEMPERATURE</div>
        <div class="temperature" id="temperature">-- °C</div>
        <div id="mode" class="label">Loading...</div>

        <hr style="border-color:#303c4d;margin:25px 0">

        <h3>Manual temperature control</h3>

        <input id="slider" type="range" min="0" max="120"
               step="0.5" value="25">

        <div>
            <input id="value" type="number" min="0" max="120"
                   step="0.1" value="25">
            <button id="apply">Apply temperature</button>
        </div>

        <div style="margin-top:20px">
            <button class="secondary" data-temp="25">Normal · 25°C</button>
            <button class="secondary" data-temp="75">Warning · 75°C</button>
            <button class="danger" data-temp="90">Critical · 90°C</button>
        </div>

        <button id="auto" class="secondary" style="margin-top:15px">
            Resume automatic simulation
        </button>

        <p id="message" aria-live="polite"></p>
    </section>

    <section class="card">
        <h3>Other sensor readings</h3>
        <div class="readings">
            <div class="reading">
                <span class="label">Pressure</span>
                <strong id="pressure">-- hPa</strong>
            </div>
            <div class="reading">
                <span class="label">Humidity</span>
                <strong id="humidity">-- %</strong>
            </div>
        </div>
        <p class="status" id="connection">Connecting to simulator...</p>
    </section>
</main>

<script>
const slider = document.getElementById("slider");
const value = document.getElementById("value");
const message = document.getElementById("message");

slider.addEventListener("input", () => value.value = slider.value);
value.addEventListener("input", () => slider.value = value.value);

async function updateTemperature(temp) {
    const parsed = Number(temp);

    if (!Number.isFinite(parsed) || parsed < 0 || parsed > 120) {
        message.textContent = "Temperature must be between 0 and 120°C.";
        return;
    }

    try {
        const response = await fetch("/api/temperature", {
            method: "POST",
            headers: {"Content-Type": "application/json"},
            body: JSON.stringify({temperature: parsed})
        });

        const result = await response.json();

        if (!response.ok) throw new Error(result.error);

        message.textContent = `Temperature set to ${parsed.toFixed(1)}°C`;
        refresh();
    } catch (error) {
        message.textContent = `Error: ${error.message}`;
    }
}

document.getElementById("apply").addEventListener("click", () => {
    updateTemperature(value.value);
});

document.querySelectorAll("[data-temp]").forEach(button => {
    button.addEventListener("click", () => {
        value.value = button.dataset.temp;
        slider.value = button.dataset.temp;
        updateTemperature(button.dataset.temp);
    });
});

document.getElementById("auto").addEventListener("click", async () => {
    try {
        const response = await fetch("/api/automatic", {method: "POST"});
        if (!response.ok) throw new Error("Request failed");
        message.textContent = "Automatic simulation resumed.";
        refresh();
    } catch (error) {
        message.textContent = error.message;
    }
});

async function refresh() {
    try {
        const response = await fetch("/api/state");
        if (!response.ok) throw new Error("Simulator unavailable");

        const state = await response.json();

        document.getElementById("temperature").textContent =
            `${state.temperature.toFixed(2)} °C`;

        document.getElementById("pressure").textContent =
            `${state.pressure.toFixed(2)} hPa`;

        document.getElementById("humidity").textContent =
            `${state.humidity.toFixed(2)} %`;

        document.getElementById("mode").textContent =
            state.manual ? "MANUAL OVERRIDE ACTIVE" : "AUTOMATIC SIMULATION";

        document.getElementById("connection").textContent =
            "● Connected to Modbus simulator";
    } catch (error) {
        document.getElementById("connection").textContent =
            "● Simulator connection unavailable";
    }
}

refresh();
setInterval(refresh, 1000);
</script>
</body>
</html>
"""


class IndustrialDevice:
    def __init__(self):
        self.registers = ModbusSequentialDataBlock(0, [0] * 200)

        self.context = ModbusSlaveContext(
            hr=self.registers,
            zero_mode=True,
        )

        self.server_context = ModbusServerContext(
            slaves={1: self.context},
            single=False,
        )

        self.start_time = time.time()
        self.manual_temperature = None
        self.pressure = 1000.0
        self.humidity = 55.0
        self.lock = threading.Lock()

    @staticmethod
    def encode_float(value):
        packed = struct.pack(">f", value)
        return list(struct.unpack(">HH", packed))

    def set_temperature(self, value):
        with self.lock:
            self.manual_temperature = value

        logging.info("Manual temperature override: %.2f°C", value)

    def resume_automatic(self):
        with self.lock:
            self.manual_temperature = None

        logging.info("Automatic temperature simulation resumed")

    def get_state(self):
        with self.lock:
            return {
                "temperature": (
                    self.manual_temperature
                    if self.manual_temperature is not None
                    else 25 + 3 * math.sin((time.time() - self.start_time) / 10)
                ),
                "pressure": self.pressure,
                "humidity": self.humidity,
                "manual": self.manual_temperature is not None,
            }

    async def update_sensors(self):
        while True:
            elapsed = time.time() - self.start_time

            with self.lock:
                temperature = (
                    self.manual_temperature
                    if self.manual_temperature is not None
                    else 25 + 3 * math.sin(elapsed / 10)
                )

                pressure = 1000 + random.uniform(-5, 5)
                humidity = 55 + random.uniform(-2, 2)

                self.pressure = pressure
                self.humidity = humidity

            measurements = {
                100: temperature,
                102: pressure,
                104: humidity,
            }

            for address, value in measurements.items():
                self.registers.setValues(
                    address,
                    self.encode_float(value),
                )

            logging.info(
                "Temperature: %.2f°C | Pressure: %.2f hPa | Humidity: %.2f%%",
                temperature,
                pressure,
                humidity,
            )

            await asyncio.sleep(2)

    def start_control_panel(self):
        device = self

        class ControlHandler(BaseHTTPRequestHandler):
            def send_json(self, status, payload):
                body = json.dumps(payload).encode()

                self.send_response(status)
                self.send_header("Content-Type", "application/json")
                self.send_header("Content-Length", str(len(body)))
                self.send_header("Cache-Control", "no-store")
                self.end_headers()
                self.wfile.write(body)

            def do_GET(self):
                if self.path == "/":
                    body = HTML.encode()

                    self.send_response(200)
                    self.send_header("Content-Type", "text/html; charset=utf-8")
                    self.send_header("Content-Length", str(len(body)))
                    self.end_headers()
                    self.wfile.write(body)

                elif self.path == "/api/state":
                    self.send_json(200, device.get_state())

                else:
                    self.send_json(404, {"error": "Not found"})

            def do_POST(self):
                if self.path == "/api/automatic":
                    device.resume_automatic()
                    self.send_json(200, {"status": "automatic"})
                    return

                if self.path != "/api/temperature":
                    self.send_json(404, {"error": "Not found"})
                    return

                try:
                    length = int(self.headers.get("Content-Length", 0))
                    if length <= 0 or length > 1024:
                        raise ValueError("Invalid request size")

                    payload = json.loads(self.rfile.read(length))
                    temperature = float(payload["temperature"])

                    if not math.isfinite(temperature) or not 0 <= temperature <= 120:
                        raise ValueError("Temperature must be between 0 and 120°C")

                    device.set_temperature(temperature)
                    self.send_json(200, {"temperature": temperature})

                except (ValueError, KeyError, TypeError, json.JSONDecodeError) as exc:
                    self.send_json(400, {"error": str(exc)})

            def log_message(self, fmt, *args):
                logging.info("Control panel: " + fmt, *args)

        server = ThreadingHTTPServer(("0.0.0.0", GUI_PORT), ControlHandler)

        thread = threading.Thread(
            target=server.serve_forever,
            daemon=True,
        )
        thread.start()

        logging.info(
            "Simulator control panel available on port %s",
            GUI_PORT,
        )

    async def run(self):
        server = ModbusTcpServer(
            self.server_context,
            address=(HOST, PORT),
        )

        self.start_control_panel()

        logging.info(
            "Starting industrial device on %s:%s",
            HOST,
            PORT,
        )

        asyncio.create_task(self.update_sensors())

        await server.serve_forever()


if __name__ == "__main__":
    device = IndustrialDevice()
    asyncio.run(device.run())