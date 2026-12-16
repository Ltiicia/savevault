use std::collections::{BTreeSet, HashMap};
use std::path::Path;

use serde::Deserialize;
use tokio::process::Command;

use crate::domain::models::{GameEntry, LudusaviDiscoveredGame, LudusaviScanResult};

#[derive(Debug, Deserialize)]
struct LudusaviApiOutput {
    games: Option<HashMap<String, LudusaviGameRecord>>,
}

#[derive(Debug, Deserialize)]
struct LudusaviGameRecord {
    files: Option<HashMap<String, serde_json::Value>>,
}

fn collapse_nested_directories(candidates: BTreeSet<String>) -> Vec<String> {
    let mut sorted_paths: Vec<String> = candidates.into_iter().collect();
    sorted_paths.sort_by_key(|path_text| path_text.len());

    let mut roots: Vec<String> = Vec::new();
    for candidate in sorted_paths {
        let candidate_path = Path::new(&candidate);
        let is_nested = roots
            .iter()
            .any(|existing| candidate_path.starts_with(Path::new(existing)));
        if !is_nested {
            roots.push(candidate);
        }
    }
    roots
}

#[cfg(target_os = "windows")]
fn configure_background_command(command: &mut Command) {
    command.creation_flags(0x08000000);
}

#[cfg(not(target_os = "windows"))]
fn configure_background_command(_command: &mut Command) {}

pub async fn scan_ludusavi_games(existing_games: &[GameEntry]) -> LudusaviScanResult {
    let mut command = Command::new("ludusavi");
    command.args(["backup", "--preview", "--api"]);
    configure_background_command(&mut command);
    let command_result = command.output().await;

    let Ok(output) = command_result else {
        return LudusaviScanResult {
            available: false,
            games: Vec::new(),
            raw_message: "ludusavi binary not found in PATH".to_string(),
        };
    };

    if !output.status.success() {
        let stderr_text = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return LudusaviScanResult {
            available: true,
            games: Vec::new(),
            raw_message: format!("ludusavi exited with error: {stderr_text}"),
        };
    }

    let stdout_text = String::from_utf8_lossy(&output.stdout).to_string();
    let parsed: LudusaviApiOutput = match serde_json::from_str(&stdout_text) {
        Ok(value) => value,
        Err(error) => {
            return LudusaviScanResult {
                available: true,
                games: Vec::new(),
                raw_message: format!("Failed to parse ludusavi JSON output: {error}"),
            };
        }
    };

    let Some(games_map) = parsed.games else {
        return LudusaviScanResult {
            available: true,
            games: Vec::new(),
            raw_message: "No games reported by ludusavi".to_string(),
        };
    };

    let tracked_names: BTreeSet<String> = existing_games
        .iter()
        .map(|game| game.name.trim().to_lowercase())
        .collect();

    let mut discovered = Vec::new();

    for (game_name, record) in games_map {
        let Some(files_map) = record.files else {
            continue;
        };

        let mut directory_candidates = BTreeSet::new();
        for file_path_str in files_map.keys() {
            let file_path = Path::new(file_path_str);
            let target_dir = if file_path.is_dir() {
                Some(file_path)
            } else {
                file_path.parent()
            };
            let Some(valid_dir) = target_dir else {
                continue;
            };
            if valid_dir.exists() && valid_dir.is_dir() {
                directory_candidates.insert(valid_dir.to_string_lossy().to_string());
            }
        }

        let collapsed_paths = collapse_nested_directories(directory_candidates);
        if collapsed_paths.is_empty() {
            continue;
        }

        let already_tracked = tracked_names.contains(&game_name.trim().to_lowercase());
        discovered.push(LudusaviDiscoveredGame {
            name: game_name,
            save_paths: collapsed_paths,
            already_tracked,
        });
    }

    discovered.sort_by(|left, right| left.name.to_lowercase().cmp(&right.name.to_lowercase()));

    LudusaviScanResult {
        available: true,
        raw_message: format!("Detected {} games via ludusavi", discovered.len()),
        games: discovered,
    }
}
