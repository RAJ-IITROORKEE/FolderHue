//! Byte-preserving editing of `desktop.ini`.
//!
//! Only the icon keys of `[.ShellClassInfo]` are touched. Every other
//! section, key, comment, blank line, line ending and the file's encoding are
//! kept exactly as they were.

use crate::{LEGACY_OWNED_PREFIX, OWNED_PREFIX};

const SECTION: &str = ".ShellClassInfo";
const ICON_RESOURCE: &str = "IconResource";
/// Keys that select a folder icon; FolderHue replaces all of them with one
/// `IconResource` line. The previous values stay in the undo journal.
const ICON_KEYS: [&str; 3] = ["iconresource", "iconfile", "iconindex"];

const UTF16_LE_BOM: [u8; 2] = [0xFF, 0xFE];
const UTF8_BOM: [u8; 3] = [0xEF, 0xBB, 0xBF];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Encoding {
    /// UTF-16 little endian with byte-order mark.
    Utf16Le,
    /// UTF-8 with byte-order mark.
    Utf8Bom,
    /// ANSI or UTF-8 without mark. Bytes are mapped one-to-one to characters
    /// so unknown code pages survive a round trip unchanged.
    Bytes,
}

/// A decoded `desktop.ini`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IniDocument {
    encoding: Encoding,
    text: String,
}

impl IniDocument {
    /// A new, empty document. It is written as plain ASCII.
    #[must_use]
    pub fn empty() -> Self {
        Self {
            encoding: Encoding::Bytes,
            text: String::new(),
        }
    }

    /// Decodes file bytes without losing information.
    #[must_use]
    pub fn decode(bytes: &[u8]) -> Self {
        if let Some(body) = bytes.strip_prefix(&UTF16_LE_BOM) {
            let units: Vec<u16> = body
                .chunks(2)
                .map(|pair| u16::from_le_bytes([pair[0], pair.get(1).copied().unwrap_or(0)]))
                .collect();
            // Lossy only for unpaired surrogates, which a valid file never has.
            return Self {
                encoding: Encoding::Utf16Le,
                text: String::from_utf16_lossy(&units),
            };
        }
        if let Some(body) = bytes.strip_prefix(&UTF8_BOM) {
            if let Ok(text) = std::str::from_utf8(body) {
                return Self {
                    encoding: Encoding::Utf8Bom,
                    text: text.to_owned(),
                };
            }
        }
        Self {
            encoding: Encoding::Bytes,
            text: bytes.iter().map(|byte| char::from(*byte)).collect(),
        }
    }

    /// Encodes the document back to file bytes in its original encoding.
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        match self.encoding {
            Encoding::Utf16Le => {
                let mut bytes = UTF16_LE_BOM.to_vec();
                for unit in self.text.encode_utf16() {
                    bytes.extend_from_slice(&unit.to_le_bytes());
                }
                bytes
            }
            Encoding::Utf8Bom => {
                let mut bytes = UTF8_BOM.to_vec();
                bytes.extend_from_slice(self.text.as_bytes());
                bytes
            }
            // Every character came from one byte, and inserted text is ASCII.
            Encoding::Bytes => self
                .text
                .chars()
                .map(|character| u8::try_from(u32::from(character)).unwrap_or(b'?'))
                .collect(),
        }
    }

    /// Points the folder at `icon_file` (a file name inside the folder),
    /// replacing any existing icon keys in `[.ShellClassInfo]`.
    pub fn set_icon(&mut self, icon_file: &str) {
        let newline = self.newline();
        let icon_line = format!("{ICON_RESOURCE}={icon_file},0{newline}");
        let mut output = String::with_capacity(self.text.len() + icon_line.len() + 24);
        let mut in_section = false;
        let mut inserted = false;

        for line in self.text.split_inclusive('\n') {
            if let Some(section) = section_name(line) {
                in_section = section.eq_ignore_ascii_case(SECTION);
                output.push_str(line);
                if !line.ends_with('\n') {
                    output.push_str(newline);
                }
                if in_section && !inserted {
                    output.push_str(&icon_line);
                    inserted = true;
                }
                continue;
            }
            if in_section && key_of(line).is_some_and(|key| ICON_KEYS.contains(&key.as_str())) {
                continue;
            }
            output.push_str(line);
        }

        if !inserted {
            if !output.is_empty() && !output.ends_with('\n') {
                output.push_str(newline);
            }
            output.push_str(&format!("[{SECTION}]{newline}"));
            output.push_str(&icon_line);
        }
        self.text = output;
    }

    /// Removes the `IconResource` line that points at `icon_file`, leaving
    /// everything else alone. Returns whether a line was removed.
    pub fn remove_icon(&mut self, icon_file: &str) -> bool {
        let expected_value = format!("{icon_file},0");
        let mut output = String::with_capacity(self.text.len());
        let mut in_section = false;
        let mut removed = false;

        for line in self.text.split_inclusive('\n') {
            if let Some(section) = section_name(line) {
                in_section = section.eq_ignore_ascii_case(SECTION);
            } else if in_section
                && key_of(line).as_deref() == Some("iconresource")
                && value_of(line).is_some_and(|value| value.eq_ignore_ascii_case(&expected_value))
            {
                removed = true;
                continue;
            }
            output.push_str(line);
        }
        self.text = output;
        removed
    }

    /// The file name of a FolderHue-owned icon this document points at, if any.
    #[must_use]
    pub fn owned_icon(&self) -> Option<String> {
        let mut in_section = false;
        for line in self.text.split_inclusive('\n') {
            if let Some(section) = section_name(line) {
                in_section = section.eq_ignore_ascii_case(SECTION);
            } else if in_section && key_of(line).as_deref() == Some("iconresource") {
                let value = value_of(line)?;
                let file = value.strip_suffix(",0")?;
                if is_owned_icon_name(file) {
                    return Some(file.to_owned());
                }
            }
        }
        None
    }

    /// Whether any key remains, in any section.
    #[must_use]
    pub fn has_keys(&self) -> bool {
        self.text.lines().any(|line| key_of(line).is_some())
    }

    fn newline(&self) -> &'static str {
        if self.text.contains('\n') && !self.text.contains("\r\n") {
            "\n"
        } else {
            "\r\n"
        }
    }
}

