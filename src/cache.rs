use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};
use crate::output::CommandInfo;

const CACHE_DURATION_SECS: u64 = 3600; // 1 hour

#[derive(Debug, Serialize, Deserialize)]
pub struct CacheEntry {
    pub command: String,
    pub path: String,
    pub timestamp: u64,
}

impl CacheEntry {
    pub fn new(info: &CommandInfo) -> Self {
        Self {
            command: info.command.clone(),
            path: info.resolved_path.display().to_string(),
            timestamp: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        }
    }
    
    pub fn is_expired(&self) -> bool {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        now - self.timestamp > CACHE_DURATION_SECS
    }
}

pub struct Cache {
    entries: HashMap<String, CacheEntry>,
    path: std::path::PathBuf,
}

impl Cache {
    pub fn load() -> Self {
        let home = dirs::home_dir().expect("Could not determine home directory");
        let cache_dir = home.join(".pathspy");
        let cache_file = cache_dir.join("cache.json");
        
        let entries = if cache_file.exists() {
            fs::read_to_string(&cache_file)
                .ok()
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or_default()
        } else {
            HashMap::new()
        };
        
        Self {
            entries,
            path: cache_file,
        }
    }
    
    pub fn get(&self, command: &str) -> Option<&CacheEntry> {
        self.entries.get(command)
    }
    
    pub fn insert(&mut self, command: String, entry: CacheEntry) {
        self.entries.insert(command, entry);
    }
    
    pub fn save(&self) {
        if let Some(parent) = self.path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        
        if let Ok(json) = serde_json::to_string_pretty(&self.entries) {
            let _ = fs::write(&self.path, json);
        }
    }
}