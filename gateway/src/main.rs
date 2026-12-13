mod modbus;

use modbus::client::{connect, read_float};
use tokio::time::{interval, Duration};

const MODBUS_ADDRESS: &str = "127.0.0.1:5020";
const POLLING_INTERVAL: Duration = Duration::from_secs(2);

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    tracing_subscriber::fmt::init();

    let mut client = connect(MODBUS_ADDRESS).await?;

    let sensors = [
        ("Temperature", 100),
        ("Pressure", 102),
        ("Humidity", 104),
    ];

    let mut ticker = interval(POLLING_INTERVAL);

    loop {
        ticker.tick().await;

        println!("\n--- Industrial Device Measurements ---");

        for (name, address) in sensors {
            match read_float(&mut client, address).await {
                Ok(value) => println!("{name}: {value:.2}"),
                Err(error) => eprintln!("Failed to read {name}: {error}"),
            }
        }
    }
}