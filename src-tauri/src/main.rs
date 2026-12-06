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
        .invoke_handler(tauri::generate_handler![set_tray])
        .run(tauri::generate_context!())
        .expect("Skycard could not start");
}
