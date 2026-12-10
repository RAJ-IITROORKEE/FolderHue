//! Windows adapter: applies and removes a folder icon through the documented
//! `desktop.ini` mechanism.
//!
//! What it writes inside a folder: one hidden icon file named
//! `.folderhue-<hash>.ico` and one `IconResource` line in `desktop.ini`. It
//! also sets the folder's read-only attribute, which is how Windows knows to
//! read `desktop.ini`. Everything else in the folder is left untouched, and
//! every change is recorded in the journal first so it can be undone.

use std::fs;
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::fs::MetadataExt;
use std::path::{Component, Path, PathBuf};

use windows_sys::Win32::Storage::FileSystem::{
    SetFileAttributesW, FILE_ATTRIBUTE_ARCHIVE, FILE_ATTRIBUTE_HIDDEN, FILE_ATTRIBUTE_NORMAL,
    FILE_ATTRIBUTE_NOT_CONTENT_INDEXED, FILE_ATTRIBUTE_READONLY, FILE_ATTRIBUTE_REPARSE_POINT,
    FILE_ATTRIBUTE_SYSTEM,
};
use windows_sys::Win32::UI::Shell::{
    SHChangeNotify, SHGetSetFolderCustomSettings, FCSM_ICONFILE, FCS_FORCEWRITE, SHCNE_UPDATEDIR,
    SHCNE_UPDATEITEM, SHCNF_PATHW, SHFOLDERCUSTOMSETTINGS,
};

use crate::ini::{is_owned_icon_name, IniDocument};
use crate::journal::{write_atomically, Journal, Record};
use crate::{content_hash, PlatformError, OWNED_PREFIX};

const INI_NAME: &str = "desktop.ini";
/// A `desktop.ini` larger than this is not edited.
const MAX_INI_BYTES: u64 = 1024 * 1024;
/// Hex digits of the content hash used in icon file names.
const ICON_NAME_HASH_LEN: usize = 12;
/// Attributes that `SetFileAttributesW` can change and that FolderHue restores.
const SETTABLE_ATTRIBUTES: u32 = FILE_ATTRIBUTE_READONLY
    | FILE_ATTRIBUTE_HIDDEN
    | FILE_ATTRIBUTE_SYSTEM
    | FILE_ATTRIBUTE_ARCHIVE
    | FILE_ATTRIBUTE_NOT_CONTENT_INDEXED;
const HIDDEN_SYSTEM: u32 = FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_SYSTEM;
/// Environment variables naming folders FolderHue refuses to work in.
const PROTECTED_ROOTS: [&str; 4] = [
    "SystemRoot",
    "ProgramFiles",
    "ProgramFiles(x86)",
    "ProgramData",
];

/// Result of an undo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UndoOutcome {
    /// The folder is exactly as it was before FolderHue changed it.
    Restored,
    /// Something else changed `desktop.ini` afterwards, or the undo record is
    /// missing: only FolderHue's own line and icon file were removed.
    RemovedOwnedChanges,
    /// FolderHue had not customized this folder.
    NothingToUndo,
}

/// Applies and removes folder icons.
#[derive(Debug, Clone)]
pub struct WindowsAdapter {
    journal: Journal,
    /// Journal written under the product's former name, if any.
    legacy_journal: Option<Journal>,
    notify_shell: bool,
}

impl WindowsAdapter {
    /// `journal_directory` is FolderHue's own data directory for undo records.
    #[must_use]
    pub fn new(journal_directory: PathBuf) -> Self {
        Self {
            journal: Journal::new(journal_directory),
            legacy_journal: None,
            notify_shell: true,
        }
    }

    /// Also takes over undo records from `directory`, the journal of versions
    /// released under the former name FoldRune, the first time each folder is
    /// applied to or undone.
    #[must_use]
    pub fn with_legacy_journal(mut self, directory: PathBuf) -> Self {
        self.legacy_journal = Some(Journal::new(directory));
        self
    }

    fn adopt_legacy_record(&self, folder: &Path) -> Result<(), PlatformError> {
        match &self.legacy_journal {
            Some(legacy) => self.journal.adopt_from(legacy, folder),
            None => Ok(()),
        }
    }

    /// Disables Explorer refresh notifications (for tests).
    #[must_use]
    pub fn without_shell_notifications(mut self) -> Self {
        self.notify_shell = false;
        self
    }

