//! FolderHue platform layer.
//!
//! - [`ini`]: byte-preserving `desktop.ini` editing (pure, platform independent).
//! - [`journal`]: records of what FolderHue changed, so it can be undone.
//! - [`windows`]: the Windows adapter that applies and removes folder icons.
//!
//! Only the Windows adapter contains `unsafe` (three documented Win32 calls).

mod error;
pub mod ini;
pub mod journal;
#[cfg(windows)]
pub mod windows;

pub use error::PlatformError;

/// Prefix of every file FolderHue creates inside a customized folder.
pub const OWNED_PREFIX: &str = ".folderhue-";

/// Prefix used before the product was renamed from FoldRune (versions up to
/// 0.2.0). Still recognized so those icons can be replaced and undone.
pub const LEGACY_OWNED_PREFIX: &str = ".foldrune-";

/// 64-bit FNV-1a, as 16 hex digits. Used to name icon files and to detect
/// whether a file still has the content FolderHue wrote. It is a change
/// detector, not a security boundary.
#[must_use]
pub fn content_hash(bytes: &[u8]) -> String {
    const OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;
    let hash = bytes.iter().fold(OFFSET_BASIS, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(PRIME)
    });
    format!("{hash:016x}")
}

#[cfg(test)]
mod tests {
    use super::content_hash;

    #[test]
    fn content_hash_matches_fnv1a_reference_values() {
        assert_eq!(content_hash(b""), "cbf29ce484222325");
        assert_eq!(content_hash(b"a"), "af63dc4c8601ec8c");
        assert_ne!(content_hash(b"ab"), content_hash(b"ba"));
    }
}
