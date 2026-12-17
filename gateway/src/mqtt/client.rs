use crate::mqtt::topics::sensor_topic;
use crate::sensors::measurement::Measurement;
use rumqttc::QoS;
use rumqttc::{AsyncClient, Event, EventLoop, MqttOptions};
use std::time::Duration;

pub fn create_client(client_id: &str, host: &str, port: u16) -> (AsyncClient, EventLoop) {
    let mut options = MqttOptions::new(client_id, host, port);

    options.set_keep_alive(Duration::from_secs(30));

    AsyncClient::new(options, 10)
}

pub async fn publish(
    client: &AsyncClient,
    topic: &str,
    payload: &str,
) -> Result<(), rumqttc::ClientError> {
    client
        .publish(topic, QoS::AtLeastOnce, false, payload)
        .await?;

    Ok(())
}

pub async fn run_event_loop(mut event_loop: EventLoop) {
    loop {
        match event_loop.poll().await {
            Ok(Event::Incoming(event)) => {
                tracing::debug!("MQTT incoming event: {:?}", event);
            }
            Ok(Event::Outgoing(event)) => {
                tracing::debug!("MQTT outgoing event: {:?}", event);
            }
            Err(error) => {
                tracing::warn!("MQTT connection error: {}. Retrying...", error);

                tokio::time::sleep(Duration::from_secs(2)).await;
            }
        }
    }
}

pub async fn publish_measurement(
    client: &AsyncClient,
    measurement: &Measurement,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let topic = sensor_topic(&measurement.sensor);
    let payload = measurement.to_json()?;

    publish(client, &topic, &payload).await?;

    Ok(())
}
