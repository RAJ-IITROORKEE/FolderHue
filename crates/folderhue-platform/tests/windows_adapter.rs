//! Tests of the Windows adapter against real folders. Every folder is created
//! under `fixtures/sandbox/` in this repository; nothing else is touched and
//! Explorer is not notified.

#![cfg(windows)]

use std::fs;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use folderhue_platform::windows::{validate_folder, UndoOutcome, WindowsAdapter};
use folderhue_platform::PlatformError;

const READONLY: u32 = 0x1;
const HIDDEN: u32 = 0x2;
const SYSTEM: u32 = 0x4;
const ICON_A: &[u8] = b"icon bytes A (content is opaque to the adapter)";
const ICON_B: &[u8] = b"icon bytes B, different";

struct Sandbox {
    root: PathBuf,
    adapter: WindowsAdapter,
}

impl Sandbox {
    fn new(name: &str) -> Self {
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/sandbox");
        let base = fs::canonicalize(base).expect("sandbox exists");
        let base = PathBuf::from(base.to_str().expect("unicode").trim_start_matches(r"\\?\"));
        let root = base
            .join("platform-tests")
            .join(format!("{name}-{}", std::process::id()));
        if root.exists() {
            fs::remove_dir_all(&root).expect("stale sandbox removed");
        }
        fs::create_dir_all(&root).expect("sandbox created");
        let adapter = WindowsAdapter::new(root.join("journal")).without_shell_notifications();
        Self { root, adapter }
    }

    fn folder(&self, name: &str) -> PathBuf {
        let folder = self.root.join(name);
        fs::create_dir_all(&folder).expect("folder created");
        folder
    }
}

fn attributes(path: &Path) -> u32 {
    fs::symlink_metadata(path)
        .expect("metadata")
        .file_attributes()
}

fn owned_icons(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder)
        .expect("read folder")
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| name.starts_with(".folderhue-") || name.starts_with(".foldrune-"))
        .collect();
    names.sort();
    names
}

fn ini(folder: &Path) -> PathBuf {
    folder.join("desktop.ini")
}

fn utf16(text: &str) -> Vec<u8> {
    let mut bytes = vec![0xFF, 0xFE];
    for unit in text.encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    bytes
}

#[test]
fn apply_and_undo_on_a_fresh_folder() {
    let sandbox = Sandbox::new("fresh");
    let folder = sandbox.folder("Project Ünïcode 日本");
    fs::write(folder.join("keep.txt"), b"user data").expect("write");
    let attributes_before = attributes(&folder);
    assert!(!sandbox.adapter.is_customized(&folder).expect("query"));

    sandbox.adapter.apply(&folder, ICON_A).expect("apply");

    let icons = owned_icons(&folder);
    assert_eq!(icons.len(), 1);
    assert_eq!(fs::read(folder.join(&icons[0])).expect("icon"), ICON_A);
    assert_eq!(
        fs::read(ini(&folder)).expect("ini"),
        format!("[.ShellClassInfo]\r\nIconResource={},0\r\n", icons[0]).into_bytes()
    );
    assert_eq!(
        attributes(&ini(&folder)) & (HIDDEN | SYSTEM),
        HIDDEN | SYSTEM
    );
    assert_eq!(
        attributes(&folder.join(&icons[0])) & (HIDDEN | SYSTEM),
        HIDDEN | SYSTEM
    );
    assert_eq!(attributes(&folder) & READONLY, READONLY);
    assert!(sandbox.adapter.is_customized(&folder).expect("query"));

    assert_eq!(
        sandbox.adapter.undo(&folder).expect("undo"),
        UndoOutcome::Restored
    );
    assert!(!ini(&folder).exists());
    assert!(owned_icons(&folder).is_empty());
    assert_eq!(attributes(&folder), attributes_before);
    assert_eq!(
        fs::read(folder.join("keep.txt")).expect("read"),
        b"user data"
    );
    assert_eq!(
        sandbox.adapter.undo(&folder).expect("undo"),
        UndoOutcome::NothingToUndo
    );
}

