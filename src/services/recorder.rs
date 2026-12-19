use anyhow::{Context, Result};
use std::fs;
use std::path::PathBuf;

use crate::models::execution_context::ExecutionContext;

pub fn execution_file_path(run_id: &str) -> Result<PathBuf> {
    let home_dir = dirs::home_dir()
        .context("Could not determine home directory")?;

    Ok(home_dir
        .join(".simx")
        .join("executions")
        .join(format!("{}.json", run_id)))
}

pub fn persist_context(persist: &bool, context: &ExecutionContext) -> Result<()> {
    if!persist {
        return Ok(());
    }

    let path = execution_file_path(&context.run_id)?;
    let executions_dir = path
        .parent()
        .context("Execution file path has no parent directory")?;

    // Create directory if it doesn't exist
    fs::create_dir_all(&executions_dir)?;

    let json = serde_json::to_vec_pretty(context)?;

    let temporary_path = path.with_extension("tmp");

    fs::write(&temporary_path, json)?;

    fs::rename(&temporary_path, path)?;

    Ok(())
}
