//! Pure FolderHue domain model.
//!
//! This crate performs no I/O and knows nothing about Tauri or Windows.
//! Everything arriving from the UI or from files is treated as untrusted and
//! must pass through the validating constructors here.

#![forbid(unsafe_code)]

mod color;
mod error;
mod recipe;

pub use color::Rgb;
pub use error::RecipeError;
pub use recipe::{
    Emblem, EmblemInput, EmblemSource, RecipeInput, StyleRecipe, EMBLEM_SCALE_MIN,
    MAX_ICON_NAME_LEN, MAX_TEMPLATE_ID_LEN, PERMILLE_MAX, SCHEMA_VERSION,
};
