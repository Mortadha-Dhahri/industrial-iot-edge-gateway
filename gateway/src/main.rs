mod database;
mod modbus;
mod mqtt;
mod opcua;
mod sensors;

use modbus::client::{connect, read_float};
use mqtt::client::publish_measurement;
use mqtt::client::{create_client, run_event_loop};
use sensors::measurement::Measurement;
use std::time::SystemTime;
use tokio::time::{Duration, Instant, interval, sleep_until};

const MODBUS_ADDRESS: &str = "127.0.0.1:5020";
const POLLING_INTERVAL: Duration = Duration::from_secs(2);
const RECONNECT_INTERVAL: Duration = Duration::from_secs(5);

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    tracing_subscriber::fmt::init();

    let pool = database::sqlite::connect().await?;
    database::sqlite::initialize(&pool).await?;

    tracing::info!("SQLite database initialized");

    let (mqtt_client, event_loop) = create_client("industrial-iot-gateway", "127.0.0.1", 1883);

    tokio::spawn(async move {
        run_event_loop(event_loop).await;
    });

    tracing::info!("MQTT client initialized");

    let mut client = None;

    let sensors = [
        ("Temperature", 100, "°C"),
        ("Pressure", 102, "bar"),
        ("Humidity", 104, "%"),
    ];

    let (opcua_tx, _) = tokio::sync::broadcast::channel::<Measurement>(100);

    let (shutdown_tx, shutdown_rx) = tokio::sync::watch::channel(false);
    let (test_cancel_tx, test_cancel_rx) = tokio::sync::oneshot::channel::<()>();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_secs(20)).await;

        tracing::warn!("Triggering OPC UA server recovery test...");
        let _ = test_cancel_tx.send(());
    });

    let opcua_server_tx = opcua_tx.clone();
    let mut shutdown_rx = shutdown_rx;

    let opcua_task = tokio::spawn(async move {
        let mut test_cancel_rx = Some(test_cancel_rx);
        loop {
            if *shutdown_rx.borrow() {
                break;
            }

            tracing::info!("Starting OPC UA server...");
            tracing::info!("OPC UA supervisor: invoking run_server()");

            let cancel_rx = test_cancel_rx.take();

            let server_result = tokio::select! {
                
                result = opcua::run_server(
                    opcua_server_tx.subscribe(),
                    cancel_rx
                ) => {
                    Some(result)
                }

                _ = shutdown_rx.changed() => {
                    None
                }
            };
            tracing::warn!("OPC UA supervisor: run_server() returned");

            let Some(result) = server_result else {
                break;
            };

            match result {
                Ok(()) => tracing::warn!("OPC UA server stopped"),
                Err(error) => tracing::error!("OPC UA server failed: {}", error),
            }

            tracing::warn!("Restarting OPC UA server in 5 seconds...");
            tracing::warn!("OPC UA supervisor: entering restart delay");
            tokio::select! {
                _ = tokio::time::sleep(Duration::from_secs(5)) => {}

                _ = shutdown_rx.changed() => {
                    break;
                }
            }
        }

        tracing::info!("OPC UA supervisor stopped");
    });

    let mut ticker = interval(POLLING_INTERVAL);
    let mut reconnect_at: Option<Instant> = Some(Instant::now());

    loop {
        tokio::select! {
                    _ = tokio::signal::ctrl_c() => {
                        println!("Shutdown signal received");
                        let _ = shutdown_tx.send(true);
                        break;
                    }

                    _ = ticker.tick(), if client.is_some() => {
                        println!("\n--- Industrial Device Measurements ---");

                        let mut connection_lost = false;

                        if let Some(modbus_client) = client.as_mut() {
                            for (name, address, unit) in sensors {
                                match read_float(modbus_client, address).await {
                                    Ok(value) => {
                                        let measurement = Measurement {
                                            sensor: name.to_string(),
                                            value,
                                            unit: unit.to_string(),
                                            timestamp: SystemTime::now(),
                                        };

                                        if measurement.is_valid() {
                                            if let Err(error) = opcua_tx.send(measurement.clone()){
                                                tracing::error!(
                                                    "Failed to send {} measurement to OPC UA: {}",
                                                    measurement.sensor,
                                                    error
                                                );
                                            }
                                            match database::sqlite::insert_measurement(
                                                &pool,
                                                &measurement,
                                            ).await {
                                                Ok(()) => {
            println!("{measurement:?}");

            if let Err(error) = publish_measurement(&mqtt_client, &measurement).await {
                tracing::error!(
                    "Failed to publish {} to MQTT: {}",
                    measurement.sensor,
                    error
                );
            }
        }
                                                Err(error) => {
                                                    eprintln!(
                                                        "Failed to persist measurement from {}: {}",
                                                        measurement.sensor,
                                                        error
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

                                    Err(error) => {
                                        tracing::error!(
                                            "Modbus communication failed while reading {}: {}",
                                            name,
                                            error
                                        );

                                        connection_lost = true;
                                        break;
                                    }
                                }
                            }
                        }

                        if connection_lost {
                            client = None;
                            reconnect_at = Some(Instant::now() + RECONNECT_INTERVAL);

                            tracing::warn!(
                                "Modbus connection lost. Retrying in 5 seconds."
                            );
                        }
                    }

                    _ = sleep_until(
                        reconnect_at.unwrap_or_else(Instant::now)
                    ), if client.is_none() => {
                        tracing::info!("Attempting to reconnect to Modbus device...");

                        match connect(MODBUS_ADDRESS).await {
                            Ok(new_client) => {
                                client = Some(new_client);
                                reconnect_at = None;

                                tracing::info!("Modbus reconnection successful");
                            }

                            Err(error) => {
                                tracing::error!(
                                    "Reconnection failed: {}. Retrying in 5 seconds.",
                                    error
                                );

                                reconnect_at = Some(Instant::now() + RECONNECT_INTERVAL);
                            }
                        }
                    }
                }
    }

    pool.close().await;
    tracing::info!("SQLite connection pool closed");
    opcua_task.await?;
    Ok(())
}
