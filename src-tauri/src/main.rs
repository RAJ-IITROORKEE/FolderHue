// No console window in release builds on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![forbid(unsafe_code)]

mod commands;

use std::time::Instant;

fn main() {
    let startup_clock = commands::StartupClock::new(Instant::now());

    let result = tauri::Builder::default()
        .manage(startup_clock)
        .invoke_handler(tauri::generate_handler![
            commands::app_info,
            commands::normalize_recipe,
            commands::ui_ready
        ])
        .run(tauri::generate_context!());

    if let Err(error) = result {
        eprintln!("FoldRune failed to start: {error}");
        std::process::exit(1);
    }
}
