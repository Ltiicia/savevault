use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};

use crate::application::service::{execute_set_global_auto_sync, execute_sync_all_games};
use crate::application::state::AppState;

const TRAY_MENU_OPEN_ID: &str = "tray_open_dashboard";
const TRAY_MENU_SYNC_ALL_ID: &str = "tray_sync_all";
const TRAY_MENU_TOGGLE_AUTO_ID: &str = "tray_toggle_auto_sync";
const TRAY_MENU_QUIT_ID: &str = "tray_quit";

pub fn show_main_window(app_handle: &AppHandle<Wry>) {
    let Some(main_window) = app_handle.get_webview_window("main") else {
        return;
    };
    let _ = main_window.show();
    let _ = main_window.unminimize();
    let _ = main_window.set_focus();
}

pub fn setup_system_tray(app_handle: &AppHandle<Wry>, state: AppState) -> tauri::Result<()> {
    let initial_config = tauri::async_runtime::block_on(state.get_config_snapshot());
    let toggle_label = if initial_config.auto_sync_enabled {
        "Pausar Sync Automático"
    } else {
        "Retomar Sync Automático"
    };

    let open_item = MenuItem::with_id(app_handle, TRAY_MENU_OPEN_ID, "Abrir Painel", true, None::<&str>)?;
    let sync_all_item = MenuItem::with_id(
        app_handle,
        TRAY_MENU_SYNC_ALL_ID,
        "Sincronizar Tudo Agora",
        true,
        None::<&str>,
    )?;
    let toggle_auto_item = MenuItem::with_id(
        app_handle,
        TRAY_MENU_TOGGLE_AUTO_ID,
        toggle_label,
        true,
        None::<&str>,
    )?;
    let separator = PredefinedMenuItem::separator(app_handle)?;
    let quit_item = MenuItem::with_id(app_handle, TRAY_MENU_QUIT_ID, "Sair", true, None::<&str>)?;

    tauri::async_runtime::block_on(state.register_tray_toggle_item(toggle_auto_item.clone()));

    let tray_menu = Menu::with_items(
        app_handle,
        &[&open_item, &sync_all_item, &toggle_auto_item, &separator, &quit_item],
    )?;

    let tray_icon = Image::from_bytes(include_bytes!("../../icons/icon.png"))?;

    TrayIconBuilder::with_id("savevault-tray")
        .icon(tray_icon)
        .tooltip("SaveVault")
        .menu(&tray_menu)
        .show_menu_on_left_click(false)
        .on_menu_event(move |app, event| {
            let menu_id = event.id().as_ref();
            match menu_id {
                TRAY_MENU_OPEN_ID => {
                    show_main_window(app);
                }
                TRAY_MENU_SYNC_ALL_ID => {
                    let app_clone = app.clone();
                    let state_clone = state.clone();
                    tauri::async_runtime::spawn(async move {
                        let _ = execute_sync_all_games(&app_clone, &state_clone).await;
                    });
                }
                TRAY_MENU_TOGGLE_AUTO_ID => {
                    let app_clone = app.clone();
                    let state_clone = state.clone();
                    tauri::async_runtime::spawn(async move {
                        let current_config = state_clone.get_config_snapshot().await;
                        let next_enabled = !current_config.auto_sync_enabled;
                        let _ =
                            execute_set_global_auto_sync(&app_clone, &state_clone, next_enabled)
                                .await;
                    });
                }
                TRAY_MENU_QUIT_ID => {
                    app.exit(0);
                }
                _ => {}
            }
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window(tray.app_handle());
            }
        })
        .build(app_handle)?;

    Ok(())
}
