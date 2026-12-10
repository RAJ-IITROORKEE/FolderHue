use thiserror::Error;

/// Failures of the platform layer. Messages are safe to show and never
/// include file contents.
#[derive(Debug, Error)]
pub enum PlatformError {
    #[error("this folder cannot be customized: {0}")]
    FolderRejected(&'static str),

    #[error("the folder's desktop.ini is not a regular file or is too large")]
    UnsupportedIni,

    #[error("a different file already uses the icon name FolderHue needs")]
    IconCollision,

    #[error("the folder could not be changed: {0}")]
    Io(#[from] std::io::Error),

    #[error("FolderHue's undo record for this folder could not be read")]
    JournalCorrupt,
}

impl PlatformError {
    /// Stable machine-readable code for the UI.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::FolderRejected(_) => "folder_rejected",
            Self::UnsupportedIni => "unsupported_ini",
            Self::IconCollision => "icon_collision",
            Self::Io(_) => "io_error",
            Self::JournalCorrupt => "journal_corrupt",
        }
    }
}