/// Whether `name` is exactly the shape of an icon file FolderHue creates:
/// the owned prefix, lowercase hex digits and `.ico`, with no path parts.
#[must_use]
pub fn is_owned_icon_name(name: &str) -> bool {
    [OWNED_PREFIX, LEGACY_OWNED_PREFIX].iter().any(|prefix| {
        name.strip_prefix(prefix)
            .and_then(|rest| rest.strip_suffix(".ico"))
            .is_some_and(|hex| {
                (8..=32).contains(&hex.len())
                    && hex
                        .bytes()
                        .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
            })
    })
}

fn section_name(line: &str) -> Option<&str> {
    line.trim().strip_prefix('[')?.strip_suffix(']')
}

/// Lowercased key of a `key=value` line; `None` for comments, blanks and headers.
fn key_of(line: &str) -> Option<String> {
    let trimmed = line.trim();
    if trimmed.is_empty()
        || trimmed.starts_with(';')
        || trimmed.starts_with('#')
        || trimmed.starts_with('[')
    {
        return None;
    }
    let (key, _) = trimmed.split_once('=')?;
    Some(key.trim().to_ascii_lowercase())
}

fn value_of(line: &str) -> Option<&str> {
    line.trim().split_once('=').map(|(_, value)| value.trim())
}

#[cfg(test)]
mod tests {
    use super::*;

    const ICON: &str = ".folderhue-0123456789ab.ico";

    fn utf16(text: &str) -> Vec<u8> {
        let mut bytes = UTF16_LE_BOM.to_vec();
        for unit in text.encode_utf16() {
            bytes.extend_from_slice(&unit.to_le_bytes());
        }
        bytes
    }

    #[test]
    fn creates_section_in_empty_document() {
        let mut document = IniDocument::empty();
        document.set_icon(ICON);
        assert_eq!(
            document.encode(),
            b"[.ShellClassInfo]\r\nIconResource=.folderhue-0123456789ab.ico,0\r\n"
        );
    }

    #[test]
    fn preserves_other_content_and_replaces_icon_keys() {
        let original = b"; my comment\r\n[.ShellClassInfo]\r\nLocalizedResourceName=@%SystemRoot%\\system32\\shell32.dll,-21770\r\nIconFile=C:\\old.ico\r\nIconIndex=3\r\nInfoTip=Hello\r\n\r\n[ViewState]\r\nMode=\r\nIconResource=keep-me-other-section\r\n";
        let mut document = IniDocument::decode(original);
        document.set_icon(ICON);
        let expected = b"; my comment\r\n[.ShellClassInfo]\r\nIconResource=.folderhue-0123456789ab.ico,0\r\nLocalizedResourceName=@%SystemRoot%\\system32\\shell32.dll,-21770\r\nInfoTip=Hello\r\n\r\n[ViewState]\r\nMode=\r\nIconResource=keep-me-other-section\r\n";
        assert_eq!(
            String::from_utf8_lossy(&document.encode()),
            String::from_utf8_lossy(expected)
        );
    }

    #[test]
    fn appends_section_when_missing_and_handles_missing_final_newline() {
        let mut document = IniDocument::decode(b"[ViewState]\r\nMode=1");
        document.set_icon(ICON);
        assert_eq!(
            document.encode(),
            b"[ViewState]\r\nMode=1\r\n[.ShellClassInfo]\r\nIconResource=.folderhue-0123456789ab.ico,0\r\n"
        );

        let mut header_only = IniDocument::decode(b"[.shellclassinfo]");
        header_only.set_icon(ICON);
        assert_eq!(
            header_only.encode(),
            b"[.shellclassinfo]\r\nIconResource=.folderhue-0123456789ab.ico,0\r\n"
        );
    }

