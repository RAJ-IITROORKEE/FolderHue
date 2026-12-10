//! Session state owned by Rust: the folders the user selected and the
//! artwork they imported. The frontend refers to both by opaque ids only.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use folderhue_platform::windows::{validate_folder, WindowsAdapter};
use folderhue_platform::PlatformError;
use serde::Serialize;

/// Most folders that can be listed at once.
pub const MAX_FOLDERS: usize = 200;
/// Imported images kept in memory; importing more drops the oldest.
const MAX_CUSTOM_ARTWORK: usize = 8;

/// What the UI is shown about a selected folder.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderView {
    id: u32,
    /// The folder's own name.
    name: String,
    /// Full path, for display only. The UI cannot send paths back.
    path: String,
    /// Whether the folder currently has a FolderHue icon.
    customized: bool,
}

impl FolderView {
    #[cfg(test)]
    pub fn id(&self) -> u32 {
        self.id
    }

    #[cfg(test)]
    pub fn customized(&self) -> bool {
        self.customized
    }
}

/// What the UI is shown about an imported image.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportedEmblem {
    id: u32,
    name: String,
}

impl ImportedEmblem {
    #[cfg(test)]
    pub fn id(&self) -> u32 {
        self.id
    }
}

struct FolderEntry {
    id: u32,
    path: PathBuf,
}

struct CustomArtwork {
    id: u32,
    bytes: Vec<u8>,
}

#[derive(Default)]
struct Inner {
    folders: Vec<FolderEntry>,
    custom: Vec<CustomArtwork>,
    next_id: u32,
}

impl Inner {
    fn allocate_id(&mut self) -> u32 {
        self.next_id = self.next_id.wrapping_add(1);
        self.next_id
    }
}

pub struct AppState {
    inner: Mutex<Inner>,
    adapter: WindowsAdapter,
}

impl AppState {
    pub fn new(adapter: WindowsAdapter) -> Self {
        Self {
            inner: Mutex::new(Inner::default()),
            adapter,
        }
    }

    pub fn adapter(&self) -> &WindowsAdapter {
        &self.adapter
    }

    /// Validates a folder and adds it to the list. Adding a folder that is
    /// already listed is not an error.
    pub fn add_folder(&self, path: &Path) -> Result<(), PlatformError> {
        let folder = validate_folder(path)?;
        let mut inner = self.lock();
        let already_listed = inner
            .folders
            .iter()
            .any(|entry| same_path(&entry.path, &folder));
        if already_listed {
            return Ok(());
        }
        if inner.folders.len() >= MAX_FOLDERS {
            return Err(PlatformError::FolderRejected("the folder list is full"));
        }
        let id = inner.allocate_id();
        inner.folders.push(FolderEntry { id, path: folder });
        Ok(())
    }

    pub fn remove_folder(&self, id: u32) {
        self.lock().folders.retain(|entry| entry.id != id);
    }

    pub fn folder_path(&self, id: u32) -> Option<PathBuf> {
        self.lock()
            .folders
            .iter()
            .find(|entry| entry.id == id)
            .map(|entry| entry.path.clone())
    }

    pub fn folder_views(&self) -> Vec<FolderView> {
        let folders: Vec<(u32, PathBuf)> = self
            .lock()
            .folders
            .iter()
            .map(|entry| (entry.id, entry.path.clone()))
            .collect();
        // File-system checks happen outside the lock.
        folders
            .into_iter()
            .map(|(id, path)| FolderView {
                id,
                name: path
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_default(),
                customized: self.adapter.is_customized(&path).unwrap_or(false),
                path: path.to_string_lossy().into_owned(),
            })
            .collect()
    }

    /// Keeps validated image bytes for this session and returns their id.
    pub fn add_custom_artwork(&self, name: String, bytes: Vec<u8>) -> ImportedEmblem {
        let mut inner = self.lock();
        let id = inner.allocate_id();
        if inner.custom.len() >= MAX_CUSTOM_ARTWORK {
            inner.custom.remove(0);
        }
        inner.custom.push(CustomArtwork { id, bytes });
        ImportedEmblem { id, name }
    }

    pub fn custom_artwork(&self, id: u32) -> Option<Vec<u8>> {
        self.lock()
            .custom
            .iter()
            .find(|artwork| artwork.id == id)
            .map(|artwork| artwork.bytes.clone())
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        // The state stays consistent even if a holder panicked.
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn same_path(left: &Path, right: &Path) -> bool {
    left.to_string_lossy()
        .eq_ignore_ascii_case(&right.to_string_lossy())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sandbox(name: &str) -> PathBuf {
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../fixtures/sandbox");
        let base = std::fs::canonicalize(base).expect("sandbox exists");
        let base = PathBuf::from(base.to_string_lossy().trim_start_matches(r"\\?\"));
        let root = base
            .join("app-state-tests")
            .join(format!("{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("sandbox created");
        root
    }

    fn state(root: &Path) -> AppState {
        AppState::new(WindowsAdapter::new(root.join("journal")).without_shell_notifications())
    }

    #[test]
    fn folders_are_validated_deduplicated_and_removable() {
        let root = sandbox("folders");
        let folder = root.join("Alpha");
        std::fs::create_dir(&folder).expect("create");
        let state = state(&root);

        state.add_folder(&folder).expect("valid folder");
        state
            .add_folder(Path::new(&folder.to_string_lossy().to_uppercase()))
            .expect("same folder again");
        assert!(state.add_folder(&root.join("missing")).is_err());
        assert!(state.add_folder(Path::new(r"\\server\share")).is_err());

        let views = state.folder_views();
        assert_eq!(views.len(), 1);
        assert_eq!(views[0].name, "Alpha");
        assert!(!views[0].customized);

        let id = views[0].id;
        assert_eq!(state.folder_path(id), Some(folder));
        state.remove_folder(id);
        assert!(state.folder_views().is_empty());
        assert_eq!(state.folder_path(id), None);
    }

    #[test]
    fn custom_artwork_is_bounded() {
        let root = sandbox("artwork");
        let state = state(&root);
        let first = state.add_custom_artwork("first.svg".to_owned(), vec![1]);
        for index in 0..MAX_CUSTOM_ARTWORK {
            state.add_custom_artwork(format!("{index}.svg"), vec![2]);
        }
        assert_eq!(
            state.custom_artwork(first.id),
            None,
            "oldest import is dropped"
        );
        assert_eq!(state.lock().custom.len(), MAX_CUSTOM_ARTWORK);
    }
}
