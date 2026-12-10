// No console window in release builds on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![forbid(unsafe_code)]

mod commands;
mod state;

use std::path::PathBuf;
use std::time::Instant;

use folderhue_platform::windows::WindowsAdapter;
use tauri::Manager;

/// Overrides where FolderHue keeps its undo journal (development and tests).
const DATA_DIR_ENV: &str = "FOLDERHUE_DATA_DIR";
/// Data folder name of versions released under the former name FoldRune.
const LEGACY_DATA_FOLDER: &str = "org.foldrune.app";

fn main() {
    let startup_clock = commands::StartupClock::new(Instant::now());

    let result = tauri::Builder::default()
        .manage(startup_clock)
        .setup(|app| {
            let overridden = std::env::var_os(DATA_DIR_ENV).map(PathBuf::from);
            let data_directory = match &overridden {
                Some(directory) => directory.clone(),
                None => app.path().app_local_data_dir()?,
            };
            let mut adapter = WindowsAdapter::new(data_directory.join("journal"));
            // Undo records written before the rename live next to the new data
            // folder; take them over so those folders can still be restored.
            if overridden.is_none() {
                if let Some(parent) = data_directory.parent() {
                    adapter = adapter
                        .with_legacy_journal(parent.join(LEGACY_DATA_FOLDER).join("journal"));
                }
            }
            let state = state::AppState::new(adapter);

            // "Customize with FolderHue" in the folder context menu starts the
            // app with the folder as its only argument. Anything that is not
            // an acceptable folder is ignored.
            if let Some(argument) = std::env::args_os().nth(1) {
                let _ = state.add_folder(&PathBuf::from(argument));
            }
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app_info,
            commands::ui_ready,
            commands::render_preview,
            commands::search_icons,
            commands::icon_sheet,
            commands::import_emblem,
            commands::pick_folders,
            commands::list_folders,
            commands::remove_folder,
            commands::apply_recipe,
            commands::undo_folders
        ])
        .run(tauri::generate_context!());

    if let Err(error) = result {
        eprintln!("FolderHue failed to start: {error}");
        std::process::exit(1);
    }
}
