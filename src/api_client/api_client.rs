
use reqwest::{Client, Method};
use serde_json::Value;
use std::collections::HashMap;
use anyhow::{Context, Result};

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
        let method_label = method.to_string();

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
        let response = request
            .send()
            .await
            .with_context(|| format!("HTTP request failed: {method_label} {endpoint}"))?;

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

        let response_bytes = response
            .bytes()
            .await
            .with_context(|| format!("Failed to read HTTP {status} response body from {endpoint}"))?;
        let response_body = if response_bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&response_bytes)
                .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&response_bytes).into_owned()))
        };

        Ok(ApiResponse {
            status,
            body: response_body,
            headers: response_headers,
        })
    }
}
