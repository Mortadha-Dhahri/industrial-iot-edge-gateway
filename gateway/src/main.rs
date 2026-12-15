mod database;
mod modbus;
mod sensors;

use modbus::client::{connect, read_float};
use sensors::measurement::Measurement;
use std::time::SystemTime;
use tokio::time::{interval, Duration};

const MODBUS_ADDRESS: &str = "127.0.0.1:5020";
const POLLING_INTERVAL: Duration = Duration::from_secs(2);

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    tracing_subscriber::fmt::init();

    let pool = database::sqlite::connect().await?;
    database::sqlite::initialize(&pool).await?;

    tracing::info!("SQLite database initialized");

    let mut client = connect(MODBUS_ADDRESS).await?;

    let sensors = [
        ("Temperature", 100, "°C"),
        ("Pressure", 102, "bar"),
        ("Humidity", 104, "%"),
    ];

    let mut ticker = interval(POLLING_INTERVAL);

    loop {
        tokio::select! {
            signal = tokio::signal::ctrl_c() => {
                match signal {
                    Ok(()) => println!("Shutdown signal received"),
                    Err(error) => eprintln!("Failed to listen for Ctrl+C: {error}"),
                }

                break;
            }

            _ = ticker.tick() => {
                println!("\n--- Industrial Device Measurements ---");

                for (name, address, unit) in sensors {
                    match read_float(&mut client, address).await {
                        Ok(value) => {
                            let measurement = Measurement {
                                sensor: name.to_string(),
                                value,
                                unit: unit.to_string(),
                                timestamp: SystemTime::now(),
                            };

                            if measurement.is_valid() {
                                match database::sqlite::insert_measurement(&pool, &measurement).await {
                                    Ok(()) => println!("{measurement:?}"),
                                    Err(error) => {
                                        eprintln!(
                                            "Failed to persist measurement from {}: {}",
                                            measurement.sensor, error
                                        );
                                    }
                                }
                            } else {
                                eprintln!(
                                    "Invalid measurement received from {}",
                                    measurement.sensor
                                );
                            }
                        }
                        Err(error) => eprintln!("Failed to read {name}: {error}"),
                    }
                }
            }
        }
    }

    pool.close().await;
    tracing::info!("SQLite connection pool closed");

    Ok(())
}