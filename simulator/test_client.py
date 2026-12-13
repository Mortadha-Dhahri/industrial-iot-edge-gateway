import struct

from pymodbus.client import ModbusTcpClient

HOST = "127.0.0.1"
PORT = 5020
DEVICE_ID = 1

def decode_float(registers):
    raw = struct.pack(">HH", *registers)
    return struct.unpack(">f", raw)[0]


client = ModbusTcpClient(HOST, port=PORT)

try:
    if not client.connect():
        raise ConnectionError("Could not connect to Modbus server")

    sensors = {
        "Temperature": 100,
        "Pressure": 102,
        "Humidity": 104,
    }

    for name, address in sensors.items():
        response = client.read_holding_registers(
            address=address,
            count=2,
            slave=DEVICE_ID,
        )

        if response.isError():
            print(f"{name}: Modbus error")
            continue

        value = decode_float(response.registers)

        print(f"{name}: {value:.2f}")

finally:
    client.close()