use thiserror::Error;

/// Rendering and import failures. Messages never include file contents.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RenderError {
    #[error("unknown folder template")]
    UnknownTemplate,

    #[error("unsupported image size")]
    UnsupportedSize,

    #[error("the recipe uses an icon that is not available")]
    EmblemMissing,

    #[error("choose an icon to use the icon-only style")]
    IconRequired,

    #[error("the file is too large to import")]
    ImportTooLarge,

    #[error("the file is not a supported SVG or PNG image")]
    UnsupportedFormat,

    #[error("the SVG was rejected: {0}")]
    SvgRejected(&'static str),

    #[error("the SVG could not be read")]
    SvgInvalid,

    #[error("the PNG could not be read")]
    PngInvalid,

    #[error("the PNG dimensions are not supported")]
    PngDimensions,

    #[error("the image could not be encoded")]
    Encode,
}

impl RenderError {
    /// Stable machine-readable code for the UI.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::UnknownTemplate => "unknown_template",
            Self::UnsupportedSize => "unsupported_size",
            Self::EmblemMissing => "emblem_missing",
            Self::IconRequired => "icon_required",
            Self::ImportTooLarge => "import_too_large",
            Self::UnsupportedFormat => "unsupported_format",
            Self::SvgRejected(_) => "svg_rejected",
            Self::SvgInvalid => "svg_invalid",
            Self::PngInvalid => "png_invalid",
            Self::PngDimensions => "png_dimensions",
            Self::Encode => "encode_failed",
        }
    }
}
