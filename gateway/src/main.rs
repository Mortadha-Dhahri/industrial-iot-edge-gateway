mod modbus;

use modbus::client::{connect, read_float};

const MODBUS_ADDRESS: &str = "127.0.0.1:5020";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    tracing_subscriber::fmt::init();

    let mut client = connect(MODBUS_ADDRESS).await?;

    let sensors = [
        ("Temperature", 100),
        ("Pressure", 102),
        ("Humidity", 104),
    ];

    for (name, address) in sensors {
        let value = read_float(&mut client, address).await?;

        println!("{name}: {value:.2}");
    }

    Ok(())
}