use clap::{Parser, Subcommand};
use anyhow::Result;

mod config;
mod registry;
mod allocator;
mod scanner;
mod compose;
mod cli;

use cli::CliHandler;

#[derive(Parser)]
#[command(name = "portmgr")]
#[command(about = "A developer tool for managing ports in local development")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize port management for current repository
    Init,
    /// Scan for ports currently in use
    Scan,
    /// Allocate ports based on policy
    Alloc,
    /// Apply port configuration to Docker Compose
    Apply {
        #[arg(value_enum)]
        target: ApplyTarget,
    },
    /// Show summary with clickable URLs
    Summary,
    /// Try a GitHub repository
    Try {
        /// GitHub repository URL
        repo_url: String,
    },
}

#[derive(clap::ValueEnum, Clone)]
enum ApplyTarget {
    Compose,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let mut handler = CliHandler::new().await?;

    match cli.command {
        Commands::Init => handler.init().await,
        Commands::Scan => handler.scan().await,
        Commands::Alloc => handler.alloc().await,
        Commands::Apply { target } => match target {
            ApplyTarget::Compose => handler.apply_compose().await,
        },
        Commands::Summary => handler.summary().await,
        Commands::Try { repo_url } => handler.try_repo(repo_url).await,
    }
}