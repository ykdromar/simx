use std::collections::HashMap;
use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Deserialize, Clone)]
pub struct Workflow {
    pub name: String,
    pub persist: bool,
    pub version: String,
    #[serde(default)]
    pub variables: Value,
    pub steps: Vec<WorkflowStep>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct WorkflowStep {
    pub name: String,
    pub step_id: Option<String>,
    #[serde(rename = "execute-if")]
    pub execute_if: Option<ExecutionCondition>,
    #[serde(rename = "for-each")]
    pub for_each: Option<String>,
    pub r#as: Option<String>,
    #[serde(default)]
    pub config: HttpConfig,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ExecutionCondition {
    pub path: String,
    pub operator: String,
    pub value: Option<Value>,
}

#[derive(Debug, Deserialize, Clone, Default)]
pub struct HttpConfig {
    pub method: String,
    pub url: String,
    pub headers: Option<HashMap<String, Value>>,
    pub query_params: Option<HashMap<String, Value>>,
    pub request_body: Option<Value>,
    pub response_path: Option<String>,
}