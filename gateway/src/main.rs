mod database;
mod metrics;
mod modbus;
mod mqtt;
mod opcua;
mod sensors;

use modbus::client::{connect, read_float};
use mqtt::client::{create_client, publish_measurement, run_event_loop};
use sensors::measurement::Measurement;
use std::time::SystemTime;
use tokio::time::{Duration, Instant, interval, sleep_until};
use tracing_subscriber::EnvFilter;

const MODBUS_ADDRESS: &str = "127.0.0.1:5020";
const POLLING_INTERVAL: Duration = Duration::from_secs(2);
const RECONNECT_INTERVAL: Duration = Duration::from_secs(5);

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    tracing_subscriber::fmt()
        .json()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    metrics::init_metrics()?;
    tracing::info!("Prometheus metrics exporter initialized");

    let modbus_address =
        std::env::var("MODBUS_ADDRESS").unwrap_or_else(|_| MODBUS_ADDRESS.to_string());

    let mqtt_host = std::env::var("MQTT_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());

    let mqtt_port = std::env::var("MQTT_PORT")
        .unwrap_or_else(|_| "1883".to_string())
        .parse::<u16>()?;

    let pool = database::sqlite::connect().await?;
    database::sqlite::initialize(&pool).await?;

    tracing::info!("SQLite database initialized");

    let (mqtt_client, event_loop) = create_client("industrial-iot-gateway", &mqtt_host, mqtt_port);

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

    let opcua_server_tx = opcua_tx.clone();
    let mut shutdown_rx = shutdown_rx;

    let opcua_task = tokio::spawn(async move {
        loop {
            if *shutdown_rx.borrow() {
                break;
            }

            tracing::info!("Starting OPC UA server...");

            let server_result = tokio::select! {
                result = opcua::run_server(opcua_server_tx.subscribe()) => {
                    Some(result)
                }

                _ = shutdown_rx.changed() => {
                    None
                }
            };

            let Some(result) = server_result else {
                break;
            };

            match result {
                Ok(()) => tracing::warn!("OPC UA server stopped"),
                Err(error) => tracing::error!("OPC UA server failed: {}", error),
            }

            tracing::warn!("Restarting OPC UA server in 5 seconds...");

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
                tracing::info!("Shutdown signal received");
                let _ = shutdown_tx.send(true);
                break;
            }

            _ = ticker.tick(), if client.is_some() => {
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
                                    if let Err(error) = opcua_tx.send(measurement.clone()) {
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
                                            ::metrics::counter!(
                                                "gateway_measurements_total"
                                            ).increment(1);

                                            ::metrics::gauge!(
                                                "gateway_measurement_value",
                                                "sensor" => measurement.sensor.clone(),
                                                "unit" => measurement.unit.clone()
                                            ).set(measurement.value);

                                            tracing::info!(
                                                sensor = %measurement.sensor,
                                                value = measurement.value,
                                                unit = %measurement.unit,
                                                "Measurement received"
                                            );

                                            if let Err(error) = publish_measurement(
                                                &mqtt_client,
                                                &measurement,
                                            ).await {
                                                tracing::error!(
                                                    "Failed to publish {} to MQTT: {}",
                                                    measurement.sensor,
                                                    error
                                                );
                                            }
                                        }

                                        Err(error) => {
                                            tracing::error!(
                                                sensor = %measurement.sensor,
                                                error = %error,
                                                "Failed to persist measurement"
                                            );
                                        }
                                    }
                                } else {
                                    tracing::warn!(
                                        sensor = %measurement.sensor,
                                        "Invalid measurement received"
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

                match connect(&modbus_address).await {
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
