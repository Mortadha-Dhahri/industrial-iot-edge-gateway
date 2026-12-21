import os

import requests
from flask import Flask, jsonify, request

app = Flask(__name__)

DISCORD_WEBHOOK_URL = os.environ["DISCORD_WEBHOOK_URL"]


@app.route("/", methods=["POST"])
def handle_alert():
    payload = request.get_json(force=True)
    embeds = []

    for alert in payload.get("alerts", []):
        status = alert.get("status", "unknown").upper()
        labels = alert.get("labels", {})
        annotations = alert.get("annotations", {})

        color = 0xE74C3C if status == "FIRING" else 0x2ECC71

        embeds.append({
            "title": f"{status}: {labels.get('alertname', 'Unknown alert')}",
            "description": annotations.get("description", "No description"),
            "color": color,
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

    if not embeds:
        return jsonify({"error": "No alerts found"}), 400

    response = requests.post(
        DISCORD_WEBHOOK_URL,
        json={"embeds": embeds[:10]},
        timeout=10,
    )

    if not response.ok:
        app.logger.error("Discord webhook failed: %s", response.text)
        return jsonify({"error": "Discord delivery failed"}), 502

    return jsonify({"status": "delivered"}), 200


if __name__ == "__main__":
    app.run(host="0.0.0.0", port=8080)