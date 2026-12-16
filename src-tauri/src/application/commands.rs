use std::collections::BTreeSet;
use std::path::Path;

use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

use crate::application::service::{
    emit_state_changed, execute_check_all_games, execute_check_game, execute_restore_game,
    execute_set_global_auto_sync, execute_sync_all_games, execute_sync_game,
};
use crate::application::state::AppState;
use crate::domain::models::{
    sanitize_remote_folder_name, ApiResponse, AppConfig, GameEntry, GameInput,
    LudusaviDiscoveredGame, LudusaviScanResult, OperationLogEntry, RcloneHealthStatus,
    SteamCoverMatch, SyncStatus,
};
use crate::infrastructure::{ludusavi, rclone, steam};

fn normalize_save_paths(raw_paths: &[String]) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut normalized = Vec::new();
    for raw_path in raw_paths {
        let trimmed = raw_path.trim();
        if trimmed.is_empty() {
            continue;
        }
        let cleaned = trimmed.trim_end_matches(['/', '\\']).to_string();
        let final_path = if cleaned.is_empty() {
            "/".to_string()
        } else if cleaned.len() == 2 && cleaned.ends_with(':') {
            format!("{cleaned}\\")
        } else {
            cleaned
        };
        if seen.insert(final_path.clone()) {
            normalized.push(final_path);
        }
    }
    normalized
}

fn normalize_cover_url(raw_cover: Option<String>) -> Option<String> {
    raw_cover.and_then(|value| {
        let trimmed = value.trim().to_string();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed)
        }
    })
}

fn build_unique_remote_folder_name(name: &str, existing_games: &[GameEntry]) -> String {
    let base_slug = sanitize_remote_folder_name(name);
    let used_slugs: BTreeSet<String> = existing_games
        .iter()
        .map(|game| game.remote_folder_name.to_lowercase())
        .collect();

    if !used_slugs.contains(&base_slug.to_lowercase()) {
        return base_slug;
    }

    let mut suffix = 2usize;
    loop {
        let candidate = format!("{base_slug}_{suffix}");
        if !used_slugs.contains(&candidate.to_lowercase()) {
            return candidate;
        }
        suffix += 1;
    }
}

#[tauri::command]
pub async fn get_app_config(state: State<'_, AppState>) -> Result<ApiResponse<AppConfig>, String> {
    let config = state.get_config_snapshot().await;
    Ok(ApiResponse::ok(config))
}

#[tauri::command]
pub async fn check_rclone_status(
    state: State<'_, AppState>,
) -> Result<ApiResponse<RcloneHealthStatus>, String> {
    let config = state.get_config_snapshot().await;
    let health = rclone::check_rclone_health(&config.remote_base_path).await;
    Ok(ApiResponse::ok(health))
}

#[tauri::command]
pub async fn set_remote_base_path(
    app_handle: AppHandle,
    state: State<'_, AppState>,
    remote_base_path: String,
) -> Result<ApiResponse<AppConfig>, String> {
    let trimmed = remote_base_path.trim().to_string();
    if trimmed.is_empty() || !trimmed.contains(':') {
        return Ok(ApiResponse::err(
            "Remote base path must include an rclone remote name (e.g. gdrive:GameSaves)",
        ));
    }

    let result = state
        .mutate_config(|config| {
            config.remote_base_path = trimmed;
            Ok(config.clone())
        })
        .await;

    match result {
        Ok(updated_config) => {
            emit_state_changed(&app_handle);
            Ok(ApiResponse::ok(updated_config))
        }
        Err(error) => Ok(ApiResponse::err(error)),
    }
}

#[tauri::command]
pub async fn set_global_auto_sync(
    app_handle: AppHandle,
    state: State<'_, AppState>,
    enabled: bool,
) -> Result<ApiResponse<bool>, String> {
    match execute_set_global_auto_sync(&app_handle, &state, enabled).await {
        Ok(value) => Ok(ApiResponse::ok(value)),
        Err(error) => Ok(ApiResponse::err(error)),
    }
}

