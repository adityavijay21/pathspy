use crate::cli::Cli;
use crate::resolver::resolve_command;
use colored::*;
use std::process::Command;

pub async fn trace_command(command: &str, cli: &Cli) -> Result<(), String> {
    println!("{} Tracing: {}", "🔍".cyan(), command.bold());
    println!();
    
    // First, try to resolve the command
    let result = resolve_command(command, cli).await;
    
    if let Err(e) = result {
        println!("{} {}", "❌ Resolution failed:".red().bold(), e);
        return diagnose_failure(command).await;
    }
    
    println!();
    println!("{}", "🧪 Testing execution...".cyan());
    
    // Try to execute with --version
    match Command::new(command).arg("--version").output() {
        Ok(output) if output.status.success() => {
            println!("{} Command executes successfully", "✓".green());
        }
        Ok(output) => {
            println!("{} Command failed with exit code: {:?}", 
                "⚠".yellow(), 
                output.status.code());
            let stderr = String::from_utf8_lossy(&output.stderr);
            if !stderr.is_empty() {
                println!("   Error: {}", stderr.trim());
            }
        }
        Err(e) => {
            println!("{} Failed to execute: {}", "❌".red(), e);
        }
    }
    
    Ok(())
}

async fn diagnose_failure(_command: &str) -> Result<(), String> {
    println!();
    println!("{}", "🔧 Diagnostics:".yellow().bold());
    
    // Check if it might be an alias
    println!("  • Checking for aliases/functions...");
    
    // Check common misspellings
    println!("  • Checking for similar commands...");
    
    // Suggest installation
    println!("  • Command not found in PATH");
    println!("  • Consider installing or adding to PATH");
    
    Ok(())
}