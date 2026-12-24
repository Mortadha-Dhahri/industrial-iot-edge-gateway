#!/usr/bin/env python3

import argparse
import json
import time
from urllib.error import URLError, HTTPError
from urllib.parse import urlencode
from urllib.request import Request, urlopen

SIMULATOR = "http://127.0.0.1:8080"
PROMETHEUS = "http://127.0.0.1:9090"
ALERTMANAGER = "http://127.0.0.1:9093"

QUERY = 'gateway_measurement_value{sensor="Temperature"}'


def get_json(url):
    with urlopen(url, timeout=5) as response:
        return json.loads(response.read())


def post_json(url, payload):
    request = Request(
        url,
        data=json.dumps(payload).encode(),
        headers={"Content-Type": "application/json"},
        method="POST",
    )
    with urlopen(request, timeout=5) as response:
        return json.loads(response.read())


def set_temperature(value):
    state = post_json(
        f"{SIMULATOR}/api/temperature",
        {"temperature": value},
    )
    print(f"PASS: simulator temperature set to {state['temperature']}°C")
    print(json.dumps(state, indent=2))


def wait_temperature(maximum, timeout):
    deadline = time.monotonic() + timeout

    while time.monotonic() < deadline:
        result = get_json(
            f"{PROMETHEUS}/api/v1/query?{urlencode({'query': QUERY})}"
        )
        samples = result["data"]["result"]

        if samples:
            value = float(samples[0]["value"][1])
            print(f"Prometheus temperature: {value:.2f}°C")

            if value <= maximum:
                print(f"PASS: Prometheus temperature is <= {maximum}°C")
                return

        time.sleep(2)

    raise TimeoutError(
        f"Prometheus temperature did not reach <= {maximum}°C"
    )


def wait_prometheus_alert(timeout):
    deadline = time.monotonic() + timeout

    while time.monotonic() < deadline:
        result = get_json(f"{PROMETHEUS}/api/v1/alerts")

        for alert in result["data"]["alerts"]:
            if (
                alert["labels"].get("alertname") == "HighTemperature"
                and alert["state"] == "firing"
            ):
                print("PASS: Prometheus HighTemperature alert is FIRING")
                print(json.dumps(alert, indent=2))
                return

        print("Waiting for Prometheus HighTemperature alert...")
        time.sleep(3)

    raise TimeoutError("HighTemperature did not enter FIRING state")


def wait_alertmanager(timeout):
    deadline = time.monotonic() + timeout

    while time.monotonic() < deadline:
        alerts = get_json(f"{ALERTMANAGER}/api/v2/alerts")

        for alert in alerts:
            if alert["labels"].get("alertname") == "HighTemperature":
                print("PASS: Alertmanager received HighTemperature")
                print(json.dumps(alert, indent=2))
                return

        print("Waiting for Alertmanager to receive HighTemperature...")
        time.sleep(3)

    raise TimeoutError("Alertmanager did not receive HighTemperature")


def wait_prometheus_clear(timeout):
    deadline = time.monotonic() + timeout

    while time.monotonic() < deadline:
        result = get_json(f"{PROMETHEUS}/api/v1/alerts")

        firing = [
            alert
            for alert in result["data"]["alerts"]
            if (
                alert["labels"].get("alertname") == "HighTemperature"
                and alert["state"] == "firing"
            )
        ]

        if not firing:
            print("PASS: Prometheus HighTemperature alert is no longer firing")
            return

        print("Waiting for HighTemperature alert to resolve...")
        time.sleep(3)

    raise TimeoutError("HighTemperature remained firing after temperature reset")

def wait_gateway_down(timeout):
    deadline = time.monotonic() + timeout

    while time.monotonic() < deadline:
        result = get_json(f"{PROMETHEUS}/api/v1/alerts")

        for alert in result["data"]["alerts"]:
            if (
                alert["labels"].get("alertname") == "GatewayDown"
                and alert["state"] == "firing"
            ):
                print("PASS: Prometheus GatewayDown alert is FIRING")
                print(json.dumps(alert, indent=2))
                return

        print("Waiting for Prometheus GatewayDown alert...")
        time.sleep(3)

    raise TimeoutError("GatewayDown did not enter FIRING state")


def wait_gateway_alertmanager(timeout):
    deadline = time.monotonic() + timeout

    while time.monotonic() < deadline:
        alerts = get_json(f"{ALERTMANAGER}/api/v2/alerts")

        for alert in alerts:
            if alert["labels"].get("alertname") == "GatewayDown":
                print("PASS: Alertmanager received GatewayDown")
                print(json.dumps(alert, indent=2))
                return

        print("Waiting for Alertmanager to receive GatewayDown...")
        time.sleep(3)

    raise TimeoutError("Alertmanager did not receive GatewayDown")


def wait_gateway_resolved(timeout):
    deadline = time.monotonic() + timeout

    while time.monotonic() < deadline:
        result = get_json(f"{PROMETHEUS}/api/v1/alerts")

        firing = [
            alert
            for alert in result["data"]["alerts"]
            if (
                alert["labels"].get("alertname") == "GatewayDown"
                and alert["state"] == "firing"
            )
        ]

        if not firing:
            print("PASS: Prometheus GatewayDown alert is no longer firing")
            return

        print("Waiting for GatewayDown to resolve...")
        time.sleep(3)

    raise TimeoutError("GatewayDown remained firing after gateway recovery")

def main():
    parser = argparse.ArgumentParser()
    subparsers = parser.add_subparsers(dest="action", required=True)

    temperature_parser = subparsers.add_parser("set-temperature")
    temperature_parser.add_argument("value", type=float)

    normal_parser = subparsers.add_parser("wait-normal")
    normal_parser.add_argument("--timeout", type=int, default=60)

    alert_parser = subparsers.add_parser("wait-firing")
    alert_parser.add_argument("--timeout", type=int, default=90)

    manager_parser = subparsers.add_parser("wait-alertmanager")
    manager_parser.add_argument("--timeout", type=int, default=60)

    clear_parser = subparsers.add_parser("wait-resolved")
    clear_parser.add_argument("--timeout", type=int, default=60)

    gateway_down_parser = subparsers.add_parser("wait-gateway-down")
    gateway_down_parser.add_argument("--timeout", type=int, default=60)

    gateway_manager_parser = subparsers.add_parser("wait-gateway-alertmanager")
    gateway_manager_parser.add_argument("--timeout", type=int, default=60)

    gateway_resolved_parser = subparsers.add_parser("wait-gateway-resolved")
    gateway_resolved_parser.add_argument("--timeout", type=int, default=60)

    args = parser.parse_args()

    try:
        if args.action == "set-temperature":
            set_temperature(args.value)
        elif args.action == "wait-normal":
            wait_temperature(80, args.timeout)
        elif args.action == "wait-firing":
            wait_prometheus_alert(args.timeout)
        elif args.action == "wait-alertmanager":
            wait_alertmanager(args.timeout)
        elif args.action == "wait-resolved":
            wait_prometheus_clear(args.timeout)
        elif args.action == "wait-gateway-down":
            wait_gateway_down(args.timeout)
        elif args.action == "wait-gateway-alertmanager":
            wait_gateway_alertmanager(args.timeout)
        elif args.action == "wait-gateway-resolved":
            wait_gateway_resolved(args.timeout)

    except (URLError, HTTPError, TimeoutError, KeyError, ValueError) as error:
        raise SystemExit(f"FAIL: {error}")


if __name__ == "__main__":
    main()