    /// Whether the folder currently points at a FolderHue icon.
    pub fn is_customized(&self, folder: &Path) -> Result<bool, PlatformError> {
        let folder = validate_folder(folder)?;
        Ok(read_ini(&folder.join(INI_NAME))?
            .is_some_and(|ini| IniDocument::decode(&ini.bytes).owned_icon().is_some()))
    }

    /// Gives the folder the icon in `icon` (the bytes of an `.ico` file).
    /// On any failure the folder is put back as it was.
    pub fn apply(&self, folder: &Path, icon: &[u8]) -> Result<(), PlatformError> {
        let folder = validate_folder(folder)?;
        let ini_path = folder.join(INI_NAME);
        let original_ini = read_ini(&ini_path)?;
        let folder_attributes = attributes(&folder)?;
        self.adopt_legacy_record(&folder)?;
        let previous = self.journal.load(&folder)?;

        let icon_hash = content_hash(icon);
        let icon_file = format!("{OWNED_PREFIX}{}.ico", &icon_hash[..ICON_NAME_HASH_LEN]);
        let icon_path = folder.join(&icon_file);

        let mut document = original_ini
            .as_ref()
            .map_or_else(IniDocument::empty, |ini| IniDocument::decode(&ini.bytes));
        document.set_icon(&icon_file);
        let new_ini = document.encode();

        let record = match &previous {
            // Keep the true original state from the first apply.
            Some(previous) => {
                previous.with_icon(icon_file.clone(), icon_hash.clone(), content_hash(&new_ini))
            }
            None => Record::new(
                &folder,
                icon_file.clone(),
                icon_hash.clone(),
                content_hash(&new_ini),
                original_ini.as_ref().map(|ini| ini.attributes),
                folder_attributes,
            ),
        };
        let backup = match &previous {
            Some(_) => None,
            None => original_ini.as_ref().map(|ini| ini.bytes.as_slice()),
        };
        // Journal first: an interrupted apply can still be undone.
        self.journal.save(&folder, &record, backup)?;

        let mut created_icon = false;
        let changed = (|| -> Result<(), PlatformError> {
            created_icon = write_icon(&icon_path, icon)?;
            replace_file(&ini_path, &new_ini)?;
            set_attributes(&ini_path, HIDDEN_SYSTEM)?;
            set_attributes(
                &folder,
                (folder_attributes & SETTABLE_ATTRIBUTES) | FILE_ATTRIBUTE_READONLY,
            )?;
            Ok(())
        })();

        if let Err(error) = changed {
            // Best-effort rollback; the original error is what the caller sees.
            match &original_ini {
                Some(ini) => {
                    let _ = replace_file(&ini_path, &ini.bytes);
                    let _ = set_attributes(&ini_path, ini.attributes & SETTABLE_ATTRIBUTES);
                }
                None => {
                    let _ = remove_if_content_is(&ini_path, &content_hash(&new_ini));
                }
            }
            if created_icon {
                let _ = remove_if_content_is(&icon_path, &icon_hash);
            }
            let _ = set_attributes(&folder, folder_attributes & SETTABLE_ATTRIBUTES);
            let _ = match &previous {
                Some(previous) => self.journal.save(&folder, previous, None),
                None => self.journal.remove(&folder),
            };
            return Err(error);
        }

        if let Some(previous) = previous.filter(|previous| previous.icon_file != icon_file) {
            if is_owned_icon_name(&previous.icon_file) {
                let _ =
                    remove_if_content_is(&folder.join(&previous.icon_file), &previous.icon_hash);
            }
        }

        if self.notify_shell {
            // Explorer ignores change notifications for icons set through
            // desktop.ini, but it refreshes at once when the icon is set with
            // its own API. The API writes the same line FolderHue just wrote.
            shell_set_folder_icon(&folder, Some(&icon_file));
            // If it ever writes something different, remember what is really
            // on disk so undo still recognizes the file as unchanged.
            if let Ok(Some(ini)) = read_ini(&ini_path) {
                let on_disk = content_hash(&ini.bytes);
                if on_disk != record.written_ini_hash {
                    let updated = record.with_icon(icon_file.clone(), icon_hash.clone(), on_disk);
                    self.journal.save(&folder, &updated, None)?;
                }
            }
        }
        self.refresh(&folder);
        Ok(())
    }

