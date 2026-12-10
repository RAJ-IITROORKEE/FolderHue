use thiserror::Error;

/// Reasons an untrusted recipe is rejected.
///
/// Messages never echo the rejected input, so they are safe to log and show.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RecipeError {
    #[error("unsupported recipe schema version {found}; expected {expected}")]
    UnsupportedSchemaVersion { found: u32, expected: u32 },

    #[error("invalid color; expected #RGB or #RRGGBB")]
    InvalidColor,

    #[error("invalid template id; expected 1-32 lowercase letters, digits or hyphens, starting with a letter")]
    InvalidTemplateId,

    #[error("invalid icon reference")]
    InvalidEmblemSource,

    #[error("icon position or size is out of range")]
    InvalidEmblemPlacement,
}

impl RecipeError {
    /// Stable machine-readable code for the UI.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::UnsupportedSchemaVersion { .. } => "unsupported_schema_version",
            Self::InvalidColor => "invalid_color",
            Self::InvalidTemplateId => "invalid_template_id",
            Self::InvalidEmblemSource => "invalid_emblem_source",
            Self::InvalidEmblemPlacement => "invalid_emblem_placement",
        }
    }
}
