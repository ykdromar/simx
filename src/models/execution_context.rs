use serde::{Deserialize, Serialize};
use serde_json::Value;
use crate::enums::run_state::RunStatus;
use crate::models::api::ApiCallRecord;

#[derive(Debug, Serialize, Deserialize)]
pub struct ExecutionContext {
    pub run_id: String,
    pub workflow_id: String,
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
        inputs: Value,
    ) -> Self {

        let mut data = serde_json::Map::new();
        data.insert("variables".into(), variables);
        data.insert("inputs".into(), inputs);

        Self {
            run_id,
            workflow_id,
            data: Value::Object(data),
            status: RunStatus::Running,
            current_step_id: None,
            api_calls: Vec::new(),
        }
    }
}