    #[test]
    fn keeps_unix_line_endings() {
        let mut document = IniDocument::decode(b"[.ShellClassInfo]\nInfoTip=x\n");
        document.set_icon(ICON);
        assert_eq!(
            document.encode(),
            b"[.ShellClassInfo]\nIconResource=.folderhue-0123456789ab.ico,0\nInfoTip=x\n"
        );
    }

    #[test]
    fn round_trips_utf16_utf8_bom_and_unknown_bytes() {
        let utf16_original = utf16("[.ShellClassInfo]\r\nInfoTip=Привет 日本\r\n");
        assert_eq!(
            IniDocument::decode(&utf16_original).encode(),
            utf16_original
        );

        let mut utf8_original = UTF8_BOM.to_vec();
        utf8_original.extend_from_slice("[.ShellClassInfo]\r\nInfoTip=é\r\n".as_bytes());
        assert_eq!(IniDocument::decode(&utf8_original).encode(), utf8_original);

        let ansi_original: Vec<u8> = b"[.ShellClassInfo]\r\nInfoTip=\xE9\xFF\x80\x00\r\n".to_vec();
        assert_eq!(IniDocument::decode(&ansi_original).encode(), ansi_original);

        let odd_length_utf16 = [0xFF, 0xFE, 0x41];
        assert_eq!(
            IniDocument::decode(&odd_length_utf16).encode(),
            [0xFF, 0xFE, 0x41, 0x00]
        );
    }

    #[test]
    fn edits_utf16_documents_in_place() {
        let mut document = IniDocument::decode(&utf16("[.ShellClassInfo]\r\nInfoTip=日本\r\n"));
        document.set_icon(ICON);
        assert_eq!(
            document.encode(),
            utf16("[.ShellClassInfo]\r\nIconResource=.folderhue-0123456789ab.ico,0\r\nInfoTip=日本\r\n")
        );
    }

    #[test]
    fn set_icon_is_idempotent() {
        let mut document = IniDocument::decode(b"[.ShellClassInfo]\r\nInfoTip=x\r\n");
        document.set_icon(ICON);
        let once = document.encode();
        document.set_icon(ICON);
        assert_eq!(document.encode(), once);
    }

    #[test]
    fn remove_icon_only_removes_the_owned_line() {
        let mut document = IniDocument::decode(b"[.ShellClassInfo]\r\nInfoTip=x\r\n[Other]\r\nIconResource=.folderhue-0123456789ab.ico,0\r\n");
        assert!(
            !document.remove_icon(ICON),
            "a line in another section is not ours"
        );

        document.set_icon(ICON);
        assert_eq!(document.owned_icon().as_deref(), Some(ICON));
        assert!(document.remove_icon(ICON));
        assert_eq!(
            document.encode(),
            b"[.ShellClassInfo]\r\nInfoTip=x\r\n[Other]\r\nIconResource=.folderhue-0123456789ab.ico,0\r\n"
        );
        assert_eq!(document.owned_icon(), None);

        let mut foreign =
            IniDocument::decode(b"[.ShellClassInfo]\r\nIconResource=C:\\someone-else.ico,0\r\n");
        assert!(!foreign.remove_icon(ICON));
        assert_eq!(foreign.owned_icon(), None);
    }

    #[test]
    fn has_keys_ignores_comments_headers_and_blanks() {
        assert!(!IniDocument::decode(b"; note\r\n[.ShellClassInfo]\r\n\r\n").has_keys());
        assert!(IniDocument::decode(b"[.ShellClassInfo]\r\nInfoTip=x\r\n").has_keys());
        assert!(!IniDocument::empty().has_keys());
    }

    #[test]
    fn icons_from_before_the_rename_are_still_recognized() {
        let legacy = ".foldrune-0123456789ab.ico";
        assert!(is_owned_icon_name(legacy));
        let document = IniDocument::decode(
            b"[.ShellClassInfo]\r\nIconResource=.foldrune-0123456789ab.ico,0\r\n",
        );
        assert_eq!(document.owned_icon().as_deref(), Some(legacy));
    }

    #[test]
    fn owned_icon_names_are_strict() {
        assert!(is_owned_icon_name(ICON));
        for name in [
            "",
            ".folderhue-.ico",
            ".folderhue-xyz.ico",
            ".folderhue-0123456789AB.ico",
            ".folderhue-0123456789ab.ico.exe",
            "..\\.folderhue-0123456789ab.ico",
            ".folderhue-0123/456789ab.ico",
            "folderhue-0123456789ab.ico",
        ] {
            assert!(!is_owned_icon_name(name), "{name:?}");
        }
    }
}
