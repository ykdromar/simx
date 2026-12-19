use anyhow::{Context, Result};

use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::cli::args::Cli;
use crate::enums::run_state::RunStatus;
use crate::models::execution_context::ExecutionContext;
use crate::models::workflow::Workflow;
use crate::services::executor;
use crate::logger::output as log;
use crate::services::recorder;

pub async fn run(cli: Cli) -> Result<()> {
    // 1. Load workflow YAML.
    let yaml = fs::read_to_string(&cli.workflow)
        .with_context(|| {
            format!(
                "Failed to read workflow file: {}",
                cli.workflow.display()
            )
        })?;

    let workflow: Workflow = yaml_serde::from_str(&yaml)
        .context("Failed to parse workflow YAML")?;

    // 2. Load external runtime input.
    let input = fs::read_to_string(&cli.input)
        .with_context(|| {
            format!(
                "Failed to read input file: {}",
                cli.input.display()
            )
        })?;

    let initial_data = serde_json::from_str(&input)
        .context("Failed to parse input JSON")?;

    // 3. Generate run ID.
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)?
        .as_millis();

    let run_id = format!("run_{}", timestamp);

    log::print_banner();

    log::print_section("WORKFLOW EXECUTION");

    log::key_value("Workflow", &workflow.name);
    log::key_value("Version", &workflow.version);
    log::key_value("Steps", &workflow.steps.len().to_string());
    log::key_value("Run ID", &run_id);

    // 4. Create execution context.
    let mut context = ExecutionContext::new(
        run_id,
        workflow.name.clone(),
        workflow.variables.clone(),
        initial_data,
    );

    println!();

    log::info("Starting workflow execution...");

    // 5. Execute workflow.
    let result = executor::execute_workflow(
        &workflow,
        &mut context,
    )
        .await;

    match &result {
        Ok(()) => {
            context.status = RunStatus::Completed;
            log::success("Workflow completed successfully.");
        }

        Err(error) => {
            context.status = RunStatus::Failed;
            log::error(&format!("Workflow execution failed: {}", error));
        }
    }

    // 6. Print execution summary.
    log::print_section("EXECUTION SUMMARY");

    log::key_value("Run ID", &context.run_id);
    log::key_value("Status", &format!("{:?}", context.status));
    log::key_value("API Calls", &context.api_calls.len().to_string());
    if workflow.persist {
        let path = recorder::execution_file_path(&context.run_id)?;
        log::key_value("Execution File", &log::file_link(&path));
    }

    result
}