#[test]
fn existing_desktop_ini_is_merged_and_restored_byte_for_byte() {
    let sandbox = Sandbox::new("existing");
    let folder = sandbox.folder("Documents");
    let original = utf16("; keep this comment\r\n[.ShellClassInfo]\r\nLocalizedResourceName=Документы\r\nIconFile=C:\\old.ico\r\nIconIndex=2\r\n[ViewState]\r\nMode=4\r\n");
    fs::write(ini(&folder), &original).expect("write");

    sandbox.adapter.apply(&folder, ICON_A).expect("apply");
    let icons = owned_icons(&folder);
    let expected = utf16(&format!(
        "; keep this comment\r\n[.ShellClassInfo]\r\nIconResource={},0\r\nLocalizedResourceName=Документы\r\n[ViewState]\r\nMode=4\r\n",
        icons[0]
    ));
    assert_eq!(fs::read(ini(&folder)).expect("ini"), expected);

    assert_eq!(
        sandbox.adapter.undo(&folder).expect("undo"),
        UndoOutcome::Restored
    );
    assert_eq!(fs::read(ini(&folder)).expect("ini"), original);
    assert_eq!(
        attributes(&ini(&folder)) & (HIDDEN | SYSTEM),
        0,
        "original attributes restored"
    );
    assert!(owned_icons(&folder).is_empty());
}

#[test]
fn applying_again_replaces_the_icon_and_undo_returns_to_the_true_original() {
    let sandbox = Sandbox::new("reapply");
    let folder = sandbox.folder("folder");
    let original = b"[.ShellClassInfo]\r\nInfoTip=mine\r\n".to_vec();
    fs::write(ini(&folder), &original).expect("write");

    sandbox.adapter.apply(&folder, ICON_A).expect("first apply");
    let first_icons = owned_icons(&folder);
    sandbox
        .adapter
        .apply(&folder, ICON_B)
        .expect("second apply");
    let second_icons = owned_icons(&folder);
    assert_eq!(second_icons.len(), 1, "the previous icon file is removed");
    assert_ne!(first_icons, second_icons);
    assert_eq!(
        fs::read(folder.join(&second_icons[0])).expect("icon"),
        ICON_B
    );

    sandbox
        .adapter
        .apply(&folder, ICON_B)
        .expect("applying the same icon again is fine");
    assert_eq!(owned_icons(&folder), second_icons);

    assert_eq!(
        sandbox.adapter.undo(&folder).expect("undo"),
        UndoOutcome::Restored
    );
    assert_eq!(fs::read(ini(&folder)).expect("ini"), original);
    assert!(owned_icons(&folder).is_empty());
}

#[test]
fn undo_keeps_changes_made_by_others_after_apply() {
    let sandbox = Sandbox::new("conflict");
    let folder = sandbox.folder("folder");
    sandbox.adapter.apply(&folder, ICON_A).expect("apply");

    let mut edited = fs::read(ini(&folder)).expect("ini");
    edited.extend_from_slice(b"InfoTip=added later by another program\r\n");
    fs::write(ini(&folder), &edited).expect("external edit");

    assert_eq!(
        sandbox.adapter.undo(&folder).expect("undo"),
        UndoOutcome::RemovedOwnedChanges
    );
    assert_eq!(
        fs::read(ini(&folder)).expect("ini"),
        b"[.ShellClassInfo]\r\nInfoTip=added later by another program\r\n"
    );
    assert!(owned_icons(&folder).is_empty());
}

#[test]
fn undo_works_without_a_journal_record() {
    let sandbox = Sandbox::new("no-record");
    let folder = sandbox.folder("folder");
    sandbox.adapter.apply(&folder, ICON_A).expect("apply");
    fs::remove_dir_all(sandbox.root.join("journal")).expect("journal removed");

    assert_eq!(
        sandbox.adapter.undo(&folder).expect("undo"),
        UndoOutcome::RemovedOwnedChanges
    );
    assert!(!ini(&folder).exists());
    assert!(owned_icons(&folder).is_empty());
}

