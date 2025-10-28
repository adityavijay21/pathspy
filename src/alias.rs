use regex::Regex;
use std::fs;

pub async fn check_alias(command: &str) -> Result<Option<String>, String> {
    let home = dirs::home_dir().ok_or("Could not determine home directory")?;
    
    let config_files = vec![
        home.join(".bashrc"),
        home.join(".bash_profile"),
        home.join(".zshrc"),
        home.join(".config/fish/config.fish"),
    ];
    
    for file in config_files {
        if let Ok(content) = fs::read_to_string(&file) {
            if let Some(alias) = parse_alias(&content, command) {
                return Ok(Some(alias));
            }
            if let Some(func) = parse_function(&content, command) {
                return Ok(Some(func));
            }
        }
    }
    
    Ok(None)
}

fn parse_alias(content: &str, command: &str) -> Option<String> {
    let pattern = format!(r#"alias\s+{}=['"]?([^'"]+)['"]?"#, regex::escape(command));
    let re = Regex::new(&pattern).ok()?;
    
    for line in content.lines() {
        if let Some(caps) = re.captures(line) {
            return Some(caps.get(1)?.as_str().to_string());
        }
    }
    
    None
}

fn parse_function(content: &str, command: &str) -> Option<String> {
    let pattern = format!(r"function\s+{}\s*\{{", regex::escape(command));
    let re = Regex::new(&pattern).ok()?;
    
    if re.is_match(content) {
        return Some("<shell function>".to_string());
    }
    
    // Also check bash-style function definitions
    let pattern2 = format!(r"{}\s*\(\)\s*\{{", regex::escape(command));
    let re2 = Regex::new(&pattern2).ok()?;
    
    if re2.is_match(content) {
        return Some("<shell function>".to_string());
    }
    
    None
}

pub async fn list_aliases() -> Result<(), String> {
    use colored::*;
    
    let home = dirs::home_dir().ok_or("Could not determine home directory")?;
    
    println!("{}", "Shell Aliases & Functions:".bold().cyan());
    println!();
    
    let config_files = vec![
        ("Bash", home.join(".bashrc")),
        ("Bash Profile", home.join(".bash_profile")),
        ("Zsh", home.join(".zshrc")),
        ("Fish", home.join(".config/fish/config.fish")),
    ];
    
    for (shell, file) in config_files {
        if let Ok(content) = fs::read_to_string(&file) {
            println!("{} ({})", shell.bold(), file.display().to_string().dimmed());
            
            let alias_re = Regex::new(r#"alias\s+([^=]+)=['"]?([^'"]+)['"]?"#).unwrap();
            let func_re = Regex::new(r"(?:function\s+)?(\w+)\s*\(\)\s*\{").unwrap();
            
            for line in content.lines() {
                if let Some(caps) = alias_re.captures(line) {
                    let name = caps.get(1).unwrap().as_str().trim();
                    let value = caps.get(2).unwrap().as_str();
                    println!("  {} {} → {}", "→".yellow(), name.green(), value);
                } else if let Some(caps) = func_re.captures(line) {
                    let name = caps.get(1).unwrap().as_str();
                    println!("  {} {} (function)", "→".yellow(), name.green());
                }
            }
            println!();
        }
    }
    
    Ok(())
}