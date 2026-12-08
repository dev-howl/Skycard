#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{
    image::Image,
    menu::{MenuBuilder, MenuItemBuilder},
    tray::TrayIconBuilder,
    AppHandle, Emitter, Manager, State, WindowEvent,
};
#[cfg(not(target_os = "macos"))]
use tauri::tray::{MouseButton, MouseButtonState, TrayIconEvent};
use tauri_plugin_updater::{Update, UpdaterExt};
use tauri_plugin_window_state::{AppHandleExt, StateFlags};

#[derive(Default)]
struct PendingUpdate(std::sync::Mutex<Option<(Update, Vec<u8>)>>);

#[tauri::command]
async fn prepare_update(app: AppHandle, pending: State<'_, PendingUpdate>) -> Result<Option<String>, String> {
    #[cfg(target_os = "macos")]
    let updater = app.updater_builder().target("macos-universal").build().map_err(|e| e.to_string())?;
    #[cfg(not(target_os = "macos"))]
    let updater = app.updater().map_err(|e| e.to_string())?;

    let Some(update) = updater.check().await.map_err(|e| e.to_string())? else {
        return Ok(None);
    };
    let version = update.version.clone();
    let bytes = update.download(|_, _| {}, || {}).await.map_err(|e| e.to_string())?;
    update.verify(&bytes).map_err(|e| e.to_string())?;
    *pending.0.lock().map_err(|e| e.to_string())? = Some((update, bytes));
    Ok(Some(version))
}

#[tauri::command]
fn install_prepared_update(app: AppHandle, pending: State<'_, PendingUpdate>) -> Result<(), String> {
    let Some((update, bytes)) = pending.0.lock().map_err(|e| e.to_string())?.take() else {
        return Err("No verified update is ready to install".into());
    };
    update.restart_after_install(true).install(&bytes).map_err(|e| e.to_string())?;
    #[cfg(target_os = "macos")]
    app.restart();
    #[cfg(not(target_os = "macos"))]
    let _ = app;
    Ok(())
}

fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        #[cfg(target_os = "macos")]
        let _ = app.set_activation_policy(tauri::ActivationPolicy::Regular);
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
        #[cfg(target_os = "windows")]
        let _ = window.emit("skycard-restore", ());
    }
}

/// `title` is the compact text next to the macOS menu bar icon; `tooltip` is the hover text on every platform.
#[tauri::command]
fn set_tray(app: AppHandle, title: String, tooltip: String, rgba: Vec<u8>) -> Result<(), String> {
    let tray = app.tray_by_id("skycard").ok_or("Tray icon is unavailable")?;
    const SIDE: u32 = 32;
    if rgba.len() != (SIDE * SIDE * 4) as usize {
        return Err("Invalid weather icon dimensions".into());
    }
    #[cfg(target_os = "windows")]
    if let Some(window) = app.get_webview_window("main") {
        window.set_icon(Image::new_owned(rgba.clone(), SIDE, SIDE))
            .map_err(|error| error.to_string())?;
    }
    tray.set_icon_templated(Some(Image::new_owned(rgba, SIDE, SIDE)))
        .map_err(|error| error.to_string())?;
    #[cfg(target_os = "macos")]
    tray.set_title(Some(title.as_str())).map_err(|error| error.to_string())?;
    #[cfg(not(target_os = "macos"))]
    let _ = title;
    tray.set_tooltip(Some(tooltip.as_str())).map_err(|error| error.to_string())
}

#[tauri::command]
fn set_widget_city(payload: String) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        if payload.len() > 160_000 {
            return Err("Widget city exceeds the size limit".into());
        }
        let home = std::env::var_os("HOME").ok_or("Home directory is unavailable")?;
        let folder = std::path::PathBuf::from(home)
            .join("Library/Containers/dev.howl.skycard.widget/Data/Documents");
        if !folder.parent().is_some_and(std::path::Path::is_dir) {
            return Err("Widget container is not available yet".into());
        }
        std::fs::create_dir_all(&folder).map_err(|error| error.to_string())?;
        let temporary = folder.join(format!("city-{}.tmp", std::process::id()));
        std::fs::write(&temporary, payload).map_err(|error| error.to_string())?;
        std::fs::rename(temporary, folder.join("city.json")).map_err(|error| error.to_string())
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = payload;
        Ok(())
    }
}

fn main() {
    tauri::Builder::default()
        .manage(PendingUpdate::default())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_autostart::Builder::new().build())
        // Remember only where the window was closed; its size always follows the card.
        .plugin(
            tauri_plugin_window_state::Builder::default()
                .with_state_flags(StateFlags::POSITION)
                .build(),
        )
        // Closing the window keeps Skycard running in the tray; "Quit Skycard" in the tray menu exits.
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.app_handle().save_window_state(StateFlags::POSITION);
                #[cfg(target_os = "windows")]
                let _ = window.emit("skycard-close-to-widget", ());
                #[cfg(not(target_os = "windows"))]
                let _ = window.hide();
                #[cfg(target_os = "macos")]
                if window.label() == "main" {
                    let _ = window.app_handle().set_activation_policy(tauri::ActivationPolicy::Accessory);
                }
            }
        })
        .setup(|app| {
            let show = MenuItemBuilder::with_id("show", "Show Skycard").build(app)?;
            let refresh = MenuItemBuilder::with_id("refresh", "Refresh weather").build(app)?;
            let quit = MenuItemBuilder::with_id("quit", "Quit Skycard").build(app)?;
            let menu = MenuBuilder::new(app)
                .item(&show)
                .item(&refresh)
                .separator()
                .item(&quit)
                .build()?;

            #[cfg(target_os = "macos")]
            let icon = Image::from_bytes(include_bytes!("../icons/trayTemplate@2x.png"))?;
            #[cfg(not(target_os = "macos"))]
            let icon = Image::from_bytes(include_bytes!("../icons/tray-win-32.png"))?;

            let tray = TrayIconBuilder::with_id("skycard")
                .icon(icon)
                .tooltip("Skycard")
                .menu(&menu)
                .show_menu_on_left_click(cfg!(target_os = "macos"))
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => show_main(app),
                    "refresh" => {
                        let _ = app.emit("skycard-refresh", ());
                    }
                    "quit" => {
                        let _ = app.save_window_state(StateFlags::POSITION);
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    #[cfg(not(target_os = "macos"))]
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        show_main(tray.app_handle());
                    }
                    #[cfg(target_os = "macos")]
                    let _ = (tray, event);
                });

            #[cfg(target_os = "macos")]
            let tray = tray.icon_as_template(true);

            tray.build(app)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![set_tray, set_widget_city, prepare_update, install_prepared_update])
        .run(tauri::generate_context!())
        .expect("Skycard could not start");
}