    /// Removes FolderHue's customization from a folder.
    pub fn undo(&self, folder: &Path) -> Result<UndoOutcome, PlatformError> {
        let folder = validate_folder(folder)?;
        let ini_path = folder.join(INI_NAME);
        let current_ini = read_ini(&ini_path)?;

        self.adopt_legacy_record(&folder)?;
        let Some(record) = self.journal.load(&folder)? else {
            return self.undo_without_record(&folder, &ini_path, current_ini);
        };

        let unchanged_since_apply = current_ini
            .as_ref()
            .is_some_and(|ini| content_hash(&ini.bytes) == record.written_ini_hash);
        self.clear_icon_in_shell(&folder, current_ini.as_ref(), &record.icon_file);
        let outcome = if unchanged_since_apply {
            if record.ini_existed {
                replace_file(&ini_path, &self.journal.original_ini(&folder)?)?;
                let original_attributes = record.original_ini_attributes.unwrap_or(HIDDEN_SYSTEM);
                set_attributes(&ini_path, original_attributes & SETTABLE_ATTRIBUTES)?;
            } else {
                remove_file(&ini_path)?;
            }
            let expected_attributes =
                (record.original_folder_attributes & SETTABLE_ATTRIBUTES) | FILE_ATTRIBUTE_READONLY;
            if attributes(&folder)? & SETTABLE_ATTRIBUTES == expected_attributes {
                set_attributes(
                    &folder,
                    record.original_folder_attributes & SETTABLE_ATTRIBUTES,
                )?;
            }
            UndoOutcome::Restored
        } else {
            // Someone else edited desktop.ini after FolderHue: take out only our line.
            remove_owned_line(&ini_path, current_ini, &record.icon_file)?;
            UndoOutcome::RemovedOwnedChanges
        };

        if is_owned_icon_name(&record.icon_file) {
            remove_if_content_is(&folder.join(&record.icon_file), &record.icon_hash)?;
        }
        self.journal.remove(&folder)?;
        self.refresh(&folder);
        Ok(outcome)
    }

    /// Undo for a folder that has a FolderHue icon but no undo record (for
    /// example after the folder was moved): removes only what is recognizably ours.
    fn undo_without_record(
        &self,
        folder: &Path,
        ini_path: &Path,
        current_ini: Option<IniFile>,
    ) -> Result<UndoOutcome, PlatformError> {
        let owned_icon = current_ini
            .as_ref()
            .and_then(|ini| IniDocument::decode(&ini.bytes).owned_icon());
        let Some(icon_file) = owned_icon else {
            return Ok(UndoOutcome::NothingToUndo);
        };
        self.clear_icon_in_shell(folder, current_ini.as_ref(), &icon_file);
        remove_owned_line(ini_path, current_ini, &icon_file)?;
        remove_file(&folder.join(&icon_file))?;
        self.refresh(folder);
        Ok(UndoOutcome::RemovedOwnedChanges)
    }

    /// Removes the icon through the shell's API so Explorer shows the change
    /// at once. Only done while `desktop.ini` still points at FolderHue's own
    /// icon; the caller then restores the file's exact previous content.
    fn clear_icon_in_shell(&self, folder: &Path, current_ini: Option<&IniFile>, icon_file: &str) {
        let points_at_ours = current_ini.is_some_and(|ini| {
            IniDocument::decode(&ini.bytes).owned_icon().as_deref() == Some(icon_file)
        });
        if self.notify_shell && points_at_ours {
            shell_set_folder_icon(folder, None);
        }
    }

    fn refresh(&self, folder: &Path) {
        if self.notify_shell {
            notify_shell(folder);
        }
    }
}

