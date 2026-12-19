use std::collections::HashMap;
use crate::enums::run_state::RunStatus;
use crate::models::api::{ApiCallRecord, ApiRequestRecord, ApiResponseRecord};
use crate::models::execution_context::ExecutionContext;
use crate::models::workflow::{Workflow, WorkflowStep};
use crate::services::resolver::{get_value, render_template, resolve_json_template, set_value, value_to_string};
use anyhow::{anyhow, Result};
use serde_json::Value;
use crate::api_client::api_client::{ApiClient, ApiResponse};
use crate::services::condition_evaluator::evaluate_condition;
use crate::logger::output::{log_step_failure, log_step_start, log_step_success};
use crate::services::recorder::persist_context;

pub async fn execute_workflow(workflow: &Workflow, context: &mut ExecutionContext) -> Result<()> {
    context.status = RunStatus::Running;
    persist_context(&workflow.persist,&context)?;

    let api_client = ApiClient::new();

    for step in &workflow.steps {
        let result = execute_step(
            workflow,
            step,
            context,
            &api_client
        ).await;

        if let Err(error) = result {
            context.status = RunStatus::Failed;
            persist_context(&workflow.persist, &context)?;
            return Err(error);
        }
    }

    context.status = RunStatus::Completed;
    persist_context(&workflow.persist, &context)?;
    Ok(())
}

async fn execute_step(workflow: &Workflow, step: &WorkflowStep, context: &mut ExecutionContext, api_client: &ApiClient) -> Result<()> {
    if let Some(condition) = &step.execute_if {
        if !evaluate_condition(condition, context)? {
            return Ok(());
        }
    }

    if let Some(iterator_path) = &step.for_each {
        let resolved_path = render_template(&context.data,iterator_path)?;
        let items = get_value(
            &context.data,
            resolved_path.as_str(),
        )?;

        let items = items
            .as_array()
            .ok_or_else(|| {
                anyhow!(
                    "for-each '{}' must resolve to an array",
                    iterator_path
                )
            })?
            .clone();

        let variable = step.r#as.as_deref().unwrap_or("item");

        for (index,item) in items.into_iter().enumerate() {
            set_value(
                &mut context.data,
                &format!("$.{}", variable),
                item,
            )?;

            let start = log_step_start(
                &step.name,
                Some(index + 1),
            );

            let result = execute_http_step(
                workflow,
                step,
                context,
                api_client,
            ).await;

            match result {
                Ok(()) => {
                    log_step_success(&step.name, start);
                }
                Err(error) => {
                    log_step_failure(
                        &step.name,
                        start,
                        &error.to_string(),
                    );
                    return Err(error);
                }
            }
        }
        set_value(&mut context.data, &format!("$.{}", variable),Value::Null)?;
    }else {
        let start = log_step_start(&step.name, None);
        match execute_http_step(workflow,step, context, api_client).await{
            Ok(()) => {
                log_step_success(&step.name, start);
            }
            Err(error) => {
                log_step_failure(
                    &step.name,
                    start,
                    &error.to_string(),
                );
                return Err(error);
            }
        };
    }

    Ok(())
}


async fn execute_http_step(workflow: &Workflow, step: &WorkflowStep, context: &mut ExecutionContext, api_client: &ApiClient) -> Result<()> {
    let config = &step.config;

    let step_id = match &step.step_id {
        Some(expression) => {
            render_template(&context.data, expression)?
        }
        None => step.name.clone(),
    };

    context.current_step_id = Some(step_id.clone());

    let method = config.method.to_uppercase();

    let url = render_template(&context.data, &config.url)?;

    let headers = if let Some(headers) = &config.headers {
        let mut headers_map = HashMap::new();
        for (key, value) in headers {
            let value = resolve_json_template(&context.data, &value)?;
            headers_map.insert (key.clone(), value_to_string(&value));
        }
        Some(headers_map)
    } else {
        None
    };

    let query_params = if let Some(params) = &config.query_params {
        let mut params_map = HashMap::new();
        for (key, value) in params {
            let value = resolve_json_template(&context.data, &value)?;
            params_map.insert (key.clone(), value_to_string(&value));
        }
        Some(params_map)
    } else {
        None
    };

    let body = if let Some(template) = &config.request_body {
        Some(resolve_json_template(&context.data, &template)?)
    } else {
        None
    };

    let request_record = ApiRequestRecord {
        base_url: url.clone(),
        method: method.clone(),
        headers: headers.clone(),
        query_params: query_params.clone(),
        body: body.clone(),
    };

    // log_request(&request_record);

    let response: Result<ApiResponse> = api_client.call(
        &method, &url, query_params, headers, body
    ).await;

    let (response_record, error_record, request_error) = match response {
        Ok(response) => {
            let response_record = ApiResponseRecord {
                status: response.status,
                body: response.body.clone(),
                headers: response.headers.clone(),
            };
            // log_response(&response_record);
            if let Some(response_path) = &config.response_path {
                let resolved_path = render_template(&context.data, &response_path)?;
                set_value(
                    &mut context.data,
                    resolved_path.as_str(),
                    response.body.clone(),
                )?;
            }

            (Some(response_record), None, None)
        }

        Err(error) => {
            context.status = RunStatus::Failed;
            let message = error.to_string();
            (None, Some(message), Some(error))
        }
    };

    let api_call_record = ApiCallRecord {
        name: step.name.clone(),
        step_id,
        request: request_record,
        response: response_record,
        error: error_record,
    };

    context.api_calls.push(api_call_record);

    persist_context(&workflow.persist, &context)?;

    if let Some(error) = request_error {
        context.status = RunStatus::Failed;
        return Err(error.context(format!("Step '{}' request failed", step.name)));
    }

    Ok(())
}
