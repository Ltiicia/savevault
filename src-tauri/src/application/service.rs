use std::time::Duration;

use chrono::Utc;
use tauri::{AppHandle, Emitter};
use tauri_plugin_notification::NotificationExt;

use crate::application::state::AppState;
use crate::domain::models::{
    GameEntry, OperationLogEntry, SyncProgressPayload, SyncStatus,
};
use crate::infrastructure::rclone::{self, BatchProgressContext};

const EVENT_STATE_CHANGED: &str = "savevault://state-changed";
const EVENT_SYNC_PROGRESS: &str = "savevault://sync-progress";
const EVENT_SYNC_PROGRESS_END: &str = "savevault://sync-progress-end";

pub fn emit_state_changed(app_handle: &AppHandle) {
    let _ = app_handle.emit(EVENT_STATE_CHANGED, ());
}

pub fn emit_sync_progress(app_handle: &AppHandle, payload: &SyncProgressPayload) {
    let _ = app_handle.emit(EVENT_SYNC_PROGRESS, payload);
}

pub fn emit_sync_progress_end(app_handle: &AppHandle) {
    let _ = app_handle.emit(EVENT_SYNC_PROGRESS_END, ());
}

fn send_desktop_notification(app_handle: &AppHandle, title: &str, body: &str) {
    let _ = app_handle
        .notification()
        .builder()
        .title(title)
        .body(body)
        .show();
}

pub async fn execute_set_global_auto_sync(
    app_handle: &AppHandle,
    state: &AppState,
    enabled: bool,
) -> Result<bool, String> {
    state
        .mutate_config(|config| {
            config.auto_sync_enabled = enabled;
            Ok(())
        })
        .await?;

    state.sync_tray_toggle_label(enabled).await;
    emit_state_changed(app_handle);
    Ok(enabled)
}

pub async fn execute_check_game(
    app_handle: &AppHandle,
    state: &AppState,
    game_id: &str,
) -> Result<GameEntry, String> {
    if !state.try_start_game_operation(game_id).await {
        return Err("An operation is already running for this game".to_string());
    }

    let outcome = run_check_game_inner(app_handle, state, game_id).await;
    state.finish_game_operation(game_id).await;
    outcome
}

async fn run_check_game_inner(
    app_handle: &AppHandle,
    state: &AppState,
    game_id: &str,
) -> Result<GameEntry, String> {
    let config = state.get_config_snapshot().await;
    let target_game = config
        .games
        .iter()
        .find(|game| game.id == game_id)
        .cloned()
        .ok_or_else(|| "Game not found".to_string())?;

    let report = rclone::check_game_status(&target_game, &config.remote_base_path).await;
    let checked_at = Utc::now().to_rfc3339();
    let is_ok = report.status != SyncStatus::Error;

    state
        .append_log(OperationLogEntry::create(
            Some(target_game.id.clone()),
            Some(target_game.name.clone()),
            "CHECK",
            &report.command_summary,
            is_ok,
            report.output,
        ))
        .await;

    let updated_game = state
        .mutate_config(|mutable_config| {
            let game_ref = mutable_config
                .games
                .iter_mut()
                .find(|game| game.id == game_id)
                .ok_or_else(|| "Game not found".to_string())?;
            game_ref.status = report.status.clone();
            game_ref.last_checked_at = Some(checked_at);
            game_ref.last_error = report.error_message.clone();
            Ok(game_ref.clone())
        })
        .await?;

    emit_state_changed(app_handle);
    Ok(updated_game)
}

pub async fn execute_check_all_games(
    app_handle: &AppHandle,
    state: &AppState,
) -> Result<Vec<GameEntry>, String> {
    let config = state.get_config_snapshot().await;
    for game in &config.games {
        let _ = execute_check_game(app_handle, state, &game.id).await;
    }
    let updated_config = state.get_config_snapshot().await;
    Ok(updated_config.games)
}

pub async fn execute_sync_game(
    app_handle: &AppHandle,
    state: &AppState,
    game_id: &str,
    from_watcher: bool,
) -> Result<GameEntry, String> {
    execute_sync_game_with_batch(app_handle, state, game_id, from_watcher, None, true).await
}

async fn execute_sync_game_with_batch(
    app_handle: &AppHandle,
    state: &AppState,
    game_id: &str,
    from_watcher: bool,
    batch: Option<BatchProgressContext>,
    emit_end_event: bool,
) -> Result<GameEntry, String> {
    if !state.try_start_game_operation(game_id).await {
        return Err("An operation is already running for this game".to_string());
    }

    let outcome = run_sync_game_inner(app_handle, state, game_id, from_watcher, batch).await;
    state.finish_game_operation(game_id).await;
    if emit_end_event {
        emit_sync_progress_end(app_handle);
    }
    outcome
}

