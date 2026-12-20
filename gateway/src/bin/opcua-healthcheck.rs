use std::time::Duration;

use opcua::{
    client::{ClientBuilder, IdentityToken},
    types::{EndpointDescription, MessageSecurityMode, UserTokenPolicy},
};

const OPC_UA_ENDPOINT: &str = "opc.tcp://127.0.0.1:4840";

#[tokio::main]
async fn main() {
    if let Err(error) = check_opcua().await {
        eprintln!("OPC UA health check failed: {error}");
        std::process::exit(1);
    }
}

async fn check_opcua() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = ClientBuilder::new()
        .application_name("Gateway Health Check")
        .application_uri("urn:industrial-iot:gateway:healthcheck")
        .create_sample_keypair(true)
        .trust_server_certs(true)
        .session_retry_limit(0)
        .client()
        .map_err(|errors| format!("Client initialization failed: {errors:?}"))?;

    let endpoint: EndpointDescription = (
        OPC_UA_ENDPOINT,
        "None",
        MessageSecurityMode::None,
        UserTokenPolicy::anonymous(),
    )
        .into();

    let (session, event_loop) = client
        .connect_to_matching_endpoint(endpoint, IdentityToken::Anonymous)
        .await?;

    let event_loop_handle = event_loop.spawn();

    let connected = tokio::time::timeout(
        Duration::from_secs(3),
        session.wait_for_connection(),
    )
    .await
    .unwrap_or(false);

    if !connected {
        event_loop_handle.abort();
        return Err("OPC UA session connection timed out".into());
    }

    session.disconnect().await?;
    event_loop_handle.abort();

    Ok(())
}