use anyhow::{Context, Result};
use std::fs;

use crate::models::execution_context::ExecutionContext;

pub fn persist_context(persist: &bool, context: &ExecutionContext) -> Result<()> {
    if!persist {
        return Ok(());
    }

    // Get the user's home directory
    let home_dir = dirs::home_dir()
        .context("Could not determine home directory")?;

    // ~/.simx/executions/
    let executions_dir = home_dir.join(".simx").join("executions");

    // Create directory if it doesn't exist
    fs::create_dir_all(&executions_dir)?;

    // Generate the execution file path
    let path = executions_dir.join(format!(
        "{}.json",
        context.run_id
    ));

    let json = serde_json::to_vec_pretty(context)?;

    let temporary_path = path.with_extension("tmp");

    fs::write(&temporary_path, json)?;

    fs::rename(&temporary_path, path)?;

    Ok(())
}