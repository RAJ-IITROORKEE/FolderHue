//! Pure FoldRune domain model.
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
pub use recipe::{RecipeInput, StyleRecipe, MAX_TEMPLATE_ID_LEN, SCHEMA_VERSION};
