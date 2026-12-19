use anyhow::anyhow;
use crate::models::execution_context::ExecutionContext;
use crate::models::workflow::ExecutionCondition;
use crate::services::resolver::{get_path, resolve_string, resolve_value};

pub fn evaluate_condition(condition: &ExecutionCondition, context: &ExecutionContext, ) -> anyhow::Result<bool> {
    let resolved_path = resolve_string(&condition.path,&context.data)?;
    let actual = get_path(&context.data, resolved_path.as_str());

    match condition.operator.as_str() {
        "exists" => Ok(actual.is_ok()),

        "not_exists" => Ok(actual.is_err()),

        "equals" => {
            let actual = actual?;

            let expected = condition
                .value
                .as_ref()
                .ok_or_else(|| {
                    anyhow!("execute-if equals requires value")
                })?;

            let expected = resolve_value(
                expected,
                &context.data,
            )?;

            Ok(actual == expected)
        }

        "not_equals" => {
            let actual = actual?;

            let expected = condition
                .value
                .as_ref()
                .ok_or_else(|| {
                    anyhow!("execute-if not_equals requires value")
                })?;

            let expected = resolve_value(
                expected,
                &context.data,
            )?;

            Ok(actual != expected)
        }

        operator => Err(anyhow!(
            "Unsupported execute-if operator: {}",
            operator
        )),
    }
}