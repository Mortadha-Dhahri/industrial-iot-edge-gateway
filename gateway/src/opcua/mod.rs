use opcua::{
    crypto::SecurityPolicy,
    server::ServerBuilder,
    types::{DataValue, MessageSecurityMode, NodeId, Variant},
};
use tokio::{
    net::TcpListener,
    sync::broadcast,
    time::{Duration, sleep},
};

use crate::sensors::measurement::Measurement;

mod nodes;

pub async fn run_server(
    mut receiver: broadcast::Receiver<Measurement>,
    cancel_rx: Option<tokio::sync::oneshot::Receiver<()>>,
) -> Result<(), String> {
    let user_tokens: &[&str] = &["ANONYMOUS"];

    let (server, handle) = ServerBuilder::new()
        .application_name("Industrial IoT Edge Gateway")
        .application_uri("urn:industrial-iot:gateway")
        .product_uri("urn:industrial-iot:gateway")
        .host("127.0.0.1")
        .port(4840)
        .discovery_urls(vec!["opc.tcp://127.0.0.1:4840".to_string()])
        .default_endpoint("local")
        .add_endpoint(
            "local",
            (
                "/",
                SecurityPolicy::None,
                MessageSecurityMode::None,
                user_tokens,
            ),
        )
        .with_node_manager(nodes::sensor_node_manager())
        .build()?;

    let listener = TcpListener::bind("127.0.0.1:4840")
        .await
        .map_err(|error| error.to_string())?;

    tracing::info!("OPC UA server listening on opc.tcp://127.0.0.1:4840");

    let server_future = server.run_with(listener);
    tokio::pin!(server_future);

    // Wait until run_with() has initialized the node managers.
    let manager = loop {
        tokio::select! {
            biased;

            result = &mut server_future => return result,

            _ = sleep(Duration::from_millis(10)) => {}
        }

        if let Some(manager) = handle
            .node_managers()
            .get_of_type::<nodes::GatewayNodeManager>()
        {
            break manager;
        }
    };

    let namespace_index = handle
        .get_namespace_index("urn:industrial-iot:gateway:sensors")
        .ok_or_else(|| "OPC UA sensor namespace not found".to_string())?;

    tracing::info!("OPC UA sensor namespace index: {}", namespace_index);
    tracing::info!("OPC UA sensor nodes initialized");

    // The test cancellation receiver is used only for the first server run.
    let cancel_future = async move {
        match cancel_rx {
            Some(rx) => {
                let _ = rx.await;
            }
            None => std::future::pending::<()>().await,
        }
    };

    tokio::pin!(cancel_future);

    loop {
        tokio::select! {
            result = &mut server_future => return result,

            _ = &mut cancel_future => {
                tracing::warn!("OPC UA test cancellation requested");
                handle.cancel();
                return server_future.await;
            }

            measurement = receiver.recv() => {
                let measurement = match measurement {
                    Ok(measurement) => measurement,

                    Err(broadcast::error::RecvError::Lagged(skipped)) => {
                        tracing::warn!(
                            "OPC UA receiver lagged; skipped {} measurements",
                            skipped
                        );
                        continue;
                    }

                    Err(broadcast::error::RecvError::Closed) => {
                        return server_future.await;
                    }
                };

                let node_id = NodeId::new(
                    namespace_index,
                    measurement.sensor.as_str(),
                );

                let value = DataValue::new_now(
                    Variant::Float(measurement.value),
                );

                tracing::debug!("Updating OPC UA node: {}", node_id);

                if let Err(status) = manager.set_value(
                    handle.subscriptions(),
                    &node_id,
                    None,
                    value,
                ) {
                    tracing::error!(
                        "Failed to update OPC UA node {}: {:?}",
                        measurement.sensor,
                        status
                    );
                } else {
                    tracing::debug!(
                        "Updated OPC UA node {}: {}",
                        measurement.sensor,
                        measurement.value
                    );
                }
            }
        }
    }
}
