import asyncio
import logging
import math
import random
import struct
import time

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

HOST = "127.0.0.1"
PORT = 5020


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

    @staticmethod
    def encode_float(value):
        packed = struct.pack(">f", value)
        return list(struct.unpack(">HH", packed))

    async def update_sensors(self):
        while True:
            elapsed = time.time() - self.start_time

            temperature = 25 + 3 * math.sin(elapsed / 10)
            pressure = 1000 + random.uniform(-5, 5)
            humidity = 55 + random.uniform(-2, 2)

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

    async def run(self):
        server = ModbusTcpServer(
            self.server_context,
            address=(HOST, PORT),
        )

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