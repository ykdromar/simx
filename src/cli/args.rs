use clap::Parser;
use std::path::PathBuf;

/// Execute YAML-defined HTTP workflows.
#[derive(Parser, Debug)]
#[command(
    name = "simx",
    version,
    about = "A YAML-driven HTTP workflow engine"
)]
pub struct Cli {
    /// Path to workflow YAML file
    #[arg(value_name = "WORKFLOW")]
    pub workflow: PathBuf,

    /// Path to initial input JSON file
    #[arg(value_name = "INPUT")]
    pub input: PathBuf,
}