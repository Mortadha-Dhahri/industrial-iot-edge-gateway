import asyncio
from datetime import datetime

from asyncua import Client


class SensorSubscriptionHandler:
    def datachange_notification(self, node, value, data):
        timestamp = datetime.now().strftime("%H:%M:%S")
        print(f"[{timestamp}] {node}: {value}")

async def connection_watchdog(client):
    while True:
        await asyncio.sleep(2)

        if not client.uaclient.protocol or client.uaclient.protocol.is_closed:
            print("OPC UA server connection lost.")
            return

        
        
async def main():
    url = "opc.tcp://127.0.0.1:4840"
    namespace_uri = "urn:industrial-iot:gateway:sensors"

    client = Client(url=url)
    subscription = None

    try:
        await client.connect()
        print(f"Connected to OPC UA server: {url}")

        namespace_index = await client.get_namespace_index(namespace_uri)

        sensors = ["Temperature", "Pressure", "Humidity"]
        nodes = [
            client.get_node(f"ns={namespace_index};s={sensor}")
            for sensor in sensors
        ]

        subscription = await client.create_subscription(
            250,
            SensorSubscriptionHandler(),
        )

        watchdog_task = asyncio.create_task(connection_watchdog(client))

        handles = await subscription.subscribe_data_change(
            nodes,
            queuesize=10,
            sampling_interval=250,
        )

        print(f"Subscribed to sensors: {sensors}")
        print(f"Monitored item handles: {handles}")
        print("Waiting for data-change notifications... (Ctrl+C to stop)")
        try:
            await watchdog_task
        finally:
            watchdog_task.cancel()
            await asyncio.gather(watchdog_task, return_exceptions=True)

    finally:
        if subscription is not None:
            try:
                await subscription.delete()
            except Exception as error:
                print(f"Subscription cleanup skipped: {error}")

        try:
            await client.disconnect()
        except Exception as error:
            print(f"Client cleanup encountered an error: {error}")

        print("OPC UA client stopped.")


if __name__ == "__main__":
    try:
        asyncio.run(main())
    except KeyboardInterrupt:
        print("\nInterrupted by user.")
