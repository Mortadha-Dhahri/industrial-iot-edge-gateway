#!/usr/bin/env python3
"""Read the industrial IoT gateway's exposed OPC UA sensor nodes."""
import asyncio
from asyncua import Client

ENDPOINT = "opc.tcp://127.0.0.1:4840"
NAMESPACE_URI = "urn:industrial-iot:gateway:sensors"

async def main():
    async with Client(url=ENDPOINT) as client:
        namespace_index = await client.get_namespace_index(NAMESPACE_URI)
        print(f"Connected to: {ENDPOINT}")
        print(f"Namespace index: {namespace_index}")
        for name in ("Temperature", "Pressure", "Humidity"):
            node = client.get_node(f"ns={namespace_index};s={name}")
            value = await node.read_value()
            print(f"{name}: {value}")

if __name__ == "__main__":
    asyncio.run(main())
