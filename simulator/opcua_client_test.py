import asyncio
from asyncua import Client


async def main():
    url = "opc.tcp://127.0.0.1:4840"
    namespace_uri = "urn:industrial-iot:gateway:sensors"

    async with Client(url=url) as client:
        print(f"Connected to OPC UA server: {url}")

        namespace_index = await client.get_namespace_index(namespace_uri)

        sensors = ["Temperature", "Pressure", "Humidity"]
        nodes = {
            sensor: client.get_node(f"ns={namespace_index};s={sensor}")
            for sensor in sensors
        }

        while True:
            print("\n--- Live OPC UA Measurements ---")

            for sensor, node in nodes.items():
                value = await node.read_value()
                print(f"{sensor}: {value}")

            await asyncio.sleep(2)


if __name__ == "__main__":
    asyncio.run(main())