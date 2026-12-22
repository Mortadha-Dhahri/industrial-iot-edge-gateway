use reqwest::Client;

use crate::models::UpdateResponse;

pub struct OtaClient {
    http: Client,
    server_url: String,
}

impl OtaClient {
    pub fn new(server_url: impl Into<String>) -> Self {
        Self {
            http: Client::new(),
            server_url: server_url.into(),
        }
    }

    pub async fn check_for_update(
        &self,
        device_id: &str,
        current_version: &str,
    ) -> Result<UpdateResponse, reqwest::Error> {
        let response = self
            .http
            .get(format!("{}/updates/{}", self.server_url, device_id))
            .query(&[("current_version", current_version)])
            .send()
            .await?
            .error_for_status()?;

        response.json::<UpdateResponse>().await
    }
}
