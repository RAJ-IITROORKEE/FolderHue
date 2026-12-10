//! Typed IPC commands. Every command validates its input in Rust; the
//! frontend is never trusted. No command accepts a path, URL or shell text:
//! folders and files are chosen in native dialogs opened from here, and the
//! frontend only ever sees opaque ids and display labels.

use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use foldrune_core::{EmblemSource, RecipeError, RecipeInput, Rgb, StyleRecipe};
use foldrune_library as library;
use foldrune_platform::windows::UndoOutcome;
use foldrune_platform::PlatformError;
use foldrune_render::{self as render, Artwork, RenderError};
use serde::Serialize;
use tauri::ipc::Response;
use tauri::{State, WebviewWindow};

use crate::state::{AppState, FolderView, ImportedEmblem, MAX_FOLDERS};

/// Name of the environment variable that enables the startup measurement line.
const BENCH_ENV: &str = "FOLDRUNE_BENCH";
/// Largest preview the UI may request.
const MAX_PREVIEW_SIZE: u32 = 512;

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
pub struct CollectionView {
    id: &'static str,
    title: &'static str,
    license: &'static str,
    source_url: &'static str,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    name: &'static str,
    version: &'static str,
    templates: &'static [&'static str],
    collections: Vec<CollectionView>,
}

/// Error shape shared by all commands: a stable code plus a display message
/// that never contains the rejected input.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IpcError {
    code: &'static str,
    message: String,
}

impl IpcError {
    fn new(code: &'static str, message: &str) -> Self {
        Self {
            code,
            message: message.to_owned(),
        }
    }
}

impl From<RecipeError> for IpcError {
    fn from(error: RecipeError) -> Self {
        Self {
            code: error.code(),
            message: error.to_string(),
        }
    }
}

impl From<RenderError> for IpcError {
    fn from(error: RenderError) -> Self {
        Self {
            code: error.code(),
            message: error.to_string(),
        }
    }
}

