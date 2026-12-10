//! FolderHue rendering engine.
//!
//! Pure CPU work with no file or network access: callers hand in bytes and get
//! pixels back. Imported artwork is untrusted and goes through [`Artwork`],
//! which enforces the limits in [`limits`] before anything is rendered.

#![forbid(unsafe_code)]

mod artwork;
mod compose;
mod error;
mod sanitize;
mod templates;

pub use artwork::Artwork;
pub use compose::{
    render_ico, render_icon_sheet, render_png, ICO_SIZES, MAX_RENDER_SIZE, MIN_RENDER_SIZE,
};
pub use error::RenderError;
pub use templates::{ICON_ONLY, TEMPLATE_IDS};

/// Hard limits for untrusted input (DESIGN.md, "Untrusted SVG").
pub mod limits {
    /// Largest accepted SVG document.
    pub const MAX_SVG_BYTES: usize = 256 * 1024;
    /// Largest accepted import of any kind.
    pub const MAX_IMPORT_BYTES: usize = 2 * 1024 * 1024;
    /// Largest accepted raster side, in pixels.
    pub const MAX_RASTER_SIDE: u32 = 4096;
    /// Largest accepted number of XML nodes or rendered nodes in an SVG.
    pub const MAX_SVG_NODES: usize = 10_000;
    /// Deepest accepted element nesting in an SVG.
    pub const MAX_SVG_DEPTH: usize = 64;
}
