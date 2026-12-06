#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{
    image::Image,
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager,
};
use tauri::State;
use tauri_plugin_updater::{Update, UpdaterExt};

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

#[tauri::command]
fn set_tray(app: AppHandle, title: String, visible: bool) -> Result<(), String> {
    let tray = app.tray_by_id("skycard").ok_or("Tray icon is unavailable")?;
    #[cfg(target_os = "macos")]
    tray.set_title(Some(title.as_str())).map_err(|error| error.to_string())?;
    tray.set_tooltip(Some(title.as_str())).map_err(|error| error.to_string())?;
    tray.set_visible(visible).map_err(|error| error.to_string())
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
        .setup(|app| {
            #[cfg(target_os = "macos")]
            let icon = Image::from_bytes(include_bytes!("../icons/trayTemplate@2x.png"))?;
            #[cfg(not(target_os = "macos"))]
            let icon = Image::from_bytes(include_bytes!("../icons/tray-win-32.png"))?;

            let tray = TrayIconBuilder::with_id("skycard")
                .icon(icon)
                .tooltip("Skycard")
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        if let Some(window) = tray.app_handle().get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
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
