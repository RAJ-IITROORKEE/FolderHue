//! Typed IPC commands. Every command validates its input in Rust; the
//! frontend is never trusted. No command accepts a path, URL or shell text.

use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use foldrune_core::{RecipeError, RecipeInput, StyleRecipe};
use serde::Serialize;

/// Name of the environment variable that enables the startup measurement line.
const BENCH_ENV: &str = "FOLDRUNE_BENCH";

/// Time base for the startup measurement, taken at the top of `main`.
pub struct StartupClock {
    started: Instant,
    reported: AtomicBool,
}

impl StartupClock {
    pub fn new(started: Instant) -> Self {
        Self {
            started,
            reported: AtomicBool::new(false),
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    name: &'static str,
    version: &'static str,
}

/// Error shape shared by all commands: a stable code plus a display message
/// that never contains the rejected input.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IpcError {
    code: &'static str,
    message: String,
}

impl From<RecipeError> for IpcError {
    fn from(error: RecipeError) -> Self {
        Self {
            code: error.code(),
            message: error.to_string(),
        }
    }
}

#[tauri::command]
pub fn app_info() -> AppInfo {
    AppInfo {
        name: "FoldRune",
        version: env!("CARGO_PKG_VERSION"),
    }
}

/// Validates an untrusted recipe and returns its normalized form, which the
/// Phase 1 placeholder preview uses for its colors.
#[tauri::command]
pub fn normalize_recipe(recipe: RecipeInput) -> Result<StyleRecipe, IpcError> {
    StyleRecipe::try_from(recipe).map_err(IpcError::from)
}

/// Called once by the UI after its first rendered frame. When `FOLDRUNE_BENCH`
/// is set, writes `ui_ready_ms=<n>` (time since `main` started) to stdout for
/// `scripts/measure-baseline.ps1`. Otherwise it does nothing.
#[tauri::command]
pub fn ui_ready(clock: tauri::State<'_, StartupClock>) {
    if clock.reported.swap(true, Ordering::Relaxed) || std::env::var_os(BENCH_ENV).is_none() {
        return;
    }
    let elapsed_ms = clock.started.elapsed().as_millis();
    let mut stdout = std::io::stdout();
    // Measurement output only; a closed stdout must never affect the app.
    let _ = writeln!(stdout, "ui_ready_ms={elapsed_ms}");
    let _ = stdout.flush();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(primary_color: &str) -> RecipeInput {
        RecipeInput {
            schema_version: foldrune_core::SCHEMA_VERSION,
            template_id: "classic".to_owned(),
            primary_color: primary_color.to_owned(),
            accent_color: "#047857".to_owned(),
        }
    }

    #[test]
    fn normalize_recipe_returns_normalized_colors() {
        let primary =
            normalize_recipe(input("#ABC")).map(|recipe| recipe.primary_color().to_string());
        assert_eq!(primary.ok().as_deref(), Some("#aabbcc"));
    }

    #[test]
    fn normalize_recipe_maps_errors_to_stable_codes() {
        let error = normalize_recipe(input("not-a-color")).err();
        let json = error.and_then(|error| serde_json::to_string(&error).ok());
        assert_eq!(
            json.as_deref(),
            Some(r#"{"code":"invalid_color","message":"invalid color; expected #RGB or #RRGGBB"}"#)
        );
    }

    #[test]
    fn app_info_reports_package_version() {
        let info = app_info();
        assert_eq!(info.name, "FoldRune");
        assert_eq!(info.version, env!("CARGO_PKG_VERSION"));
    }
}
