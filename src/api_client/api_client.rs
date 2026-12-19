
use reqwest::{Client, Method};
use serde_json::Value;
use std::collections::HashMap;
use anyhow::Result;

pub struct ApiClient {
    client: Client,
}

pub struct ApiResponse {
    pub status: u16,
    pub body: Value,
    pub headers: Option<HashMap<String, String>>,
}

impl ApiClient {
    pub fn new() -> Self {
        Self {
            client: Client::new(),
        }
    }

    pub async fn call(
        &self,
        method: &str,
        endpoint: &str,
        query_params: Option<HashMap<String, String>>,
        headers: Option<HashMap<String, String>>,
        body: Option<Value>,
    ) -> Result<ApiResponse> {

        // HTTP method
        let method = Method::from_bytes(method.to_uppercase().as_bytes())?;

        // Create request
        let mut request = self.client.request(method, endpoint);

        // Add query parameters
        if let Some(params) = query_params {
            request = request.query(&params);
        }

        // Add headers
        if let Some(headers) = headers {
            for (key, value) in headers {
                request = request.header(key, value);
            }
        }

        // Add request body
        if let Some(body) = body {
            request = request.json(&body);
        }

        // Execute request
        let response = request.send().await?;

        // Extract response
        let status = response.status().as_u16();

        // Extract response headers as Option<HashMap>
        let response_headers: Option<HashMap<String, String>> =
            Some(
                response
                    .headers()
                    .iter()
                    .filter_map(|(key, value)| {
                        value.to_str().ok().map(|v| {
                            (key.to_string(), v.to_string())
                        })
                    })
                    .collect()
            );

        let response_body = response.json().await?;

        Ok(ApiResponse {
            status,
            body: response_body,
            headers: response_headers,
        })
    }
}
