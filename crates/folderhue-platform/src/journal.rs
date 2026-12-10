//! Undo journal: one small JSON record per customized folder, plus a copy of
//! the folder's original `desktop.ini` when it had one.
//!
//! Records live in FolderHue's own data directory, never inside user folders.
//! They are written before a folder is changed, so an interrupted apply can
//! still be undone.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::{content_hash, PlatformError};

const RECORD_VERSION: u32 = 1;
/// A record larger than this is treated as corrupt.
const MAX_RECORD_BYTES: u64 = 64 * 1024;

/// What FolderHue changed in one folder and what was there before.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    version: u32,
    /// The folder, as the path FolderHue was given.
    pub folder: String,
    /// File name of the icon FolderHue created inside the folder.
    pub icon_file: String,
    /// Hash of that icon's bytes.
    pub icon_hash: String,
    /// Hash of the `desktop.ini` FolderHue wrote.
    pub written_ini_hash: String,
    /// Whether the folder had a `desktop.ini` before FolderHue's first change.
    pub ini_existed: bool,
    /// Attributes of that original `desktop.ini`.
    pub original_ini_attributes: Option<u32>,
    /// Attributes of the folder before FolderHue's first change.
    pub original_folder_attributes: u32,
}

impl Record {
    #[must_use]
    pub fn new(
        folder: &Path,
        icon_file: String,
        icon_hash: String,
        written_ini_hash: String,
        original_ini_attributes: Option<u32>,
        original_folder_attributes: u32,
    ) -> Self {
        Self {
            version: RECORD_VERSION,
            folder: folder.to_string_lossy().into_owned(),
            icon_file,
            icon_hash,
            written_ini_hash,
            ini_existed: original_ini_attributes.is_some(),
            original_ini_attributes,
            original_folder_attributes,
        }
    }

    /// The same record pointing at a newer icon. The original state recorded
    /// by the first apply is kept.
    #[must_use]
    pub fn with_icon(
        &self,
        icon_file: String,
        icon_hash: String,
        written_ini_hash: String,
    ) -> Self {
        Self {
            icon_file,
            icon_hash,
            written_ini_hash,
            ..self.clone()
        }
    }
}

/// The journal directory.
#[derive(Debug, Clone)]
pub struct Journal {
    directory: PathBuf,
}

impl Journal {
    #[must_use]
    pub fn new(directory: PathBuf) -> Self {
        Self { directory }
    }

    /// Loads the record for a folder, if FolderHue has one.
    pub fn load(&self, folder: &Path) -> Result<Option<Record>, PlatformError> {
        let path = self.record_path(folder);
        let metadata = match fs::metadata(&path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error.into()),
        };
        if metadata.len() > MAX_RECORD_BYTES {
            return Err(PlatformError::JournalCorrupt);
        }
        let record: Record =
            serde_json::from_slice(&fs::read(&path)?).map_err(|_| PlatformError::JournalCorrupt)?;
        let same_folder = folder_key(Path::new(&record.folder)) == folder_key(folder);
        if record.version != RECORD_VERSION || !same_folder {
            return Err(PlatformError::JournalCorrupt);
        }
        Ok(Some(record))
    }

    /// Saves a record, and the original `desktop.ini` bytes when given.
    /// An existing backup is never overwritten: the first one is the true original.
    pub fn save(
        &self,
        folder: &Path,
        record: &Record,
        original_ini: Option<&[u8]>,
    ) -> Result<(), PlatformError> {
        fs::create_dir_all(&self.directory)?;
        let backup_path = self.backup_path(folder);
        if let Some(bytes) = original_ini {
            if !backup_path.exists() {
                write_atomically(&backup_path, bytes)?;
            }
        }
        let json = serde_json::to_vec_pretty(record).map_err(|_| PlatformError::JournalCorrupt)?;
        write_atomically(&self.record_path(folder), &json)?;
        Ok(())
    }

    /// Moves a folder's record (and backup) from another journal into this
    /// one, unless this journal already has a record for the folder. Used to
    /// take over undo records written under the product's former name.
    pub fn adopt_from(&self, other: &Journal, folder: &Path) -> Result<(), PlatformError> {
        if self.load(folder)?.is_some() {
            return Ok(());
        }
        let Some(record) = other.load(folder)? else {
            return Ok(());
        };
        let backup = if record.ini_existed {
            Some(other.original_ini(folder)?)
        } else {
            None
        };
        self.save(folder, &record, backup.as_deref())?;
        other.remove(folder)
    }

    /// The original `desktop.ini` bytes saved for a folder.
    pub fn original_ini(&self, folder: &Path) -> Result<Vec<u8>, PlatformError> {
        Ok(fs::read(self.backup_path(folder))?)
    }

    /// Deletes the record and backup for a folder.
    pub fn remove(&self, folder: &Path) -> Result<(), PlatformError> {
        for path in [self.record_path(folder), self.backup_path(folder)] {
            match fs::remove_file(path) {
                Ok(()) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(error.into()),
            }
        }
        Ok(())
    }

    fn record_path(&self, folder: &Path) -> PathBuf {
        self.directory.join(format!("{}.json", folder_key(folder)))
    }

    fn backup_path(&self, folder: &Path) -> PathBuf {
        self.directory
            .join(format!("{}.desktop.ini.bak", folder_key(folder)))
    }
}

