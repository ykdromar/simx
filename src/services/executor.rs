use crate::enums::run_state::RunStatus;
use crate::models::api::{ApiCallRecord, ApiRequestRecord, ApiResponseRecord};
use crate::models::execution_context::ExecutionContext;
use crate::models::workflow::{Workflow, WorkflowStep};
use crate::services::resolver::{resolve_string, resolve_value, resolve_map, get_path, set_path, remove_path};
use anyhow::{anyhow, Result};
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
        let items = get_path(
            &context.data,
            iterator_path,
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
            set_path(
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
        remove_path(&mut context.data, &format!("$.{}", variable))?;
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
            resolve_string(expression, &context.data)?
        }
        None => step.name.clone(),
    };

    context.current_step_id = Some(step_id.clone());

    let method = config.method.to_uppercase();

    let url = resolve_string(
        &config.url,
        &context.data,
    )?;

    let headers = if let Some(headers) = &config.headers {
        Some(resolve_map(headers, &context.data)?)
    } else {
        None
    };

    let query_params = if let Some(params) = &config.query_params {
        Some(resolve_map(params, &context.data)?)
    } else {
        None
    };

    let body = if let Some(template) = &config.request_body {
        Some(resolve_value(
            template,
            &context.data,
        )?)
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

    let (response_record, error_record) = match response {
        Ok(response) => {
            let response_record = ApiResponseRecord {
                status: response.status,
                body: response.body.clone(),
                headers: response.headers.clone(),
            };
            // log_response(&response_record);
            if let Some(response_path) = &config.response_path {
                let resolved_path = resolve_string(response_path,&context.data)?;
                set_path(
                    &mut context.data,
                    resolved_path.as_str(),
                    response.body.clone(),
                )?;
            }

            (Some(response_record), None)
        }

        Err(error) => {
            context.status = RunStatus::Failed;
            (None, Some(error.to_string()))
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

    Ok(())
}