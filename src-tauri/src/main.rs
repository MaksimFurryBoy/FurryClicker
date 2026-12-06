// FurryAutoClicker — открытый автокликер для Windows.
// Стек: Tauri 2 (Rust) + системный WebView2, интерфейс на HTML/CSS/JS.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod config;
mod engine;
mod state;
mod win32;

use tauri::Manager;

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let dir = app
                .path()
                .app_config_dir()
                .unwrap_or_else(|_| std::path::PathBuf::from("."));
            let st = state::AppState::new(dir.clone());
            let _ = std::fs::create_dir_all(&dir);

            app.manage(st.clone());

            if std::env::var("FURRYAUTOCLICKER_OVERLAY_TEST").is_ok() {
                let h = app.handle().clone();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_millis(2000));
                    let st = h.state::<state::AppState>();
                    let _ = commands::open_overlay(h.clone(), st, "zone".to_string());
                });
            }            engine::spawn(app.handle().clone(), st);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_config,
            commands::set_config,
            commands::get_state,
            commands::start,
            commands::pause,
            commands::resume,
            commands::stop,
            commands::toggle,
            commands::reset_counter,
            commands::list_profiles,
            commands::save_profile,
            commands::load_profile,
            commands::delete_profile,
            commands::rename_profile,
            commands::import_settings,
            commands::export_settings,
            commands::key_label,
            commands::vk_from_code,
            commands::cursor_position,
            commands::screen_size,
            commands::set_always_on_top,
            commands::open_overlay,
            commands::overlay_commit,
            commands::overlay_cancel,
            commands::test_click,
        ])
        .run(tauri::generate_context!())
        .expect("не удалось запустить FurryAutoClicker");
}