/// Journal file stem for a folder. Windows paths are case-insensitive, so the
/// key ignores case and a trailing separator.
fn folder_key(folder: &Path) -> String {
    let normalized = folder
        .to_string_lossy()
        .trim_end_matches(['\\', '/'])
        .to_lowercase();
    content_hash(normalized.as_bytes())
}

/// Writes to a temporary sibling and renames it into place, so a crash never
/// leaves a half-written file under the final name.
pub(crate) fn write_atomically(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(".tmp");
    let temporary = PathBuf::from(temporary);
    fs::write(&temporary, bytes)?;
    fs::rename(&temporary, path).inspect_err(|_| {
        let _ = fs::remove_file(&temporary);
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sandbox(name: &str) -> PathBuf {
        let directory = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/sandbox/journal-tests")
            .join(format!("{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir_all(&directory).expect("sandbox directory");
        directory
    }

    fn record(folder: &Path) -> Record {
        Record::new(
            folder,
            ".folderhue-0123456789ab.ico".to_owned(),
            "aaaa".to_owned(),
            "bbbb".to_owned(),
            Some(6),
            16,
        )
    }

    #[test]
    fn saves_loads_and_removes_records() {
        let directory = sandbox("round-trip");
        let journal = Journal::new(directory.join("journal"));
        let folder = directory.join("Some Folder");

        assert_eq!(journal.load(&folder).expect("load"), None);
        journal
            .save(&folder, &record(&folder), Some(b"original"))
            .expect("save");
        assert_eq!(journal.load(&folder).expect("load"), Some(record(&folder)));
        assert_eq!(journal.original_ini(&folder).expect("backup"), b"original");

        journal.remove(&folder).expect("remove");
        assert_eq!(journal.load(&folder).expect("load"), None);
        journal.remove(&folder).expect("removing twice is fine");
    }

    #[test]
    fn first_backup_is_never_overwritten() {
        let directory = sandbox("backup");
        let journal = Journal::new(directory.join("journal"));
        let folder = directory.join("folder");
        journal
            .save(&folder, &record(&folder), Some(b"first"))
            .expect("save");
        journal
            .save(&folder, &record(&folder), Some(b"second"))
            .expect("save");
        assert_eq!(journal.original_ini(&folder).expect("backup"), b"first");
    }

    #[test]
    fn folder_key_ignores_case_and_trailing_separator() {
        assert_eq!(
            folder_key(Path::new(r"D:\Work\Folder")),
            folder_key(Path::new(r"d:\work\folder\"))
        );
        assert_ne!(
            folder_key(Path::new(r"D:\Work\Folder")),
            folder_key(Path::new(r"D:\Work\Folder2"))
        );
    }

    #[test]
    fn corrupt_or_mismatched_records_are_reported() {
        let directory = sandbox("corrupt");
        let journal = Journal::new(directory.join("journal"));
        let folder = directory.join("folder");
        journal.save(&folder, &record(&folder), None).expect("save");

        fs::write(journal.record_path(&folder), b"{ not json").expect("write");
        assert!(matches!(
            journal.load(&folder),
            Err(PlatformError::JournalCorrupt)
        ));

        let other = directory.join("other");
        let foreign = serde_json::to_vec(&record(&other)).expect("json");
        fs::write(journal.record_path(&folder), foreign).expect("write");
        assert!(matches!(
            journal.load(&folder),
            Err(PlatformError::JournalCorrupt)
        ));
    }
}
