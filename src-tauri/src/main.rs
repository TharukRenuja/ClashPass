#![windows_subsystem = "windows"]

mod commands;
mod export;
mod models;
mod parser;

use std::sync::Mutex;

fn main() {
    #[cfg(target_os = "linux")]
    {
        // WebKitGTK's DMABUF path can leave the window blank on Wayland/NVIDIA
        // even with compositing disabled. Set these before GTK starts threads,
        // while allowing explicit overrides for other graphics configurations.
        for key in [
            "WEBKIT_DISABLE_COMPOSITING_MODE",
            "WEBKIT_DISABLE_DMABUF_RENDERER",
        ] {
            if std::env::var_os(key).is_none() {
                std::env::set_var(key, "1");
            }
        }
    }

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_shell::init())
        .manage(Mutex::new(commands::AppState::default()))
        .invoke_handler(tauri::generate_handler![
            commands::import_files,
            commands::remove_file,
            commands::get_files,
            commands::get_groups,
            commands::resolve_group,
            commands::clear_resolve,
            commands::edit_field,
            commands::export_csv,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
