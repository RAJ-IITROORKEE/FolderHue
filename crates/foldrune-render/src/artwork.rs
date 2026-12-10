use foldrune_core::Rgb;
use resvg::tiny_skia::Pixmap;
use resvg::usvg;

use crate::limits::{MAX_IMPORT_BYTES, MAX_RASTER_SIDE, MAX_SVG_DEPTH, MAX_SVG_NODES};
use crate::{sanitize, RenderError};

const PNG_SIGNATURE: &[u8] = &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
/// Signature, IHDR length and type, then width and height.
const PNG_HEADER_LEN: usize = 24;

/// Validated artwork that is safe to draw: a parsed static SVG or a decoded,
/// size-bounded bitmap.
pub enum Artwork {
    Svg(Box<usvg::Tree>),
    Raster(Pixmap),
}

impl Artwork {
    /// Validates imported bytes, detecting PNG by its signature and treating
    /// everything else as SVG.
    pub fn from_import(bytes: &[u8]) -> Result<Self, RenderError> {
        if bytes.len() > MAX_IMPORT_BYTES {
            return Err(RenderError::ImportTooLarge);
        }
        if bytes.starts_with(PNG_SIGNATURE) {
            Self::from_png(bytes)
        } else {
            Self::from_svg(bytes)
        }
    }

    /// Validates and parses an untrusted SVG document.
    pub fn from_svg(bytes: &[u8]) -> Result<Self, RenderError> {
        let document = sanitize::parse_checked(bytes)?;
        let tree = usvg::Tree::from_xmltree(&document, &parser_options(), &offline_resolvers())
            .map_err(|_| RenderError::SvgInvalid)?;
        if count_nodes(tree.root()) > MAX_SVG_NODES {
            return Err(RenderError::SvgRejected("the drawing is too complex"));
        }
        Ok(Self::Svg(Box::new(tree)))
    }

    /// Validates and decodes an untrusted PNG. Dimensions are checked from the
    /// header before any pixel data is decoded.
    pub fn from_png(bytes: &[u8]) -> Result<Self, RenderError> {
        if bytes.len() > MAX_IMPORT_BYTES {
            return Err(RenderError::ImportTooLarge);
        }
        let header = bytes.get(..PNG_HEADER_LEN).ok_or(RenderError::PngInvalid)?;
        if !header.starts_with(PNG_SIGNATURE) {
            return Err(RenderError::PngInvalid);
        }
        let width = read_u32_be(header, 16).ok_or(RenderError::PngInvalid)?;
        let height = read_u32_be(header, 20).ok_or(RenderError::PngInvalid)?;
        let side_range = 1..=MAX_RASTER_SIDE;
        if !side_range.contains(&width) || !side_range.contains(&height) {
            return Err(RenderError::PngDimensions);
        }
        let pixmap = Pixmap::decode_png(bytes).map_err(|_| RenderError::PngInvalid)?;
        Ok(Self::Raster(pixmap))
    }

    /// Builds a single-color stroke icon from a library icon body drawn on a
    /// 24x24 grid (the Lucide and Tabler convention). The body goes through the
    /// same checks as imported SVG.
    pub fn from_stroke_icon(body: &str, color: Rgb) -> Result<Self, RenderError> {
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" color="{color}" fill="none" stroke="{color}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">{body}</svg>"#
        );
        Self::from_svg(svg.as_bytes())
    }

    /// Width and height in the artwork's own units.
    #[must_use]
    pub fn size(&self) -> (f32, f32) {
        match self {
            Self::Svg(tree) => (tree.size().width(), tree.size().height()),
            Self::Raster(pixmap) => (pixmap.width() as f32, pixmap.height() as f32),
        }
    }
}

/// Parser options: no resource directory and a bounded nesting depth.
pub(crate) fn parser_options() -> usvg::Options {
    usvg::Options {
        resources_dir: None,
        max_depth: u32::try_from(MAX_SVG_DEPTH).unwrap_or(u32::MAX),
        ..usvg::Options::default()
    }
}

/// Resolvers that can never touch the file system or the network: every
/// image reference resolves to nothing.
pub(crate) fn offline_resolvers() -> usvg::Resolvers<'static> {
    usvg::Resolvers {
        image_href: usvg::ImageHrefResolver {
            resolve_data: Box::new(|_, _, _, _| None),
            resolve_string: Box::new(|_, _, _| None),
        },
    }
}

fn count_nodes(group: &usvg::Group) -> usize {
    group
        .children()
        .iter()
        .map(|node| match node {
            usvg::Node::Group(child) => 1 + count_nodes(child),
            _ => 1,
        })
        .sum()
}

fn read_u32_be(bytes: &[u8], offset: usize) -> Option<u32> {
    let slice = bytes.get(offset..offset + 4)?;
    let array: [u8; 4] = slice.try_into().ok()?;
    Some(u32::from_be_bytes(array))
}