#[tauri::command]
pub async fn add_game(
    app_handle: AppHandle,
    state: State<'_, AppState>,
    input: GameInput,
) -> Result<ApiResponse<GameEntry>, String> {
    let trimmed_name = input.name.trim().to_string();
    if trimmed_name.is_empty() {
        return Ok(ApiResponse::err("Game name cannot be empty"));
    }

    let normalized_paths = normalize_save_paths(&input.save_paths);
    if normalized_paths.is_empty() {
        return Ok(ApiResponse::err(
            "Provide at least one local save folder path",
        ));
    }

    let normalized_cover = normalize_cover_url(input.cover_url);
    let auto_sync = input.auto_sync;

    let result = state
        .mutate_config(|config| {
            let remote_folder_name = build_unique_remote_folder_name(&trimmed_name, &config.games);
            let new_game = GameEntry {
                id: uuid::Uuid::new_v4().to_string(),
                name: trimmed_name,
                remote_folder_name,
                save_paths: normalized_paths,
                cover_url: normalized_cover,
                auto_sync,
                status: SyncStatus::Untracked,
                last_synced_at: None,
                last_checked_at: None,
                last_error: None,
            };
            config.games.push(new_game.clone());
            Ok(new_game)
        })
        .await;

    match result {
        Ok(created_game) => {
            state.request_watcher_reload();
            emit_state_changed(&app_handle);
            Ok(ApiResponse::ok(created_game))
        }
        Err(error) => Ok(ApiResponse::err(error)),
    }
}

#[tauri::command]
pub async fn update_game(
    app_handle: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
    input: GameInput,
) -> Result<ApiResponse<GameEntry>, String> {
    let trimmed_name = input.name.trim().to_string();
    if trimmed_name.is_empty() {
        return Ok(ApiResponse::err("Game name cannot be empty"));
    }

    let normalized_paths = normalize_save_paths(&input.save_paths);
    if normalized_paths.is_empty() {
        return Ok(ApiResponse::err(
            "Provide at least one local save folder path",
        ));
    }

    let normalized_cover = normalize_cover_url(input.cover_url);
    let auto_sync = input.auto_sync;

    let result = state
        .mutate_config(|config| {
            let target_game = config
                .games
                .iter_mut()
                .find(|game| game.id == game_id)
                .ok_or_else(|| "Game not found".to_string())?;
            target_game.name = trimmed_name;
            target_game.save_paths = normalized_paths;
            target_game.cover_url = normalized_cover;
            target_game.auto_sync = auto_sync;
            Ok(target_game.clone())
        })
        .await;

    match result {
        Ok(updated_game) => {
            state.request_watcher_reload();
            emit_state_changed(&app_handle);
            Ok(ApiResponse::ok(updated_game))
        }
        Err(error) => Ok(ApiResponse::err(error)),
    }
}

#[tauri::command]
pub async fn remove_game(
    app_handle: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
) -> Result<ApiResponse<bool>, String> {
    let result = state
        .mutate_config(|config| {
            let previous_len = config.games.len();
            config.games.retain(|game| game.id != game_id);
            if config.games.len() == previous_len {
                return Err("Game not found".to_string());
            }
            Ok(true)
        })
        .await;

    match result {
        Ok(removed) => {
            state.request_watcher_reload();
            emit_state_changed(&app_handle);
            Ok(ApiResponse::ok(removed))
        }
        Err(error) => Ok(ApiResponse::err(error)),
    }
}

#[tauri::command]
pub async fn toggle_game_auto_sync(
    app_handle: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
    auto_sync: bool,
) -> Result<ApiResponse<GameEntry>, String> {
    let result = state
        .mutate_config(|config| {
            let target_game = config
                .games
                .iter_mut()
                .find(|game| game.id == game_id)
                .ok_or_else(|| "Game not found".to_string())?;
            target_game.auto_sync = auto_sync;
            Ok(target_game.clone())
        })
        .await;

    match result {
        Ok(updated_game) => {
            emit_state_changed(&app_handle);
            Ok(ApiResponse::ok(updated_game))
        }
        Err(error) => Ok(ApiResponse::err(error)),
    }
}

#[tauri::command]
pub async fn check_game_status(
    app_handle: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
) -> Result<ApiResponse<GameEntry>, String> {
    match execute_check_game(&app_handle, &state, &game_id).await {
        Ok(updated_game) => Ok(ApiResponse::ok(updated_game)),
        Err(error) => Ok(ApiResponse::err(error)),
    }
}

#[tauri::command]
pub async fn check_all_games(
    app_handle: AppHandle,
    state: State<'_, AppState>,
) -> Result<ApiResponse<Vec<GameEntry>>, String> {
    match execute_check_all_games(&app_handle, &state).await {
        Ok(games) => Ok(ApiResponse::ok(games)),
        Err(error) => Ok(ApiResponse::err(error)),
    }
}

