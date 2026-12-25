mod audio;
mod click_through;
mod media;
mod state;

use state::{AppState, LumenSettings};
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Emitter, Manager, WindowEvent,
};

#[tauri::command]
fn get_settings(state: tauri::State<AppState>) -> LumenSettings {
    state.settings()
}

#[tauri::command]
fn update_settings(app: tauri::AppHandle, state: tauri::State<AppState>, settings: LumenSettings) {
    state.set_settings(settings.clone());
    apply_overlay_state(&app, &settings);
    let _ = app.emit("settings-updated", settings);
}

#[tauri::command]
fn pause_30_minutes(app: tauri::AppHandle, state: tauri::State<AppState>) {
    let mut settings = state.settings();
    settings.paused_until = Some(now_millis() + 30 * 60 * 1000);
    state.set_settings(settings.clone());
    apply_overlay_state(&app, &settings);
    let _ = app.emit("settings-updated", settings);
}

#[tauri::command]
fn show_overlay(app: tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("overlay") {
        let _ = window.show();
        click_through::make_click_through(&window);
    }
}

fn now_millis() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or_default()
}

fn apply_overlay_state(app: &tauri::AppHandle, settings: &LumenSettings) {
    if let Some(window) = app.get_webview_window("overlay") {
        let paused = settings.paused_until.map(|until| until > now_millis()).unwrap_or(false);
        if settings.enabled && !paused {
            let _ = window.show();
            click_through::make_click_through(&window);
        } else {
            let _ = window.hide();
        }
    }
}

pub fn run() {
    tauri::Builder::default()
        .manage(AppState::default())
        .setup(|app| {
            let handle = app.handle().clone();
            let state = app.state::<AppState>();
            let settings = state.settings();

            if let Some(window) = app.get_webview_window("overlay") {
                click_through::make_click_through(&window);
            }
            apply_overlay_state(&handle, &settings);
            build_tray(app)?;
            audio::spawn_audio_worker(handle);
            media::spawn_media_worker(app.handle().clone());
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() == "main" {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_settings,
            update_settings,
            pause_30_minutes,
            show_overlay
        ])
        .run(tauri::generate_context!())
        .expect("failed to run LUMEN");
}

fn build_tray(app: &mut tauri::App) -> tauri::Result<()> {
    let on_off = MenuItem::with_id(app, "toggle", "ON/OFF", true, None::<&str>)?;
    let pause = MenuItem::with_id(app, "pause", "Pause 30 min", true, None::<&str>)?;
    let settings = MenuItem::with_id(app, "settings", "Settings", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit LUMEN", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&on_off, &pause, &settings, &quit])?;
    let handle = app.handle().clone();

    TrayIconBuilder::new()
        .tooltip("LUMEN")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(move |tray, event| {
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
        })
        .on_menu_event(move |app, event| match event.id().as_ref() {
            "toggle" => {
                let state = app.state::<AppState>();
                let mut settings = state.settings();
                settings.enabled = !settings.enabled;
                settings.paused_until = None;
                state.set_settings(settings.clone());
                apply_overlay_state(app, &settings);
                let _ = app.emit("settings-updated", settings);
            }
            "pause" => {
                let state = app.state::<AppState>();
                let mut settings = state.settings();
                settings.paused_until = Some(now_millis() + 30 * 60 * 1000);
                state.set_settings(settings.clone());
                apply_overlay_state(app, &settings);
                let _ = app.emit("settings-updated", settings);
            }
            "settings" => {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .build(app)?;

    let _ = handle.emit("settings-updated", AppState::default().settings());
    Ok(())
}
