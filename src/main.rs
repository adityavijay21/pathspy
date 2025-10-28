mod cli;
mod resolver;
mod pathinfo;
mod conflict;
mod trace;
mod output;
mod alias;
mod cache;

use clap::Parser;
use cli::{Cli, Commands};
use colored::*;
use std::process;

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    let result = match &cli.command {
        Some(Commands::Path) => pathinfo::list_path_entries().await,
        Some(Commands::Conflicts) => conflict::detect_conflicts().await,
        Some(Commands::Trace { command }) => trace::trace_command(command, &cli).await,
        Some(Commands::Aliases) => alias::list_aliases().await,
        None => {
            if let Some(command) = &cli.command_name {
                resolver::resolve_command(command, &cli).await
            } else {
                eprintln!("{}", "Error: No command specified".red().bold());
                eprintln!("Use --help for usage information");
                process::exit(1);
            }
        }
    };

    if let Err(e) = result {
        eprintln!("{} {}", "Error:".red().bold(), e);
        process::exit(1);
    }
}