/// Checks that `path` is an ordinary local folder FolderHue may customize and
/// returns it in canonical form.
///
/// Rejected: relative paths, network and device paths, drive roots, alternate
/// data streams, links and junctions (the folder itself or any parent), and
/// Windows, Program Files and ProgramData.
pub fn validate_folder(path: &Path) -> Result<PathBuf, PlatformError> {
    let rejected = PlatformError::FolderRejected;
    let text = path
        .to_str()
        .ok_or(rejected("its path is not valid Unicode"))?;
    if text.starts_with(r"\\") || text.starts_with("//") {
        return Err(rejected("network and device paths are not supported"));
    }
    if !path.is_absolute() {
        return Err(rejected("its path is not absolute"));
    }
    let has_relative_part = path
        .components()
        .any(|component| matches!(component, Component::ParentDir | Component::CurDir));
    if has_relative_part || text.chars().skip(2).any(|character| character == ':') {
        return Err(rejected("its path is not a plain folder path"));
    }
    if path.parent().is_none() {
        return Err(rejected("drive roots are not supported"));
    }

    let metadata = fs::symlink_metadata(path).map_err(|error| match error.kind() {
        io::ErrorKind::NotFound => rejected("it does not exist"),
        _ => PlatformError::Io(error),
    })?;
    if metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(rejected("links and junctions are not supported"));
    }
    if !metadata.is_dir() {
        return Err(rejected("it is not a folder"));
    }

    // Canonicalizing resolves links in parent folders. If the result differs
    // from what was given, the path goes through a link, junction or share.
    let canonical = fs::canonicalize(path)?;
    let canonical_text = canonical
        .to_str()
        .ok_or(rejected("its path is not valid Unicode"))?;
    let canonical_text = canonical_text
        .strip_prefix(r"\\?\")
        .unwrap_or(canonical_text);
    let given = text.trim_end_matches(['\\', '/']).replace('/', "\\");
    if canonical_text.starts_with(r"\\") || !canonical_text.eq_ignore_ascii_case(&given) {
        return Err(rejected(
            "its path goes through a link, junction or network share",
        ));
    }

    let lowercase = canonical_text.to_lowercase();
    for variable in PROTECTED_ROOTS {
        let Some(root) = std::env::var_os(variable) else {
            continue;
        };
        let root = root.to_string_lossy().trim_end_matches('\\').to_lowercase();
        if !root.is_empty() && (lowercase == root || lowercase.starts_with(&format!("{root}\\"))) {
            return Err(rejected("system folders are not supported"));
        }
    }
    Ok(PathBuf::from(canonical_text))
}

struct IniFile {
    bytes: Vec<u8>,
    attributes: u32,
}

/// Reads `desktop.ini` if it exists. Anything but a regular, reasonably
/// small file is refused.
fn read_ini(path: &Path) -> Result<Option<IniFile>, PlatformError> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    let attributes = metadata.file_attributes();
    if !metadata.is_file()
        || attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0
        || metadata.len() > MAX_INI_BYTES
    {
        return Err(PlatformError::UnsupportedIni);
    }
    Ok(Some(IniFile {
        bytes: fs::read(path)?,
        attributes,
    }))
}

/// Writes the icon file. Returns whether a new file was created; an existing
/// file with identical content is reused.
fn write_icon(path: &Path, icon: &[u8]) -> Result<bool, PlatformError> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => {
            let identical = metadata.is_file() && fs::read(path)? == icon;
            return if identical {
                Ok(false)
            } else {
                Err(PlatformError::IconCollision)
            };
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.into()),
    }
    write_atomically(path, icon)?;
    set_attributes(path, HIDDEN_SYSTEM)?;
    Ok(true)
}

/// Replaces a file's content. Hidden, system and read-only attributes are
/// cleared first because they block replacement.
fn replace_file(path: &Path, bytes: &[u8]) -> Result<(), PlatformError> {
    if path.exists() {
        set_attributes(path, FILE_ATTRIBUTE_NORMAL)?;
    }
    write_atomically(path, bytes)?;
    Ok(())
}

fn remove_file(path: &Path) -> Result<(), PlatformError> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_file() => {
            set_attributes(path, FILE_ATTRIBUTE_NORMAL)?;
            fs::remove_file(path)?;
            Ok(())
        }
        Ok(_) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    }
}

/// Deletes a file only if it still has the content FolderHue wrote.
fn remove_if_content_is(path: &Path, expected_hash: &str) -> Result<(), PlatformError> {
    match fs::read(path) {
        Ok(bytes) if content_hash(&bytes) == expected_hash => remove_file(path),
        Ok(_) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    }
}

