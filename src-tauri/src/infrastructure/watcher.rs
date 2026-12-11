use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use notify::{Config, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use tauri::async_runtime::JoinHandle;
use tauri::AppHandle;
use tokio::sync::mpsc;

use crate::application::service::execute_sync_game;
use crate::application::state::AppState;

struct WatchedPathTarget {
    game_id: String,
    root_path: PathBuf,
}

fn is_relevant_event_kind(kind: &EventKind) -> bool {
    matches!(
        kind,
        EventKind::Create(_) | EventKind::Modify(_) | EventKind::Remove(_)
    )
}

fn resolve_game_id_for_event(
    event: &Event,
    targets: &[WatchedPathTarget],
) -> Option<String> {
    if !is_relevant_event_kind(&event.kind) {
        return None;
    }

    for event_path in &event.paths {
        for target in targets {
            if event_path.starts_with(&target.root_path) {
                return Some(target.game_id.clone());
            }
        }
    }
    None
}

async fn rebuild_watcher(
    state: &AppState,
    event_sender: mpsc::UnboundedSender<String>,
) -> Option<RecommendedWatcher> {
    let config = state.get_config_snapshot().await;
    let mut targets = Vec::new();

    for game in config.games {
        for save_path in game.save_paths {
            let path_buf = PathBuf::from(&save_path);
            if path_buf.exists() && path_buf.is_dir() {
                targets.push(WatchedPathTarget {
                    game_id: game.id.clone(),
                    root_path: path_buf,
                });
            }
        }
    }

    let targets_for_callback = targets
        .iter()
        .map(|target| WatchedPathTarget {
            game_id: target.game_id.clone(),
            root_path: target.root_path.clone(),
        })
        .collect::<Vec<_>>();

    let mut watcher = RecommendedWatcher::new(
        move |notify_result: Result<Event, notify::Error>| {
            let Ok(event) = notify_result else {
                return;
            };
            if let Some(matched_game_id) =
                resolve_game_id_for_event(&event, &targets_for_callback)
            {
                let _ = event_sender.send(matched_game_id);
            }
        },
        Config::default(),
    )
    .ok()?;

    for target in &targets {
        let _ = watcher.watch(Path::new(&target.root_path), RecursiveMode::Recursive);
    }

    Some(watcher)
}

pub fn spawn_watcher_coordinator(
    app_handle: AppHandle,
    state: AppState,
    mut reload_receiver: mpsc::UnboundedReceiver<()>,
) {
    tauri::async_runtime::spawn(async move {
        let (event_sender, mut event_receiver) = mpsc::unbounded_channel::<String>();
        let mut active_watcher = rebuild_watcher(&state, event_sender.clone()).await;
        let mut pending_timers: HashMap<String, JoinHandle<()>> = HashMap::new();

        loop {
            tokio::select! {
                Some(()) = reload_receiver.recv() => {
                    drop(active_watcher.take());
                    active_watcher = rebuild_watcher(&state, event_sender.clone()).await;
                }
                Some(game_id) = event_receiver.recv() => {
                    if state.is_game_suppressed(&game_id).await {
                        continue;
                    }

                    let config = state.get_config_snapshot().await;
                    if !config.auto_sync_enabled {
                        continue;
                    }

                    let game_auto_sync = config
                        .games
                        .iter()
                        .find(|game| game.id == game_id)
                        .map(|game| game.auto_sync)
                        .unwrap_or(false);

                    if !game_auto_sync {
                        continue;
                    }

                    if let Some(existing_handle) = pending_timers.remove(&game_id) {
                        existing_handle.abort();
                    }

                    let app_clone = app_handle.clone();
                    let state_clone = state.clone();
                    let game_id_clone = game_id.clone();

                    let timer_handle = tauri::async_runtime::spawn(async move {
                        tokio::time::sleep(Duration::from_secs(5)).await;

                        if state_clone.is_game_suppressed(&game_id_clone).await {
                            return;
                        }

                        let latest_config = state_clone.get_config_snapshot().await;
                        if !latest_config.auto_sync_enabled {
                            return;
                        }

                        let still_enabled = latest_config
                            .games
                            .iter()
                            .find(|game| game.id == game_id_clone)
                            .map(|game| game.auto_sync)
                            .unwrap_or(false);

                        if !still_enabled {
                            return;
                        }

                        let _ = execute_sync_game(&app_clone, &state_clone, &game_id_clone, true).await;
                    });

                    pending_timers.insert(game_id, timer_handle);
                }
                else => {
                    break;
                }
            }
        }
    });
}
