use anyhow::Result;
use clap::Parser;

use simx::app::runner;
use simx::cli::args::Cli;

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    runner::run(cli).await
}