/// Removes FolderHue's `IconResource` line; deletes `desktop.ini` when nothing
/// else is left in it.
fn remove_owned_line(
    ini_path: &Path,
    current: Option<IniFile>,
    icon_file: &str,
) -> Result<(), PlatformError> {
    let Some(current) = current else {
        return Ok(());
    };
    let mut document = IniDocument::decode(&current.bytes);
    if !document.remove_icon(icon_file) {
        return Ok(());
    }
    if document.has_keys() {
        replace_file(ini_path, &document.encode())?;
        set_attributes(ini_path, current.attributes & SETTABLE_ATTRIBUTES)?;
    } else {
        remove_file(ini_path)?;
    }
    Ok(())
}

fn attributes(path: &Path) -> Result<u32, PlatformError> {
    Ok(fs::symlink_metadata(path)?.file_attributes())
}

fn to_wide(path: &Path) -> Vec<u16> {
    path.as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

fn set_attributes(path: &Path, attributes: u32) -> Result<(), PlatformError> {
    let wide = to_wide(path);
    let attributes = if attributes == 0 {
        FILE_ATTRIBUTE_NORMAL
    } else {
        attributes
    };
    // SAFETY: `wide` is a NUL-terminated UTF-16 string that lives until the
    // call returns, which is all `SetFileAttributesW` requires of its pointer.
    let succeeded = unsafe { SetFileAttributesW(wide.as_ptr(), attributes) };
    if succeeded == 0 {
        return Err(io::Error::last_os_error().into());
    }
    Ok(())
}

/// Sets (`Some`) or clears (`None`) a folder's icon with the shell's own
/// folder-customization API. `icon_file` is a file name inside the folder.
/// Explorer updates the folder's icon immediately when this API is used.
/// Returns whether the shell accepted the call; failure is not fatal because
/// FolderHue has already written `desktop.ini` itself.
fn shell_set_folder_icon(folder: &Path, icon_file: Option<&str>) -> bool {
    let folder_wide = to_wide(folder);
    let mut icon_wide: Option<Vec<u16>> =
        icon_file.map(|name| name.encode_utf16().chain(std::iter::once(0)).collect());
    let icon_pointer = icon_wide
        .as_mut()
        .map_or(std::ptr::null_mut(), |buffer| buffer.as_mut_ptr());
    let size = u32::try_from(std::mem::size_of::<SHFOLDERCUSTOMSETTINGS>()).unwrap_or(0);

    // SAFETY: `SHFOLDERCUSTOMSETTINGS` is a plain C struct of integers and
    // pointers, for which all-zero bytes are a valid value (null pointers,
    // empty mask).
    let mut settings: SHFOLDERCUSTOMSETTINGS = unsafe { std::mem::zeroed() };
    settings.dwSize = size;
    settings.dwMask = FCSM_ICONFILE;
    settings.pszIconFile = icon_pointer;
    settings.iIconIndex = 0;

    // SAFETY: `settings` is fully initialized with its size set, as the API
    // requires. `pszIconFile` is either null (clear the icon) or points to a
    // NUL-terminated UTF-16 buffer owned by `icon_wide`, and `folder_wide` is
    // a NUL-terminated UTF-16 path; both outlive the call. With
    // `FCS_FORCEWRITE` the API only reads through these pointers.
    let result = unsafe {
        SHGetSetFolderCustomSettings(&mut settings, folder_wide.as_ptr(), FCS_FORCEWRITE)
    };
    result >= 0
}

/// Asks Explorer to re-read the folder and the view that lists it. This
/// complements the folder-customization API; FolderHue never clears icon
/// caches or restarts Explorer.
fn notify_shell(folder: &Path) {
    let mut targets = vec![
        (SHCNE_UPDATEITEM, to_wide(folder)),
        (SHCNE_UPDATEDIR, to_wide(folder)),
    ];
    if let Some(parent) = folder.parent() {
        targets.push((SHCNE_UPDATEDIR, to_wide(parent)));
    }
    for (event, wide) in &targets {
        // SAFETY: with `SHCNF_PATHW` the first item must point to a
        // NUL-terminated UTF-16 path, which `wide` is and remains for the
        // duration of the call. The second item is unused for these events
        // and may be null.
        unsafe {
            SHChangeNotify(
                *event as _,
                SHCNF_PATHW,
                wide.as_ptr().cast(),
                std::ptr::null(),
            );
        }
    }
}
