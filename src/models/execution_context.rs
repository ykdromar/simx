use serde::{Deserialize, Serialize};
use serde_json::Value;
use crate::enums::run_state::RunStatus;
use crate::models::api::ApiCallRecord;

#[derive(Debug, Serialize, Deserialize)]
pub struct ExecutionContext {
    pub run_id: String,
    pub workflow_id: String,
    pub variables: Value,
    pub data: Value,
    pub status: RunStatus,
    pub current_step_id: Option<String>,
    pub api_calls: Vec<ApiCallRecord>,
}

impl ExecutionContext {
    pub fn new(
        run_id: String,
        workflow_id: String,
        variables: Value,
        data: Value,
    ) -> Self {
        Self {
            run_id,
            workflow_id,
            variables,
            data,
            status: RunStatus::Running,
            current_step_id: None,
            api_calls: Vec::new(),
        }
    }
}
