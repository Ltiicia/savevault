use std::collections::{HashSet, VecDeque};
use std::sync::Arc;

use tauri::menu::MenuItem;
use tauri::Wry;
use tokio::sync::{mpsc, Mutex, RwLock};

use crate::domain::models::{AppConfig, OperationLogEntry};
use crate::infrastructure::storage::save_config;

const MAX_LOG_ENTRIES: usize = 200;

struct AppStateInner {
    config: RwLock<AppConfig>,
    logs: RwLock<VecDeque<OperationLogEntry>>,
    in_flight_games: Mutex<HashSet<String>>,
    suppressed_games: Mutex<HashSet<String>>,
    watcher_reload_tx: mpsc::UnboundedSender<()>,
    tray_toggle_item: Mutex<Option<MenuItem<Wry>>>,
}

#[derive(Clone)]
pub struct AppState {
    inner: Arc<AppStateInner>,
}

impl AppState {
    pub fn initialize(
        initial_config: AppConfig,
        watcher_reload_tx: mpsc::UnboundedSender<()>,
    ) -> Self {
        Self {
            inner: Arc::new(AppStateInner {
                config: RwLock::new(initial_config),
                logs: RwLock::new(VecDeque::with_capacity(MAX_LOG_ENTRIES)),
                in_flight_games: Mutex::new(HashSet::new()),
                suppressed_games: Mutex::new(HashSet::new()),
                watcher_reload_tx,
                tray_toggle_item: Mutex::new(None),
            }),
        }
    }

    pub async fn get_config_snapshot(&self) -> AppConfig {
        self.inner.config.read().await.clone()
    }

    pub async fn mutate_config<T, F>(&self, mutator: F) -> Result<T, String>
    where
        F: FnOnce(&mut AppConfig) -> Result<T, String>,
    {
        let mut config_guard = self.inner.config.write().await;
        let previous_snapshot = config_guard.clone();
        let outcome = mutator(&mut config_guard);
        match outcome {
            Ok(result_value) => {
                if let Err(save_error) = save_config(&config_guard) {
                    *config_guard = previous_snapshot;
                    return Err(save_error);
                }
                Ok(result_value)
            }
            Err(mutation_error) => {
                *config_guard = previous_snapshot;
                Err(mutation_error)
            }
        }
    }

    pub async fn append_log(&self, entry: OperationLogEntry) {
        let mut logs_guard = self.inner.logs.write().await;
        if logs_guard.len() >= MAX_LOG_ENTRIES {
            logs_guard.pop_back();
        }
        logs_guard.push_front(entry);
    }

    pub async fn get_logs(&self) -> Vec<OperationLogEntry> {
        let logs_guard = self.inner.logs.read().await;
        logs_guard.iter().cloned().collect()
    }

    pub async fn clear_logs(&self) {
        let mut logs_guard = self.inner.logs.write().await;
        logs_guard.clear();
    }

    pub async fn try_start_game_operation(&self, game_id: &str) -> bool {
        let mut in_flight_guard = self.inner.in_flight_games.lock().await;
        in_flight_guard.insert(game_id.to_string())
    }

    pub async fn finish_game_operation(&self, game_id: &str) {
        let mut in_flight_guard = self.inner.in_flight_games.lock().await;
        in_flight_guard.remove(game_id);
    }

    pub async fn suppress_game(&self, game_id: &str) {
        let mut suppressed_guard = self.inner.suppressed_games.lock().await;
        suppressed_guard.insert(game_id.to_string());
    }

    pub async fn unsuppress_game(&self, game_id: &str) {
        let mut suppressed_guard = self.inner.suppressed_games.lock().await;
        suppressed_guard.remove(game_id);
    }

    pub async fn is_game_suppressed(&self, game_id: &str) -> bool {
        let suppressed_guard = self.inner.suppressed_games.lock().await;
        suppressed_guard.contains(game_id)
    }

    pub fn request_watcher_reload(&self) {
        let _ = self.inner.watcher_reload_tx.send(());
    }

    pub async fn register_tray_toggle_item(&self, item: MenuItem<Wry>) {
        let mut toggle_guard = self.inner.tray_toggle_item.lock().await;
        *toggle_guard = Some(item);
    }

    pub async fn sync_tray_toggle_label(&self, auto_sync_enabled: bool) {
        let toggle_guard = self.inner.tray_toggle_item.lock().await;
        let Some(toggle_item) = toggle_guard.as_ref() else {
            return;
        };
        let label = if auto_sync_enabled {
            "Pausar Sync Automático"
        } else {
            "Retomar Sync Automático"
        };
        let _ = toggle_item.set_text(label);
    }
}
