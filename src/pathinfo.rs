use colored::*;
use std::env;
use std::path::PathBuf;
use tokio::fs;

pub async fn list_path_entries() -> Result<(), String> {
    let path_env = env::var("PATH")
        .map_err(|_| "PATH environment variable not set")?;
    
    println!("{}", "PATH Directories:".bold().cyan());
    println!();
    
    let dirs: Vec<PathBuf> = path_env
        .split(':')
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .collect();
    
    for (idx, dir) in dirs.iter().enumerate() {
        let exists = dir.exists();
        let is_dir = dir.is_dir();
        
        let status = if exists && is_dir {
            "✓".green()
        } else if exists {
            "⚠".yellow()
        } else {
            "✗".red()
        };
        
        let mut info = format!("{} {}: {}", status, idx + 1, dir.display());
        
        if exists && is_dir {
            if let Ok(mut entries) = fs::read_dir(dir).await {
                let mut count = 0;
                while entries.next_entry().await.ok().flatten().is_some() {
                    count += 1;
                }
                info.push_str(&format!(" ({} items)", count).dimmed().to_string());
            }
        } else if exists {
            info.push_str(&" (not a directory)".yellow().to_string());
        } else {
            info.push_str(&" (does not exist)".red().to_string());
        }
        
        println!("{}", info);
    }
    
    Ok(())
}