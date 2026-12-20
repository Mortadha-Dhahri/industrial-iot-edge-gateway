use std::net::SocketAddr;

use tokio_modbus::{
    Slave,
    client::{Context, tcp},
    prelude::*,
};

const DEVICE_ID: u8 = 1;

pub async fn connect(address: &str) -> Result<Context, Box<dyn std::error::Error + Send + Sync>> {
    let socket_addr = tokio::net::lookup_host(address)
        .await?
        .next()
        .ok_or("Could not resolve Modbus device address")?;

    let client = tcp::connect_slave(socket_addr, Slave(DEVICE_ID)).await?;

    tracing::info!("Connected to Modbus device at {}", address);

    Ok(client)
}

pub async fn read_float(
    client: &mut Context,
    address: u16,
) -> Result<f32, Box<dyn std::error::Error + Send + Sync>> {
    let registers = client.read_holding_registers(address, 2).await??;

    if registers.len() != 2 {
        return Err("Expected exactly two registers".into());
    }

    let bits = ((registers[0] as u32) << 16) | registers[1] as u32;

    Ok(f32::from_bits(bits))
}
