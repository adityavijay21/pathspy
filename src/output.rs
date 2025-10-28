use colored::*;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use crate::cli::Cli;

#[derive(Debug, Serialize, Deserialize)]
pub struct CommandInfo {
    pub command: String,
    pub path: PathBuf,
    pub resolved_path: PathBuf,
    pub file_type: String,
    pub is_executable: bool,
    pub permissions: String,
    pub version: Option<String>,
    pub modified: String,
    pub issues: Vec<String>,
}

pub struct OutputFormatter;

impl OutputFormatter {
    pub fn output(matches: &[CommandInfo], cli: &Cli) -> Result<(), String> {
        if cli.short {
            Self::output_short(matches)
        } else if cli.json {
            Self::output_json(matches)
        } else {
            Self::output_pretty(matches)
        }
    }
    
    fn output_short(matches: &[CommandInfo]) -> Result<(), String> {
        if let Some(first) = matches.first() {
            println!("{}", first.resolved_path.display());
        }
        Ok(())
    }
    
    fn output_json(matches: &[CommandInfo]) -> Result<(), String> {
        let json = serde_json::to_string_pretty(matches)
            .map_err(|e| format!("Failed to serialize JSON: {}", e))?;
        println!("{}", json);
        Ok(())
    }
    
    fn output_pretty(matches: &[CommandInfo]) -> Result<(), String> {
        for (idx, info) in matches.iter().enumerate() {
            if idx > 0 {
                println!();
                println!("{}", "─".repeat(60).dimmed());
                println!();
            }
            
            println!("{} {}", "🔍".cyan(), info.command.bold());
            
            if !info.issues.is_empty() {
                for issue in &info.issues {
                    println!("{} {}", "❌".red(), issue.red());
                }
                println!();
            }
            
            println!("{} {}", "📍 Path:".green(), info.path.display());
            
            if info.path != info.resolved_path {
                println!("{} {}", "🔗 Resolves to:".blue(), info.resolved_path.display());
            }
            
            let type_icon = match info.file_type.as_str() {
                "binary" => "⚙️",
                "script" => "📜",
                "symlink" => "🔗",
                _ => "📄",
            };
            
            println!("{} {} {}", type_icon, "Type:".cyan(), info.file_type);
            
            let perm_color = if info.is_executable {
                info.permissions.green()
            } else {
                info.permissions.red()
            };
            println!("{} {}", "🔒 Permissions:".cyan(), perm_color);
            
            if let Some(version) = &info.version {
                println!("{} {}", "📌 Version:".cyan(), version.dimmed());
            }
            
            println!("{} {}", "🕒 Modified:".cyan(), info.modified.dimmed());
            
            if idx == 0 && matches.len() > 1 {
                println!();
                println!("{} This binary shadows {} other location(s)", 
                    "⚠".yellow(), 
                    (matches.len() - 1).to_string().bold());
            }
        }
        
        Ok(())
    }
}