/// Folders customized by FoldRune (the former name) must stay undoable.
#[test]
fn undo_takes_over_records_written_under_the_former_name() {
    let sandbox = Sandbox::new("legacy-journal");
    let folder = sandbox.folder("folder");
    let original = b"[.ShellClassInfo]\r\nInfoTip=mine\r\n".to_vec();
    fs::write(ini(&folder), &original).expect("write");

    let old_app =
        WindowsAdapter::new(sandbox.root.join("old-journal")).without_shell_notifications();
    old_app
        .apply(&folder, ICON_A)
        .expect("apply with the old journal");

    let renamed_app = WindowsAdapter::new(sandbox.root.join("journal"))
        .with_legacy_journal(sandbox.root.join("old-journal"))
        .without_shell_notifications();
    assert_eq!(
        renamed_app.undo(&folder).expect("undo"),
        UndoOutcome::Restored
    );
    assert_eq!(fs::read(ini(&folder)).expect("ini"), original);
    assert!(owned_icons(&folder).is_empty());
    let leftover_records = fs::read_dir(sandbox.root.join("old-journal"))
        .map(|entries| entries.count())
        .unwrap_or(0);
    assert_eq!(leftover_records, 0, "the old record was moved, not copied");
}

#[test]
fn icons_with_the_former_prefix_are_recognized_and_removed() {
    let sandbox = Sandbox::new("legacy-prefix");
    let folder = sandbox.folder("folder");
    let legacy_icon = ".foldrune-0123456789ab.ico";
    fs::write(folder.join(legacy_icon), ICON_A).expect("write");
    fs::write(
        ini(&folder),
        format!("[.ShellClassInfo]\r\nIconResource={legacy_icon},0\r\nInfoTip=keep\r\n"),
    )
    .expect("write");

    assert!(sandbox.adapter.is_customized(&folder).expect("query"));
    assert_eq!(
        sandbox.adapter.undo(&folder).expect("undo"),
        UndoOutcome::RemovedOwnedChanges
    );
    assert_eq!(
        fs::read(ini(&folder)).expect("ini"),
        b"[.ShellClassInfo]\r\nInfoTip=keep\r\n"
    );
    assert!(!folder.join(legacy_icon).exists());
}

/// With shell integration on (as in the real app) the folder must end up in
/// exactly the same state as without it, and undo must still restore it.
#[test]
fn apply_and_undo_through_the_shell_api_keep_the_same_files() {
    let sandbox = Sandbox::new("shell-api");
    let app = WindowsAdapter::new(sandbox.root.join("shell-journal"));

    let fresh = sandbox.folder("fresh");
    let fresh_attributes = attributes(&fresh);
    app.apply(&fresh, ICON_A).expect("apply");
    let icons = owned_icons(&fresh);
    assert_eq!(icons.len(), 1);
    assert_eq!(
        fs::read(ini(&fresh)).expect("ini"),
        format!("[.ShellClassInfo]\r\nIconResource={},0\r\n", icons[0]).into_bytes()
    );
    assert_eq!(
        attributes(&ini(&fresh)) & (HIDDEN | SYSTEM),
        HIDDEN | SYSTEM
    );
    app.apply(&fresh, ICON_B).expect("apply a different icon");
    assert_eq!(owned_icons(&fresh).len(), 1);
    assert_eq!(app.undo(&fresh).expect("undo"), UndoOutcome::Restored);
    assert!(!ini(&fresh).exists());
    assert!(owned_icons(&fresh).is_empty());
    assert_eq!(attributes(&fresh), fresh_attributes);

    let existing = sandbox.folder("existing");
    let original =
        utf16("; note\r\n[.ShellClassInfo]\r\nInfoTip=Привет\r\n[ViewState]\r\nMode=4\r\n");
    fs::write(ini(&existing), &original).expect("write");
    app.apply(&existing, ICON_A).expect("apply");
    let icons = owned_icons(&existing);
    assert_eq!(
        fs::read(ini(&existing)).expect("ini"),
        utf16(&format!(
            "; note\r\n[.ShellClassInfo]\r\nIconResource={},0\r\nInfoTip=Привет\r\n[ViewState]\r\nMode=4\r\n",
            icons[0]
        ))
    );
    assert_eq!(app.undo(&existing).expect("undo"), UndoOutcome::Restored);
    assert_eq!(fs::read(ini(&existing)).expect("ini"), original);
    assert!(owned_icons(&existing).is_empty());

    let edited = sandbox.folder("edited");
    app.apply(&edited, ICON_A).expect("apply");
    let mut changed = fs::read(ini(&edited)).expect("ini");
    changed.extend_from_slice(b"InfoTip=added later\r\n");
    fs::write(ini(&edited), &changed).expect("external edit");
    assert_eq!(
        app.undo(&edited).expect("undo"),
        UndoOutcome::RemovedOwnedChanges
    );
    assert_eq!(
        fs::read(ini(&edited)).expect("ini"),
        b"[.ShellClassInfo]\r\nInfoTip=added later\r\n"
    );
    assert!(owned_icons(&edited).is_empty());
}

