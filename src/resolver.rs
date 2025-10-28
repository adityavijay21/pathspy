use crate::cli::Cli;
use crate::output::{CommandInfo, OutputFormatter};
use crate::alias::check_alias;
use crate::cache::{Cache, CacheEntry};
use colored::*;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use chrono::{DateTime, Local};

pub async fn resolve_command(command: &str, cli: &Cli) -> Result<(), String> {
    // Check cache first
    if cli.cache {
        let cache = Cache::load();
        if let Some(entry) = cache.get(command) {
            if !entry.is_expired() {
                return output_cached_result(entry, cli);
            }
        }
    }

    // Check for shell aliases/functions
    if let Some(alias_info) = check_alias(command).await? {
        if !cli.json && !cli.short {
            println!("{} {}", "🔍".cyan(), command.bold());
            println!("{} {} → {}", "➡".yellow(), "Alias:".bold(), alias_info);
        }
    }

    let path_dirs = get_path_dirs()?;
    let mut matches = Vec::new();
    let mut seen_paths = std::collections::HashSet::new();

    for dir in &path_dirs {
        let candidate = dir.join(command);
        if candidate.exists() {
            let canonical = candidate.canonicalize().unwrap_or(candidate.clone());
            
            // Skip if we've already seen this canonical path
            if !seen_paths.insert(canonical) {
                continue;
            }
            
            let info = get_command_info(&candidate, command).await?;
            matches.push(info);
            
            if !cli.all {
                break;
            }
        }
    }

    if matches.is_empty() {
        return Err(format!("Command '{}' not found in PATH", command));
    }

    // Cache the result
    if cli.cache && !matches.is_empty() {
        let mut cache = Cache::load();
        cache.insert(command.to_string(), CacheEntry::new(&matches[0]));
        cache.save();
    }

    OutputFormatter::output(&matches, cli)?;
    Ok(())
}

async fn get_command_info(path: &Path, command: &str) -> Result<CommandInfo, String> {
    let metadata = fs::metadata(path)
        .map_err(|e| format!("Failed to read metadata: {}", e))?;
    
    let permissions = metadata.permissions();
    let mode = permissions.mode();
    let is_executable = mode & 0o111 != 0;
    
    // Resolve symlinks
    let (resolved_path, is_symlink) = resolve_symlink(path)?;
    
    // Determine type
    let file_type = if is_symlink {
        "symlink".to_string()
    } else if is_script(&resolved_path)? {
        "script".to_string()
    } else {
        "binary".to_string()
    };
    
    // Get version
    let version = get_version(&resolved_path).await;
    
    // Get modified time
    let modified: DateTime<Local> = metadata.modified()
        .map_err(|e| format!("Failed to read modified time: {}", e))?
        .into();
    
    // Check for issues
    let mut issues = Vec::new();
    if !is_executable {
        issues.push("Missing execute permission".to_string());
    }
    
    if is_symlink && !resolved_path.exists() {
        issues.push(format!("Broken symlink: {} → {}", 
            path.display(), 
            fs::read_link(path).unwrap_or_default().display()));
    }

    Ok(CommandInfo {
        command: command.to_string(),
        path: path.to_path_buf(),
        resolved_path,
        file_type,
        is_executable,
        permissions: format!("{:o}", mode & 0o777),
        version,
        modified: modified.format("%Y-%m-%d %H:%M:%S").to_string(),
        issues,
    })
}

fn resolve_symlink(path: &Path) -> Result<(PathBuf, bool), String> {
    let mut current = path.to_path_buf();
    let mut is_symlink = false;
    let mut seen = std::collections::HashSet::new();
    
    while current.is_symlink() {
        is_symlink = true;
        
        if !seen.insert(current.clone()) {
            return Err("Circular symlink detected".to_string());
        }
        
        let target = fs::read_link(&current)
            .map_err(|e| format!("Failed to read symlink: {}", e))?;
        
        current = if target.is_absolute() {
            target
        } else {
            current.parent().unwrap().join(target)
        };
    }
    
    Ok((current, is_symlink))
}

fn is_script(path: &Path) -> Result<bool, String> {
    let mut file = fs::File::open(path)
        .map_err(|e| format!("Failed to open file: {}", e))?;
    
    let mut buffer = [0u8; 2];
    use std::io::Read;
    
    if file.read_exact(&mut buffer).is_ok() {
        Ok(buffer == *b"#!")
    } else {
        Ok(false)
    }
}

async fn get_version(path: &Path) -> Option<String> {
    let output = Command::new(path)
        .arg("--version")
        .output()
        .ok()?;
    
    if output.status.success() {
        let version = String::from_utf8_lossy(&output.stdout)
            .lines()
            .next()?
            .to_string();
        Some(version)
    } else {
        None
    }
}

fn get_path_dirs() -> Result<Vec<PathBuf>, String> {
    let path_env = std::env::var("PATH")
        .map_err(|_| "PATH environment variable not set")?;
    
    Ok(path_env
        .split(':')
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .filter(|p| p.exists() && p.is_dir())
        .collect())
}

fn output_cached_result(entry: &CacheEntry, cli: &Cli) -> Result<(), String> {
    if cli.short {
        println!("{}", entry.path);
    } else if cli.json {
        println!("{}", serde_json::to_string_pretty(entry).unwrap());
    } else {
        println!("{} {} (cached)", "🔍".cyan(), entry.command.bold());
        println!("{} {}", "📍 Path:".green(), entry.path);
    }
    Ok(())
}