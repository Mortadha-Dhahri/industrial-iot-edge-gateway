
import logging
import os
import time

import requests
from flask import Flask, jsonify, request

logging.basicConfig(
    level=logging.INFO,
    format="%(asctime)s %(levelname)s %(name)s: %(message)s",
)

app = Flask(__name__)
DISCORD_WEBHOOK_URL = os.environ["DISCORD_WEBHOOK_URL"]


@app.route("/", methods=["POST"])
def handle_alert():
    payload = request.get_json(force=True)
    alerts = payload.get("alerts", [])

    if not alerts:
        app.logger.warning("Received request with no alerts")
        return jsonify({"error": "No alerts found"}), 400

    embeds = []

    for alert in alerts[:10]:
        status = alert.get("status", "unknown").upper()
        labels = alert.get("labels", {})
        annotations = alert.get("annotations", {})
        alert_name = labels.get("alertname", "Unknown alert")

        app.logger.info(
            "Received alert: name=%s status=%s severity=%s",
            alert_name,
            status,
            labels.get("severity", "unspecified"),
        )

        embeds.append({
            "title": f"{status}: {alert_name}",
            "description": annotations.get("description", "No description"),
            "color": 0xE74C3C if status == "FIRING" else 0x2ECC71,
            "fields": [
                {
                    "name": "Severity",
                    "value": labels.get("severity", "unspecified"),
                    "inline": True,
                },
                {
                    "name": "Instance",
                    "value": labels.get("instance", "unknown"),
                    "inline": True,
                },
            ],
            "timestamp": alert.get("startsAt"),
        })

    started = time.monotonic()

    try:
        response = requests.post(
            DISCORD_WEBHOOK_URL,
            json={"embeds": embeds},
            timeout=10,
        )

        duration = time.monotonic() - started

        if not response.ok:
            app.logger.error(
                "Discord delivery FAILED: HTTP %s, duration=%.2fs, response=%s",
                response.status_code,
                duration,
                response.text[:500],
            )
            return jsonify({"error": "Discord delivery failed"}), 502

        app.logger.info(
            "Discord delivery SUCCESS: HTTP %s, alerts=%d, duration=%.2fs",
            response.status_code,
            len(embeds),
            duration,
        )

        return jsonify({
            "status": "delivered",
            "discord_status": response.status_code,
        }), 200

    except requests.RequestException as error:
        app.logger.exception("Discord delivery ERROR: %s", error)
        return jsonify({"error": "Discord connection failed"}), 502


if __name__ == "__main__":
    app.run(host="0.0.0.0", port=8080)
