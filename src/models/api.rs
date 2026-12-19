use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiCallRecord {
    pub name: String,
    pub step_id: String,
    pub request: ApiRequestRecord,
    pub response: Option<ApiResponseRecord>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiRequestRecord {
    pub base_url: String,
    pub method: String,
    pub headers: Option<HashMap<String, String>>,
    pub query_params: Option<HashMap<String, String>>,
    pub body: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiResponseRecord {
    pub status: u16,
    pub body: Value,
    pub headers: Option<HashMap<String, String>>,
}