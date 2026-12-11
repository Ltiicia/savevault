use std::fs;
use std::path::PathBuf;

use crate::domain::models::AppConfig;

pub fn resolve_config_file_path() -> Result<PathBuf, String> {
    let config_root = dirs::config_dir()
        .ok_or_else(|| "Could not resolve XDG config directory".to_string())?;
    Ok(config_root.join("savevault").join("config.json"))
}

pub fn resolve_local_backup_root() -> Result<PathBuf, String> {
    let data_root = dirs::data_local_dir()
        .ok_or_else(|| "Could not resolve XDG local data directory".to_string())?;
    Ok(data_root.join("savevault").join("local-backups"))
}

pub fn load_config() -> Result<AppConfig, String> {
    let config_path = resolve_config_file_path()?;
    if !config_path.exists() {
        let default_config = AppConfig::default();
        save_config(&default_config)?;
        return Ok(default_config);
    }

    let raw_content = fs::read_to_string(&config_path)
        .map_err(|error| format!("Failed to read config file: {error}"))?;
    if raw_content.trim().is_empty() {
        return Ok(AppConfig::default());
    }

    let parsed: AppConfig = serde_json::from_str(&raw_content)
        .map_err(|error| format!("Failed to parse config JSON: {error}"))?;
    Ok(parsed)
}

pub fn save_config(config: &AppConfig) -> Result<(), String> {
    let config_path = resolve_config_file_path()?;
    let parent_directory = config_path
        .parent()
        .ok_or_else(|| "Invalid config file parent directory".to_string())?;
    fs::create_dir_all(parent_directory)
        .map_err(|error| format!("Failed to create config directory: {error}"))?;

    let serialized = serde_json::to_string_pretty(config)
        .map_err(|error| format!("Failed to serialize config JSON: {error}"))?;

    let temp_path = parent_directory.join("config.json.tmp");
    fs::write(&temp_path, serialized)
        .map_err(|error| format!("Failed to write temporary config file: {error}"))?;
    fs::rename(&temp_path, &config_path)
        .map_err(|error| format!("Failed to finalize atomic config write: {error}"))?;
    Ok(())
}
