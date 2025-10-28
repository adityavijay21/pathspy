use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "pathspy")]
#[command(author, version, about = "Debug command resolution, PATH conflicts, and binary issues", long_about = None)]
pub struct Cli {
    /// Command name to inspect
    pub command_name: Option<String>,

    /// Show all matching binaries in PATH
    #[arg(short, long)]
    pub all: bool,

    /// Output in JSON format
    #[arg(short, long)]
    pub json: bool,

    /// Short output (just resolved path)
    #[arg(short, long)]
    pub short: bool,

    /// Use cached results
    #[arg(short, long)]
    pub cache: bool,

    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand)]
pub enum Commands {
    /// List all PATH entries
    Path,
    
    /// Detect conflicting binaries in PATH
    Conflicts,
    
    /// Trace command resolution and diagnose issues
    Trace {
        /// Command to trace
        command: String,
    },
    
    /// List shell aliases and functions
    Aliases,
}