#[tauri::command]
pub async fn sync_game(
    app_handle: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
) -> Result<ApiResponse<GameEntry>, String> {
    match execute_sync_game(&app_handle, &state, &game_id, false).await {
        Ok(updated_game) => Ok(ApiResponse::ok(updated_game)),
        Err(error) => Ok(ApiResponse::err(error)),
    }
}

#[tauri::command]
pub async fn sync_all_games(
    app_handle: AppHandle,
    state: State<'_, AppState>,
) -> Result<ApiResponse<Vec<GameEntry>>, String> {
    match execute_sync_all_games(&app_handle, &state).await {
        Ok(games) => Ok(ApiResponse::ok(games)),
        Err(error) => Ok(ApiResponse::err(error)),
    }
}

#[tauri::command]
pub async fn restore_game(
    app_handle: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
) -> Result<ApiResponse<GameEntry>, String> {
    match execute_restore_game(&app_handle, &state, &game_id).await {
        Ok(updated_game) => Ok(ApiResponse::ok(updated_game)),
        Err(error) => Ok(ApiResponse::err(error)),
    }
}

#[tauri::command]
pub async fn open_local_folder(
    app_handle: AppHandle,
    path: String,
) -> Result<ApiResponse<bool>, String> {
    let target_path = Path::new(&path);
    if !target_path.exists() || !target_path.is_dir() {
        return Ok(ApiResponse::err(format!(
            "Local directory does not exist: {path}"
        )));
    }

    match app_handle.opener().open_path(&path, None::<&str>) {
        Ok(()) => Ok(ApiResponse::ok(true)),
        Err(error) => Ok(ApiResponse::err(format!(
            "Failed to open local directory: {error}"
        ))),
    }
}

#[tauri::command]
pub async fn scan_ludusavi(
    state: State<'_, AppState>,
) -> Result<ApiResponse<LudusaviScanResult>, String> {
    let config = state.get_config_snapshot().await;
    let scan_result = ludusavi::scan_ludusavi_games(&config.games).await;
    Ok(ApiResponse::ok(scan_result))
}

#[tauri::command]
pub async fn import_ludusavi_games(
    app_handle: AppHandle,
    state: State<'_, AppState>,
    games: Vec<LudusaviDiscoveredGame>,
) -> Result<ApiResponse<Vec<GameEntry>>, String> {
    if games.is_empty() {
        return Ok(ApiResponse::err("No games selected for import"));
    }

    let result = state
        .mutate_config(|config| {
            let existing_names: BTreeSet<String> = config
                .games
                .iter()
                .map(|game| game.name.trim().to_lowercase())
                .collect();

            let mut imported = Vec::new();
            for discovered in games {
                let normalized_name = discovered.name.trim().to_string();
                if normalized_name.is_empty()
                    || existing_names.contains(&normalized_name.to_lowercase())
                {
                    continue;
                }
                let paths = normalize_save_paths(&discovered.save_paths);
                if paths.is_empty() {
                    continue;
                }
                let remote_folder_name =
                    build_unique_remote_folder_name(&normalized_name, &config.games);
                let new_entry = GameEntry {
                    id: uuid::Uuid::new_v4().to_string(),
                    name: normalized_name,
                    remote_folder_name,
                    save_paths: paths,
                    cover_url: None,
                    auto_sync: true,
                    status: SyncStatus::Untracked,
                    last_synced_at: None,
                    last_checked_at: None,
                    last_error: None,
                };
                config.games.push(new_entry.clone());
                imported.push(new_entry);
            }
            Ok(imported)
        })
        .await;

    match result {
        Ok(imported_games) => {
            state.request_watcher_reload();
            emit_state_changed(&app_handle);
            Ok(ApiResponse::ok(imported_games))
        }
        Err(error) => Ok(ApiResponse::err(error)),
    }
}

#[tauri::command]
pub async fn search_steam_cover(
    query: String,
) -> Result<ApiResponse<Vec<SteamCoverMatch>>, String> {
    match steam::search_steam_covers(&query).await {
        Ok(matches) => Ok(ApiResponse::ok(matches)),
        Err(error) => Ok(ApiResponse::err(error)),
    }
}

#[tauri::command]
pub async fn get_operation_logs(
    state: State<'_, AppState>,
) -> Result<ApiResponse<Vec<OperationLogEntry>>, String> {
    let logs = state.get_logs().await;
    Ok(ApiResponse::ok(logs))
}

#[tauri::command]
pub async fn clear_operation_logs(
    state: State<'_, AppState>,
) -> Result<ApiResponse<bool>, String> {
    state.clear_logs().await;
    Ok(ApiResponse::ok(true))
}
