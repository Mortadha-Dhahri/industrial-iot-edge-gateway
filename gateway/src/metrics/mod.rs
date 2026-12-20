use metrics_exporter_prometheus::PrometheusBuilder;
use std::error::Error;
use std::net::SocketAddr;

pub fn init_metrics() -> Result<(), Box<dyn Error + Send + Sync>> {
    PrometheusBuilder::new()
        .with_http_listener("0.0.0.0:9000".parse::<SocketAddr>()?)
        .install()?;

    Ok(())
}
