//! Declares the application's own IPC commands in the Tauri ACL so they are
//! denied by default and only callable from windows whose capability grants
//! the matching `allow-<command>` permission (see `capabilities/main.json`).

const APP_COMMANDS: &[&str] = &["app_info", "normalize_recipe", "ui_ready"];

fn main() {
    let app_manifest = tauri_build::AppManifest::new().commands(APP_COMMANDS);
    let attributes = tauri_build::Attributes::new().app_manifest(app_manifest);
    if let Err(error) = tauri_build::try_build(attributes) {
        eprintln!("tauri-build failed: {error:#}");
        std::process::exit(1);
    }
}