async fn run_sync_game_inner(
    app_handle: &AppHandle,
    state: &AppState,
    game_id: &str,
    from_watcher: bool,
    batch: Option<BatchProgressContext>,
) -> Result<GameEntry, String> {
    let config = state.get_config_snapshot().await;
    let target_game = config
        .games
        .iter()
        .find(|game| game.id == game_id)
        .cloned()
        .ok_or_else(|| "Game not found".to_string())?;

    let report = rclone::sync_game_to_cloud(
        &target_game,
        &config.remote_base_path,
        batch,
        |progress| {
            emit_sync_progress(app_handle, &progress);
        },
    )
    .await;
    let now_timestamp = Utc::now().to_rfc3339();
    let succeeded = report.status == SyncStatus::Synced;
    let action_label = if from_watcher { "AUTO_SYNC" } else { "SYNC" };

    state
        .append_log(OperationLogEntry::create(
            Some(target_game.id.clone()),
            Some(target_game.name.clone()),
            action_label,
            &report.command_summary,
            succeeded,
            report.output,
        ))
        .await;

    let updated_game = state
        .mutate_config(|mutable_config| {
            let game_ref = mutable_config
                .games
                .iter_mut()
                .find(|game| game.id == game_id)
                .ok_or_else(|| "Game not found".to_string())?;
            game_ref.status = report.status.clone();
            game_ref.last_checked_at = Some(now_timestamp.clone());
            if succeeded {
                game_ref.last_synced_at = Some(now_timestamp);
                game_ref.last_error = None;
            } else {
                game_ref.last_error = report.error_message.clone();
            }
            Ok(game_ref.clone())
        })
        .await?;

    emit_state_changed(app_handle);

    if from_watcher {
        if succeeded {
            send_desktop_notification(
                app_handle,
                "SaveVault — Sync concluído",
                &format!("Saves de {} enviados para o Google Drive.", target_game.name),
            );
        } else {
            let reason = report
                .error_message
                .unwrap_or_else(|| "Falha ao sincronizar com o Google Drive.".to_string());
            send_desktop_notification(
                app_handle,
                "SaveVault — Falha no sync automático",
                &format!("{}: {reason}", target_game.name),
            );
        }
    }

    if !succeeded {
        return Err(updated_game
            .last_error
            .clone()
            .unwrap_or_else(|| "Sync failed".to_string()));
    }

    Ok(updated_game)
}

pub async fn execute_sync_all_games(
    app_handle: &AppHandle,
    state: &AppState,
) -> Result<Vec<GameEntry>, String> {
    let config = state.get_config_snapshot().await;
    let total_games = config.games.len();
    for (game_index, game) in config.games.iter().enumerate() {
        let batch = Some(BatchProgressContext {
            current: game_index + 1,
            total: total_games,
        });
        let _ = execute_sync_game_with_batch(app_handle, state, &game.id, false, batch, false).await;
    }
    if total_games > 0 {
        emit_sync_progress_end(app_handle);
    }
    let updated_config = state.get_config_snapshot().await;
    Ok(updated_config.games)
}

pub async fn execute_restore_game(
    app_handle: &AppHandle,
    state: &AppState,
    game_id: &str,
) -> Result<GameEntry, String> {
    if !state.try_start_game_operation(game_id).await {
        return Err("An operation is already running for this game".to_string());
    }

    state.suppress_game(game_id).await;
    let outcome = run_restore_game_inner(app_handle, state, game_id).await;

    let state_for_cooldown = state.clone();
    let game_id_for_cooldown = game_id.to_string();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_secs(2)).await;
        state_for_cooldown.unsuppress_game(&game_id_for_cooldown).await;
    });

    state.finish_game_operation(game_id).await;
    emit_sync_progress_end(app_handle);
    outcome
}

async fn run_restore_game_inner(
    app_handle: &AppHandle,
    state: &AppState,
    game_id: &str,
) -> Result<GameEntry, String> {
    let config = state.get_config_snapshot().await;
    let target_game = config
        .games
        .iter()
        .find(|game| game.id == game_id)
        .cloned()
        .ok_or_else(|| "Game not found".to_string())?;

    let report = rclone::restore_game_from_cloud(
        &target_game,
        &config.remote_base_path,
        |progress| {
            emit_sync_progress(app_handle, &progress);
        },
    )
    .await;
    let now_timestamp = Utc::now().to_rfc3339();
    let succeeded = report.status == SyncStatus::Synced;

    state
        .append_log(OperationLogEntry::create(
            Some(target_game.id.clone()),
            Some(target_game.name.clone()),
            "RESTORE",
            &report.command_summary,
            succeeded,
            report.output,
        ))
        .await;

    let updated_game = state
        .mutate_config(|mutable_config| {
            let game_ref = mutable_config
                .games
                .iter_mut()
                .find(|game| game.id == game_id)
                .ok_or_else(|| "Game not found".to_string())?;
            game_ref.status = report.status.clone();
            game_ref.last_checked_at = Some(now_timestamp.clone());
            if succeeded {
                game_ref.last_synced_at = Some(now_timestamp);
                game_ref.last_error = None;
            } else {
                game_ref.last_error = report.error_message.clone();
            }
            Ok(game_ref.clone())
        })
        .await?;

    emit_state_changed(app_handle);

    if !succeeded {
        return Err(updated_game
            .last_error
            .clone()
            .unwrap_or_else(|| "Restore failed".to_string()));
    }

    Ok(updated_game)
}
