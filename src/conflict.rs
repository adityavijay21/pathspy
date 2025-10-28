use colored::*;
use std::collections::HashMap;
use std::env;
use std::path::PathBuf;
use tokio::fs;

pub async fn detect_conflicts() -> Result<(), String> {
    let path_env = env::var("PATH")
        .map_err(|_| "PATH environment variable not set")?;
    
    let dirs: Vec<PathBuf> = path_env
        .split(':')
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .filter(|p| p.exists() && p.is_dir())
        .collect();
    
    let mut commands: HashMap<String, Vec<PathBuf>> = HashMap::new();
    
    for dir in dirs {
        if let Ok(mut entries) = fs::read_dir(&dir).await {
            while let Ok(Some(entry)) = entries.next_entry().await {
                if let Ok(name) = entry.file_name().into_string() {
                    commands.entry(name)
                        .or_insert_with(Vec::new)
                        .push(entry.path());
                }
            }
        }
    }
    
    let conflicts: Vec<_> = commands.iter()
        .filter(|(_, paths)| paths.len() > 1)
        .collect();
    
    if conflicts.is_empty() {
        println!("{}", "✓ No conflicts detected".green().bold());
        return Ok(());
    }
    
    println!("{} {} shadowed binaries found:", 
        "⚠".yellow(), 
        conflicts.len().to_string().bold());
    println!();
    
    for (name, paths) in conflicts {
        println!("{} {}", "🔸".yellow(), name.bold());
        for (idx, path) in paths.iter().enumerate() {
            let marker = if idx == 0 { "→" } else { " " };
            let color = if idx == 0 { path.display().to_string().green() } else { path.display().to_string().dimmed() };
            println!("  {} {}", marker, color);
        }
        println!();
    }
    
    Ok(())
}