import asyncio
from datetime import datetime

from asyncua import Client


URL = "opc.tcp://127.0.0.1:4840"
NAMESPACE_URI = "urn:industrial-iot:gateway:sensors"
SENSORS = ["Temperature", "Pressure", "Humidity"]


class SensorSubscriptionHandler:
    def datachange_notification(self, node, value, data):
        timestamp = datetime.now().strftime("%H:%M:%S")
        print(f"[{timestamp}] {node}: {value}")


async def run_client_session():
    client = Client(url=URL)

    try:
        await client.connect()
        print(f"Connected to OPC UA server: {URL}")

        namespace_index = await client.get_namespace_index(NAMESPACE_URI)

        nodes = [
            client.get_node(f"ns={namespace_index};s={sensor}")
            for sensor in SENSORS
        ]

        subscription = await client.create_subscription(
            250,
            SensorSubscriptionHandler(),
        )

        handles = await subscription.subscribe_data_change(
            nodes,
            queuesize=10,
            sampling_interval=250,
        )

        print(f"Subscribed to sensors: {SENSORS}")
        print(f"Monitored item handles: {handles}")
        print("Waiting for data-change notifications...")

        while True:
            await asyncio.sleep(1)

            protocol = client.uaclient.protocol
            if protocol is None or protocol.is_closed:
                raise ConnectionError("OPC UA server connection lost")

    finally:
        try:
            await client.disconnect()
        except Exception:
            pass


async def main():
    while True:
        try:
            await run_client_session()

        except asyncio.CancelledError:
            raise

        except Exception as error:
            print(f"OPC UA session ended: {error}")
            print("Retrying connection in 3 seconds...")
            await asyncio.sleep(3)


if __name__ == "__main__":
    try:
        asyncio.run(main())
    except KeyboardInterrupt:
        print("\nInterrupted by user.")