#[test]
fn failed_apply_leaves_the_folder_unchanged() {
    let sandbox = Sandbox::new("rollback");
    let folder = sandbox.folder("folder");
    let original = b"[.ShellClassInfo]\r\nInfoTip=mine\r\n".to_vec();
    fs::write(ini(&folder), &original).expect("write");
    let attributes_before = attributes(&folder);

    // Find the icon name FolderHue will use, then occupy it with other content.
    sandbox.adapter.apply(&folder, ICON_A).expect("apply");
    let icon_name = owned_icons(&folder).remove(0);
    sandbox.adapter.undo(&folder).expect("undo");
    fs::write(folder.join(&icon_name), b"someone else's file").expect("write");

    assert!(matches!(
        sandbox.adapter.apply(&folder, ICON_A),
        Err(PlatformError::IconCollision)
    ));
    assert_eq!(fs::read(ini(&folder)).expect("ini"), original);
    assert_eq!(
        fs::read(folder.join(&icon_name)).expect("file"),
        b"someone else's file"
    );
    assert_eq!(attributes(&folder), attributes_before);
    assert_eq!(
        sandbox.adapter.undo(&folder).expect("undo"),
        UndoOutcome::NothingToUndo
    );
}

#[test]
fn desktop_ini_that_is_a_directory_is_refused() {
    let sandbox = Sandbox::new("ini-directory");
    let folder = sandbox.folder("folder");
    fs::create_dir(ini(&folder)).expect("directory named desktop.ini");

    assert!(matches!(
        sandbox.adapter.apply(&folder, ICON_A),
        Err(PlatformError::UnsupportedIni)
    ));
    assert!(owned_icons(&folder).is_empty());
    assert!(ini(&folder).is_dir());
}

#[test]
fn rejects_paths_that_are_not_plain_local_folders() {
    let sandbox = Sandbox::new("validation");
    let folder = sandbox.folder("folder");
    let file = folder.join("file.txt");
    fs::write(&file, b"x").expect("write");

    let with_parent = folder.join("..").join("folder");
    let cases: Vec<PathBuf> = vec![
        PathBuf::from("relative\\folder"),
        PathBuf::from(r"\\server\share\folder"),
        PathBuf::from(r"\\?\C:\Windows"),
        PathBuf::from(r"C:\"),
        file,
        sandbox.root.join("missing"),
        with_parent,
        PathBuf::from(format!("{}:stream", folder.display())),
    ];
    for path in cases {
        assert!(
            matches!(
                validate_folder(&path),
                Err(PlatformError::FolderRejected(_))
            ),
            "{} must be rejected",
            path.display()
        );
    }
    if let Some(system_root) = std::env::var_os("SystemRoot") {
        assert!(matches!(
            validate_folder(Path::new(&system_root)),
            Err(PlatformError::FolderRejected(_))
        ));
    }
    assert_eq!(
        validate_folder(&folder).expect("plain folder is accepted"),
        folder
    );
}

#[test]
fn rejects_junctions_and_paths_through_junctions() {
    let sandbox = Sandbox::new("junction");
    let target = sandbox.folder("target");
    let inside = target.join("inside");
    fs::create_dir(&inside).expect("create");
    let link = sandbox.root.join("link");

    let created = Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(&link)
        .arg(&target)
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false);
    if !created {
        eprintln!("skipped: could not create a junction in the sandbox");
        return;
    }

    assert!(matches!(
        validate_folder(&link),
        Err(PlatformError::FolderRejected(_))
    ));
    assert!(matches!(
        validate_folder(&link.join("inside")),
        Err(PlatformError::FolderRejected(_))
    ));
    assert!(matches!(
        sandbox.adapter.apply(&link.join("inside"), ICON_A),
        Err(PlatformError::FolderRejected(_))
    ));
    assert!(owned_icons(&inside).is_empty());
    // Remove the junction itself (not its target) so cleanup never follows it.
    fs::remove_dir(&link).expect("junction removed");
}
