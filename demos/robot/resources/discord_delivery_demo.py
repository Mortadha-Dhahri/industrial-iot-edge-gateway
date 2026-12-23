#!/usr/bin/env python3

import subprocess
import sys
import time
from pathlib import Path

PROJECT_ROOT = "."
MARKER_FILE = Path("/tmp/industrial-iot-discord-demo-marker")


def get_relay_logs(since):
    result = subprocess.run(
        [
            "sg",
            "docker",
            "-c",
            f"docker compose logs --since={since} --no-color discord-relay",
        ],
        cwd=PROJECT_ROOT,
        capture_output=True,
        text=True,
        timeout=10,
    )

    if result.returncode != 0:
        raise RuntimeError(result.stderr.strip())

    return result.stdout


def mark():
    MARKER_FILE.write_text(str(time.time()))
    print("PASS: Discord log checkpoint recorded.")


def wait_for_delivery(status, timeout=90):
    if status not in ("FIRING", "RESOLVED"):
        raise ValueError("Status must be FIRING or RESOLVED.")

    if not MARKER_FILE.exists():
        raise RuntimeError("Missing log checkpoint. Run 'mark' first.")

    since = MARKER_FILE.read_text().strip()
    expected = f"name=HighTemperature status={status}"
    deadline = time.monotonic() + timeout

    print(f"Waiting for Discord {status} notification...")

    while time.monotonic() < deadline:
        logs = get_relay_logs(since)

        alert_received = expected in logs
        delivery_confirmed = "Discord delivery SUCCESS: HTTP 204" in logs

        if alert_received and delivery_confirmed:
            print(f"PASS: HighTemperature {status} notification received.")
            print("PASS: Discord webhook accepted the notification (HTTP 204).")

            for line in logs.splitlines():
                if "HighTemperature" in line or "Discord delivery" in line:
                    print(line)

            return

        time.sleep(2)

    raise TimeoutError(
        f"Discord {status} notification was not confirmed within {timeout}s."
    )


if __name__ == "__main__":
    try:
        if len(sys.argv) < 2:
            raise ValueError("Usage: discord_delivery_demo.py mark|wait FIRING|RESOLVED")

        if sys.argv[1] == "mark":
            mark()
        elif sys.argv[1] == "wait" and len(sys.argv) == 3:
            wait_for_delivery(sys.argv[2])
        else:
            raise ValueError("Invalid arguments.")

    except Exception as error:
        print(f"FAIL: {error}", file=sys.stderr)
        sys.exit(1)