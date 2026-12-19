import asyncio
from datetime import datetime

from asyncua import Client


class SensorSubscriptionHandler:
    def datachange_notification(self, node, value, data):
        timestamp = datetime.now().strftime("%H:%M:%S")
        print(f"[{timestamp}] {node}: {value}")


async def main():
    url = "opc.tcp://127.0.0.1:4840"
    namespace_uri = "urn:industrial-iot:gateway:sensors"

    async with Client(url=url) as client:
        print(f"Connected to OPC UA server: {url}")

        namespace_index = await client.get_namespace_index(namespace_uri)

        sensors = ["Temperature", "Pressure", "Humidity"]

        nodes = [
            client.get_node(f"ns={namespace_index};s={sensor}")
            for sensor in sensors
        ]

        handler = SensorSubscriptionHandler()

        subscription = await client.create_subscription(
            250,
            handler,
        )

        handles = await subscription.subscribe_data_change(
            nodes,
            queuesize=10,
            sampling_interval=250,
        )

        print(f"Subscribed to sensors: {sensors}")
        print(f"Monitored item handles: {handles}")
        print("Waiting for data-change notifications... (Ctrl+C to stop)")

        try:
            while True:
                await asyncio.sleep(1)
        finally:
            await subscription.delete()


if __name__ == "__main__":
    asyncio.run(main())