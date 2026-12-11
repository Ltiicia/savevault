pub mod application;
pub mod domain;
pub mod infrastructure;

use tauri::WindowEvent;
use tokio::sync::mpsc;

use crate::application::commands::{
    add_game, check_all_games, check_game_status, check_rclone_status, clear_operation_logs,
    get_app_config, get_operation_logs, import_ludusavi_games, open_local_folder, remove_game,
    restore_game, scan_ludusavi, search_steam_cover, set_global_auto_sync, set_remote_base_path,
    sync_all_games, sync_game, toggle_game_auto_sync, update_game,
};
use crate::application::state::AppState;
use crate::application::tray::setup_system_tray;
use crate::infrastructure::storage::load_config;
use crate::infrastructure::watcher::spawn_watcher_coordinator;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let initial_config = load_config().unwrap_or_default();
    let (watcher_reload_tx, watcher_reload_rx) = mpsc::unbounded_channel();
    let app_state = AppState::initialize(initial_config, watcher_reload_tx);

    let state_for_setup = app_state.clone();

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .manage(app_state)
        .setup(move |app| {
            let app_handle = app.handle().clone();
            setup_system_tray(&app_handle, state_for_setup.clone())?;
            spawn_watcher_coordinator(app_handle, state_for_setup, watcher_reload_rx);
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_app_config,
            check_rclone_status,
            set_remote_base_path,
            set_global_auto_sync,
            add_game,
            update_game,
            remove_game,
            toggle_game_auto_sync,
            check_game_status,
            check_all_games,
            sync_game,
            sync_all_games,
            restore_game,
            open_local_folder,
            scan_ludusavi,
            import_ludusavi_games,
            search_steam_cover,
            get_operation_logs,
            clear_operation_logs
        ])
        .run(tauri::generate_context!())
        .expect("error while running SaveVault application");
}
