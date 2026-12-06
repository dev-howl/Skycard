#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{
    image::Image,
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager,
};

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
        .invoke_handler(tauri::generate_handler![set_tray, set_widget_city])
        .run(tauri::generate_context!())
        .expect("Skycard could not start");
}
