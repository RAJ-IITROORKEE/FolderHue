use folderhue_core::{Emblem, StyleRecipe, PERMILLE_MAX};
use resvg::tiny_skia::{FilterQuality, Pixmap, PixmapPaint, Transform};
use resvg::usvg;

use crate::artwork::{offline_resolvers, parser_options};
use crate::templates::{self, CANVAS};
use crate::{Artwork, RenderError};

/// Smallest image side this crate renders.
pub const MIN_RENDER_SIZE: u32 = 16;
/// Largest image side this crate renders.
pub const MAX_RENDER_SIZE: u32 = 1024;

/// Sizes stored in a FolderHue `.ico`, smallest first.
pub const ICO_SIZES: [u32; 7] = [16, 24, 32, 48, 64, 128, 256];

/// Largest icon sheet: 12 columns by 20 rows.
const MAX_SHEET_ICONS: usize = 240;
/// Share of a sheet cell left empty around each icon, per side.
const SHEET_PADDING: f32 = 0.14;

/// Renders a recipe to a square PNG with transparent background.
///
/// `emblem_art` must be the artwork the recipe's emblem refers to; it is
/// required exactly when the recipe has an emblem.
pub fn render_png(
    recipe: &StyleRecipe,
    emblem_art: Option<&Artwork>,
    size: u32,
) -> Result<Vec<u8>, RenderError> {
    render_pixmap(recipe, emblem_art, size)?
        .encode_png()
        .map_err(|_| RenderError::Encode)
}

/// Renders a recipe at every size in [`ICO_SIZES`] and encodes a Windows
/// icon. Each size is rasterized from the vector source, not downscaled.
/// Sizes below 256 px are stored as bitmaps and 256 px as PNG, the layout
/// Windows itself uses.
pub fn render_ico(
    recipe: &StyleRecipe,
    emblem_art: Option<&Artwork>,
) -> Result<Vec<u8>, RenderError> {
    let mut icon_dir = ico::IconDir::new(ico::ResourceType::Icon);
    for size in ICO_SIZES {
        let pixmap = render_pixmap(recipe, emblem_art, size)?;
        let image = ico::IconImage::from_rgba_data(size, size, straight_rgba(&pixmap));
        let entry = if size < 256 {
            ico::IconDirEntry::encode_as_bmp(&image)
        } else {
            ico::IconDirEntry::encode_as_png(&image)
        }
        .map_err(|_| RenderError::Encode)?;
        icon_dir.add_entry(entry);
    }
    let mut bytes = Vec::new();
    icon_dir
        .write(&mut bytes)
        .map_err(|_| RenderError::Encode)?;
    Ok(bytes)
}

/// Renders artwork into a grid of square cells, row by row, and returns one
/// PNG. Used for icon-picker thumbnails so a page needs a single image.
pub fn render_icon_sheet(
    icons: &[Artwork],
    cell: u32,
    columns: u32,
) -> Result<Vec<u8>, RenderError> {
    let cell_in_range = (MIN_RENDER_SIZE..=128).contains(&cell);
    if !cell_in_range || columns == 0 || icons.is_empty() || icons.len() > MAX_SHEET_ICONS {
        return Err(RenderError::UnsupportedSize);
    }
    let count = u32::try_from(icons.len()).map_err(|_| RenderError::UnsupportedSize)?;
    let rows = count.div_ceil(columns);
    let mut sheet = Pixmap::new(columns * cell, rows * cell).ok_or(RenderError::UnsupportedSize)?;
    let cell_side = cell as f32;
    for (index, artwork) in (0u32..).zip(icons) {
        let center_x = ((index % columns) as f32 + 0.5) * cell_side;
        let center_y = ((index / columns) as f32 + 0.5) * cell_side;
        let side = cell_side * (1.0 - 2.0 * SHEET_PADDING);
        draw_fitted(&mut sheet, artwork, center_x, center_y, side);
    }
    sheet.encode_png().map_err(|_| RenderError::Encode)
}

fn render_pixmap(
    recipe: &StyleRecipe,
    emblem_art: Option<&Artwork>,
    size: u32,
) -> Result<Pixmap, RenderError> {
    if !(MIN_RENDER_SIZE..=MAX_RENDER_SIZE).contains(&size) {
        return Err(RenderError::UnsupportedSize);
    }
    let template_svg = templates::svg(
        recipe.template_id(),
        recipe.primary_color(),
        recipe.accent_color(),
    )
    .ok_or(RenderError::UnknownTemplate)?;
    let template = usvg::Tree::from_str(&template_svg, &parser_options(), &offline_resolvers())
        .map_err(|_| RenderError::SvgInvalid)?;

    let mut pixmap = Pixmap::new(size, size).ok_or(RenderError::UnsupportedSize)?;
    let scale = size as f32 / CANVAS;
    resvg::render(
        &template,
        Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );

    match recipe.emblem() {
        Some(emblem) => {
            let artwork = emblem_art.ok_or(RenderError::EmblemMissing)?;
            draw_emblem(&mut pixmap, emblem, artwork);
        }
        // Without a folder shape there would be nothing to see.
        None if recipe.template_id() == templates::ICON_ONLY => {
            return Err(RenderError::IconRequired)
        }
        None => {}
    }
    Ok(pixmap)
}

fn draw_emblem(pixmap: &mut Pixmap, emblem: &Emblem, artwork: &Artwork) {
    let canvas_side = pixmap.width() as f32;
    let fraction = |permille: u16| f32::from(permille) / f32::from(PERMILLE_MAX);
    draw_fitted(
        pixmap,
        artwork,
        canvas_side * fraction(emblem.x()),
        canvas_side * fraction(emblem.y()),
        canvas_side * fraction(emblem.scale()),
    );
}

/// Draws artwork centered on a point, scaled so its longest side is `side`.
fn draw_fitted(pixmap: &mut Pixmap, artwork: &Artwork, center_x: f32, center_y: f32, side: f32) {
    let (width, height) = artwork.size();
    let longest = width.max(height);
    if !(longest.is_finite() && longest > 0.0) {
        return;
    }
    let factor = side / longest;
    let transform = Transform::from_scale(factor, factor).post_translate(
        center_x - width * factor / 2.0,
        center_y - height * factor / 2.0,
    );
    match artwork {
        Artwork::Svg(tree) => resvg::render(tree, transform, &mut pixmap.as_mut()),
        Artwork::Raster(source) => {
            let paint = PixmapPaint {
                quality: FilterQuality::Bilinear,
                ..PixmapPaint::default()
            };
            pixmap.draw_pixmap(0, 0, source.as_ref(), &paint, transform, None);
        }
    }
}

/// Converts premultiplied pixels to the straight RGBA the ICO encoder expects.
fn straight_rgba(pixmap: &Pixmap) -> Vec<u8> {
    let mut rgba = Vec::with_capacity(pixmap.pixels().len() * 4);
    for pixel in pixmap.pixels() {
        let color = pixel.demultiply();
        rgba.extend_from_slice(&[color.red(), color.green(), color.blue(), color.alpha()]);
    }
    rgba
}