impl From<PlatformError> for IpcError {
    fn from(error: PlatformError) -> Self {
        Self {
            code: error.code(),
            message: error.to_string(),
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IconPage {
    total: usize,
    names: Vec<&'static str>,
}

/// Outcome of applying or undoing on one folder.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderResult {
    id: u32,
    ok: bool,
    message: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderSelection {
    folders: Vec<FolderView>,
    /// Reasons for selected folders that were not added.
    rejected: Vec<String>,
}

#[tauri::command]
pub fn app_info() -> AppInfo {
    AppInfo {
        name: "FoldRune",
        version: env!("CARGO_PKG_VERSION"),
        templates: &render::TEMPLATE_IDS,
        collections: library::COLLECTIONS
            .iter()
            .map(|collection| CollectionView {
                id: collection.id,
                title: collection.title,
                license: collection.license,
                source_url: collection.source_url,
            })
            .collect(),
    }
}

/// Called once by the UI after its first rendered frame. When `FOLDRUNE_BENCH`
/// is set, writes `ui_ready_ms=<n>` (time since `main` started) to stdout for
/// `scripts/measure-baseline.ps1`. Otherwise it does nothing.
#[tauri::command]
pub fn ui_ready(clock: State<'_, StartupClock>) {
    if clock.reported.swap(true, Ordering::Relaxed) || std::env::var_os(BENCH_ENV).is_none() {
        return;
    }
    let elapsed_ms = clock.started.elapsed().as_millis();
    let mut stdout = std::io::stdout();
    // Measurement output only; a closed stdout must never affect the app.
    let _ = writeln!(stdout, "ui_ready_ms={elapsed_ms}");
    let _ = stdout.flush();
}

/// Renders a recipe to a PNG of `size` x `size` pixels and returns the raw bytes.
#[tauri::command(async)]
pub fn render_preview(
    state: State<'_, AppState>,
    recipe: RecipeInput,
    size: u32,
) -> Result<Response, IpcError> {
    if size > MAX_PREVIEW_SIZE {
        return Err(RenderError::UnsupportedSize.into());
    }
    let recipe = StyleRecipe::try_from(recipe)?;
    let artwork = emblem_artwork(&state, &recipe)?;
    let png = render::render_png(&recipe, artwork.as_ref(), size)?;
    Ok(Response::new(png))
}

/// Searches the bundled icon library.
#[tauri::command]
pub fn search_icons(query: String, offset: usize, limit: usize) -> IconPage {
    let page = library::search(&query, offset, limit);
    IconPage {
        total: page.total,
        names: page.items.iter().map(|entry| entry.name).collect(),
    }
}

/// Renders thumbnails for a page of library icons as one PNG grid.
#[tauri::command(async)]
pub fn icon_sheet(
    names: Vec<String>,
    cell: u32,
    columns: u32,
    color: String,
) -> Result<Response, IpcError> {
    if names.len() > library::MAX_PAGE_SIZE {
        return Err(RenderError::UnsupportedSize.into());
    }
    let color = Rgb::parse_hex(&color)?;
    let icons = names
        .iter()
        .map(|name| {
            let entry = library::find(library::LUCIDE, name).ok_or(RenderError::EmblemMissing)?;
            Artwork::from_stroke_icon(entry.body, color)
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Response::new(render::render_icon_sheet(
        &icons, cell, columns,
    )?))
}

/// Lets the user pick an SVG or PNG file, validates it and keeps it for this
/// session. Returns `None` when the dialog is cancelled.
#[tauri::command(async)]
pub fn import_emblem(
    window: WebviewWindow,
    state: State<'_, AppState>,
) -> Result<Option<ImportedEmblem>, IpcError> {
    let Some(path) = rfd::FileDialog::new()
        .set_parent(&window)
        .set_title("Choose an SVG or PNG image")
        .add_filter("Images", &["svg", "png"])
        .pick_file()
    else {
        return Ok(None);
    };

    let too_large = || IpcError::from(RenderError::ImportTooLarge);
    let unreadable = || IpcError::new("import_unreadable", "The file could not be read.");
    let metadata = std::fs::metadata(&path).map_err(|_| unreadable())?;
    let max_bytes = u64::try_from(render::limits::MAX_IMPORT_BYTES).unwrap_or(u64::MAX);
    if !metadata.is_file() || metadata.len() > max_bytes {
        return Err(too_large());
    }
    let bytes = std::fs::read(&path).map_err(|_| unreadable())?;
    // Validate now so a bad file is reported at import, not at first render.
    Artwork::from_import(&bytes)?;

    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    Ok(Some(state.add_custom_artwork(name, bytes)))
}

/// Opens the native folder picker and adds the chosen folders.
#[tauri::command(async)]
pub fn pick_folders(window: WebviewWindow, state: State<'_, AppState>) -> FolderSelection {
    let picked = rfd::FileDialog::new()
        .set_parent(&window)
        .set_title("Choose folders to customize")
        .pick_folders()
        .unwrap_or_default();

    let mut rejected = Vec::new();
    for path in picked {
        if let Err(error) = state.add_folder(&path) {
            let name = path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
            rejected.push(format!("{name}: {error}"));
        }
    }
    FolderSelection {
        folders: state.folder_views(),
        rejected,
    }
}

#[tauri::command]
pub fn list_folders(state: State<'_, AppState>) -> Vec<FolderView> {
    state.folder_views()
}

#[tauri::command]
pub fn remove_folder(state: State<'_, AppState>, id: u32) -> Vec<FolderView> {
    state.remove_folder(id);
    state.folder_views()
}

/// Renders the recipe to an icon and applies it to each listed folder.
/// Folders are processed one after another; one failure does not stop the rest.
#[tauri::command(async)]
pub fn apply_recipe(
    state: State<'_, AppState>,
    recipe: RecipeInput,
    folder_ids: Vec<u32>,
) -> Result<Vec<FolderResult>, IpcError> {
    apply_to_folders(&state, recipe, folder_ids)
}

fn apply_to_folders(
    state: &AppState,
    recipe: RecipeInput,
    folder_ids: Vec<u32>,
) -> Result<Vec<FolderResult>, IpcError> {
    if folder_ids.len() > MAX_FOLDERS {
        return Err(IpcError::new(
            "too_many_folders",
            "Too many folders were selected.",
        ));
    }
    let recipe = StyleRecipe::try_from(recipe)?;
    let artwork = emblem_artwork(state, &recipe)?;
    let icon = render::render_ico(&recipe, artwork.as_ref())?;

    Ok(folder_ids
        .into_iter()
        .map(|id| {
            let outcome = state
                .folder_path(id)
                .ok_or_else(|| "This folder is no longer in the list.".to_owned())
                .and_then(|path| {
                    state
                        .adapter()
                        .apply(&path, &icon)
                        .map_err(|error| error.to_string())
                });
            match outcome {
                Ok(()) => FolderResult {
                    id,
                    ok: true,
                    message: "Icon applied.".to_owned(),
                },
                Err(message) => FolderResult {
                    id,
                    ok: false,
                    message,
                },
            }
        })
        .collect())
}

/// Removes FoldRune's customization from each listed folder.
#[tauri::command(async)]
pub fn undo_folders(
    state: State<'_, AppState>,
    folder_ids: Vec<u32>,
) -> Result<Vec<FolderResult>, IpcError> {
    undo_in_folders(&state, folder_ids)
}

fn undo_in_folders(state: &AppState, folder_ids: Vec<u32>) -> Result<Vec<FolderResult>, IpcError> {
    if folder_ids.len() > MAX_FOLDERS {
        return Err(IpcError::new(
            "too_many_folders",
            "Too many folders were selected.",
        ));
    }
    Ok(folder_ids
        .into_iter()
        .map(|id| {
            let outcome = state
                .folder_path(id)
                .ok_or_else(|| "This folder is no longer in the list.".to_owned())
                .and_then(|path| {
                    state
                        .adapter()
                        .undo(&path)
                        .map_err(|error| error.to_string())
                });
            match outcome {
                Ok(undo) => FolderResult {
                    id,
                    ok: true,
                    message: undo_message(undo).to_owned(),
                },
                Err(message) => FolderResult {
                    id,
                    ok: false,
                    message,
                },
            }
        })
        .collect())
}

fn undo_message(outcome: UndoOutcome) -> &'static str {
    match outcome {
        UndoOutcome::Restored => "Restored to how it was before FoldRune.",
        UndoOutcome::RemovedOwnedChanges => {
            "FoldRune's icon was removed. Other changes made to this folder since were kept."
        }
        UndoOutcome::NothingToUndo => "This folder has no FoldRune icon.",
    }
}

/// Resolves the artwork a recipe's emblem refers to.
fn emblem_artwork(state: &AppState, recipe: &StyleRecipe) -> Result<Option<Artwork>, IpcError> {
    let Some(emblem) = recipe.emblem() else {
        return Ok(None);
    };
    let artwork = match emblem.source() {
        EmblemSource::Library { collection, name } => {
            let entry = library::find(collection, name).ok_or(RenderError::EmblemMissing)?;
            Artwork::from_stroke_icon(entry.body, emblem.color())?
        }
        EmblemSource::Custom { id } => {
            let bytes = state
                .custom_artwork(*id)
                .ok_or(RenderError::EmblemMissing)?;
            Artwork::from_import(&bytes)?
        }
    };
    Ok(Some(artwork))
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::path::{Path, PathBuf};

    use foldrune_core::EmblemInput;
    use foldrune_platform::windows::WindowsAdapter;

    fn sandbox(name: &str) -> PathBuf {
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../fixtures/sandbox");
        let base = std::fs::canonicalize(base).expect("sandbox exists");
        let base = PathBuf::from(base.to_string_lossy().trim_start_matches(r"\\?\"));
        let root = base
            .join("command-tests")
            .join(format!("{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("sandbox created");
        root
    }

    fn recipe(emblem: Option<EmblemInput>) -> RecipeInput {
        RecipeInput {
            schema_version: foldrune_core::SCHEMA_VERSION,
            template_id: "classic".to_owned(),
            primary_color: "#10b981".to_owned(),
            accent_color: "#047857".to_owned(),
            emblem,
        }
    }

    fn emblem(source: EmblemSource) -> EmblemInput {
        EmblemInput {
            source,
            color: "#ffffff".to_owned(),
            x: 500,
            y: 610,
            scale: 420,
        }
    }

    /// End to end without the UI: recipe -> rendered icon -> folder -> undo.
    #[test]
    fn applies_a_rendered_icon_to_sandbox_folders_and_undoes_it() {
        let root = sandbox("apply");
        let state =
            AppState::new(WindowsAdapter::new(root.join("journal")).without_shell_notifications());
        for name in ["One", "Two"] {
            let folder = root.join(name);
            std::fs::create_dir(&folder).expect("create");
            state.add_folder(&folder).expect("add");
        }
        let ids: Vec<u32> = state.folder_views().iter().map(FolderView::id).collect();
        let star = emblem(EmblemSource::Library {
            collection: "lucide".to_owned(),
            name: "star".to_owned(),
        });

        let mut requested = ids.clone();
        requested.push(9999);
        let results = apply_to_folders(&state, recipe(Some(star)), requested).expect("apply");
        assert_eq!(
            results.iter().map(|result| result.ok).collect::<Vec<_>>(),
            [true, true, false]
        );

        for name in ["One", "Two"] {
            let folder = root.join(name);
            let icon_path = std::fs::read_dir(&folder)
                .expect("read")
                .filter_map(Result::ok)
                .map(|entry| entry.path())
                .find(|path| path.extension().is_some_and(|extension| extension == "ico"))
                .expect("icon file written");
            let icon = std::fs::read(icon_path).expect("read icon");
            assert_eq!(&icon[..4], &[0, 0, 1, 0], "ICO header");
            assert_eq!(u16::from_le_bytes([icon[4], icon[5]]), 7, "seven sizes");
            assert!(folder.join("desktop.ini").exists());
        }
        assert!(state.folder_views().iter().all(FolderView::customized));

        let undone = undo_in_folders(&state, ids).expect("undo");
        assert!(undone.iter().all(|result| result.ok));
        for name in ["One", "Two"] {
            assert_eq!(
                std::fs::read_dir(root.join(name)).expect("read").count(),
                0,
                "{name} is empty again"
            );
        }
    }

    #[test]
    fn apply_fails_before_touching_folders_when_the_recipe_is_unusable() {
        let root = sandbox("unusable");
        let state =
            AppState::new(WindowsAdapter::new(root.join("journal")).without_shell_notifications());
        let folder = root.join("Folder");
        std::fs::create_dir(&folder).expect("create");
        state.add_folder(&folder).expect("add");
        let ids: Vec<u32> = state.folder_views().iter().map(FolderView::id).collect();

        let missing_icon = emblem(EmblemSource::Library {
            collection: "lucide".to_owned(),
            name: "no-such-icon".to_owned(),
        });
        let missing_import = emblem(EmblemSource::Custom { id: 42 });
        for bad in [missing_icon, missing_import] {
            let error = apply_to_folders(&state, recipe(Some(bad)), ids.clone()).err();
            assert_eq!(error.map(|error| error.code), Some("emblem_missing"));
        }
        let mut bad_color = recipe(None);
        bad_color.primary_color = "green".to_owned();
        assert_eq!(
            apply_to_folders(&state, bad_color, ids.clone())
                .err()
                .map(|error| error.code),
            Some("invalid_color")
        );
        let too_many = vec![1; MAX_FOLDERS + 1];
        assert_eq!(
            apply_to_folders(&state, recipe(None), too_many)
                .err()
                .map(|error| error.code),
            Some("too_many_folders")
        );
        assert_eq!(std::fs::read_dir(&folder).expect("read").count(), 0);
    }

    #[test]
    fn imported_artwork_is_used_by_id() {
        let root = sandbox("import");
        let state =
            AppState::new(WindowsAdapter::new(root.join("journal")).without_shell_notifications());
        let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 4 4"><rect width="4" height="4" fill="#f00"/></svg>"##;
        let imported = state.add_custom_artwork("square.svg".to_owned(), svg.to_vec());
        let validated = StyleRecipe::try_from(recipe(Some(emblem(EmblemSource::Custom {
            id: imported.id(),
        }))))
        .expect("valid");
        assert!(emblem_artwork(&state, &validated)
            .expect("resolves")
            .is_some());
    }

    #[test]
    fn errors_serialize_with_stable_codes() {
        let error = IpcError::from(RecipeError::InvalidColor);
        assert_eq!(
            serde_json::to_string(&error).ok().as_deref(),
            Some(r#"{"code":"invalid_color","message":"invalid color; expected #RGB or #RRGGBB"}"#)
        );
        assert_eq!(
            IpcError::from(RenderError::EmblemMissing).code,
            "emblem_missing"
        );
    }

    #[test]
    fn app_info_lists_templates_and_collections() {
        let info = app_info();
        assert_eq!(info.version, env!("CARGO_PKG_VERSION"));
        assert!(info.templates.contains(&"classic"));
        assert_eq!(
            info.collections
                .first()
                .map(|collection| collection.license),
            Some("ISC")
        );
    }

    #[test]
    fn search_icons_is_bounded() {
        let page = search_icons("star".to_owned(), 0, usize::MAX);
        assert!(page.total >= 1);
        assert!(page.names.len() <= library::MAX_PAGE_SIZE);
        assert_eq!(page.names.first(), Some(&"star"));
    }

    #[test]
    fn icon_sheet_rejects_unknown_icons_and_bad_colors() {
        let unknown = icon_sheet(vec!["no-such-icon".to_owned()], 32, 4, "#888888".to_owned());
        assert_eq!(
            unknown.err().map(|error| error.code),
            Some("emblem_missing")
        );
        let bad_color = icon_sheet(vec!["star".to_owned()], 32, 4, "gray".to_owned());
        assert_eq!(
            bad_color.err().map(|error| error.code),
            Some("invalid_color")
        );
        assert!(icon_sheet(
            vec!["star".to_owned(), "folder".to_owned()],
            32,
            4,
            "#888888".to_owned()
        )
        .is_ok());
    }
}
