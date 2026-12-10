//! Integration tests for the rendering engine: composition, determinism,
//! ICO structure and rejection of hostile imports.

use folderhue_core::{EmblemInput, EmblemSource, RecipeInput, StyleRecipe, SCHEMA_VERSION};
use folderhue_render::{
    limits, render_ico, render_icon_sheet, render_png, Artwork, RenderError, ICON_ONLY, ICO_SIZES,
    TEMPLATE_IDS,
};
use tiny_skia::Pixmap;

const STAR_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2"><path d="M12 2l3 7h7l-5.5 4.5 2 7.5-6.500-4.500-6.500 4.500 2-7.500L2 9h7z"/></svg>"##;

fn recipe(template_id: &str, emblem: Option<EmblemInput>) -> StyleRecipe {
    StyleRecipe::try_from(RecipeInput {
        schema_version: SCHEMA_VERSION,
        template_id: template_id.to_owned(),
        primary_color: "#10b981".to_owned(),
        accent_color: "#047857".to_owned(),
        emblem,
    })
    .expect("test recipe is valid")
}

fn emblem(x: u16, y: u16, scale: u16) -> EmblemInput {
    EmblemInput {
        source: EmblemSource::Library {
            collection: "lucide".to_owned(),
            name: "star".to_owned(),
        },
        color: "#ffffff".to_owned(),
        x,
        y,
        scale,
    }
}

fn white_star() -> Artwork {
    Artwork::from_svg(STAR_SVG.as_bytes()).expect("star icon is valid")
}

fn decode(png: &[u8]) -> Pixmap {
    Pixmap::decode_png(png).expect("renderer output is a valid PNG")
}

fn alpha_at(pixmap: &Pixmap, x: u32, y: u32) -> u8 {
    pixmap.pixel(x, y).expect("pixel in range").alpha()
}

#[test]
fn renders_every_template_with_transparent_corners() {
    for template_id in TEMPLATE_IDS.into_iter().filter(|id| *id != ICON_ONLY) {
        let png = render_png(&recipe(template_id, None), None, 256).expect("template renders");
        let pixmap = decode(&png);
        assert_eq!((pixmap.width(), pixmap.height()), (256, 256));
        assert_eq!(
            alpha_at(&pixmap, 0, 0),
            0,
            "{template_id}: corner must be transparent"
        );
        assert_eq!(
            alpha_at(&pixmap, 128, 160),
            255,
            "{template_id}: body must be opaque"
        );
    }
}

#[test]
fn icon_only_style_draws_just_the_icon_and_requires_one() {
    assert_eq!(
        render_png(&recipe(ICON_ONLY, None), None, 64),
        Err(RenderError::IconRequired)
    );

    let star = white_star();
    let png = render_png(
        &recipe(ICON_ONLY, Some(emblem(500, 500, 900))),
        Some(&star),
        256,
    )
    .expect("renders");
    let pixmap = decode(&png);
    assert_eq!(
        alpha_at(&pixmap, 2, 2),
        0,
        "no folder shape behind the icon"
    );
    let opaque = pixmap
        .pixels()
        .iter()
        .filter(|pixel| pixel.alpha() > 0)
        .count();
    assert!(opaque > 500, "the icon is drawn");
    assert!(opaque < 256 * 256 / 4, "only the outline is drawn");
}

/// Every bundled icon must pass the same checks as an imported SVG, in every
/// collection, so a broken or unsafe icon can never ship.
#[test]
fn every_bundled_icon_is_accepted_and_has_a_size() {
    let mut failures = Vec::new();
    let mut checked = 0;
    for collection in folderhue_library::collections() {
        let count = folderhue_library::icon_count(collection.id).expect("known collection");
        let mut offset = 0;
        while offset < count {
            let page = folderhue_library::search(
                Some(collection.id),
                "",
                offset,
                folderhue_library::MAX_PAGE_SIZE,
            );
            for icon in &page.items {
                let svg = icon.entry.to_svg(collection.style, "#888888");
                match Artwork::from_svg(svg.as_bytes()) {
                    Ok(artwork) if artwork.size().0 > 0.0 && artwork.size().1 > 0.0 => {}
                    Ok(_) => failures.push(format!("{}/{}: empty", collection.id, icon.entry.name)),
                    Err(error) => {
                        failures.push(format!("{}/{}: {error}", collection.id, icon.entry.name));
                    }
                }
                checked += 1;
            }
            offset += page.items.len().max(1);
        }
    }
    assert!(checked > 7000, "checked {checked} icons");
    assert!(
        failures.is_empty(),
        "{} icons rejected:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn rendering_is_deterministic() {
    let with_emblem = recipe("classic", Some(emblem(500, 600, 400)));
    let star = white_star();
    let first = render_png(&with_emblem, Some(&star), 256);
    let second = render_png(&with_emblem, Some(&star), 256);
    assert!(first.is_ok());
    assert_eq!(first, second);
}

#[test]
fn emblem_changes_pixels_where_it_is_placed() {
    let plain = decode(&render_png(&recipe("classic", None), None, 256).expect("renders"));
    let star = white_star();
    let decorated = decode(
        &render_png(
            &recipe("classic", Some(emblem(500, 600, 500))),
            Some(&star),
            256,
        )
        .expect("renders"),
    );
    assert_ne!(plain.data(), decorated.data());

    let moved = decode(
        &render_png(
            &recipe("classic", Some(emblem(250, 700, 200))),
            Some(&star),
            256,
        )
        .expect("renders"),
    );
    assert_ne!(moved.data(), decorated.data());
}

#[test]
fn recipe_with_emblem_requires_artwork() {
    let result = render_png(&recipe("classic", Some(emblem(500, 600, 400))), None, 64);
    assert_eq!(result, Err(RenderError::EmblemMissing));
}

#[test]
fn rejects_unknown_template_and_bad_sizes() {
    assert_eq!(
        render_png(&recipe("missing", None), None, 64),
        Err(RenderError::UnknownTemplate)
    );
    for size in [0, 1, 15, 1025, u32::MAX] {
        assert_eq!(
            render_png(&recipe("classic", None), None, size),
            Err(RenderError::UnsupportedSize),
            "size {size}"
        );
    }
}

#[test]
fn ico_contains_every_size_with_alpha() {
    let star = white_star();
    let bytes = render_ico(&recipe("pocket", Some(emblem(500, 620, 350))), Some(&star))
        .expect("ico encodes");
    let icon_dir = ico::IconDir::read(std::io::Cursor::new(&bytes)).expect("ico parses");
    let sizes: Vec<u32> = icon_dir
        .entries()
        .iter()
        .map(ico::IconDirEntry::width)
        .collect();
    assert_eq!(sizes, ICO_SIZES);
    for entry in icon_dir.entries() {
        let image = entry.decode().expect("entry decodes");
        let rgba = image.rgba_data();
        assert_eq!(
            rgba.get(3),
            Some(&0),
            "{} px: corner must be transparent",
            entry.width()
        );
        assert!(
            rgba.chunks_exact(4).any(|pixel| pixel[3] == 255),
            "{} px: must have opaque pixels",
            entry.width()
        );
    }
    assert_eq!(
        icon_dir.entries().last().map(ico::IconDirEntry::is_png),
        Some(true)
    );
}

#[test]
fn icon_sheet_lays_out_cells() {
    let icons = [white_star(), white_star(), white_star()];
    let sheet = decode(&render_icon_sheet(&icons, 32, 2).expect("sheet renders"));
    assert_eq!((sheet.width(), sheet.height()), (64, 64));
    let cell_has_ink = |column: u32, row: u32| {
        (0..32).any(|y| (0..32).any(|x| alpha_at(&sheet, column * 32 + x, row * 32 + y) > 0))
    };
    assert!(cell_has_ink(0, 0));
    assert!(cell_has_ink(1, 0));
    assert!(cell_has_ink(0, 1));
    assert!(!cell_has_ink(1, 1), "unused cell stays empty");
    assert_eq!(
        render_icon_sheet(&[], 32, 2),
        Err(RenderError::UnsupportedSize)
    );
    assert_eq!(
        render_icon_sheet(&icons, 32, 0),
        Err(RenderError::UnsupportedSize)
    );
}

#[test]
fn accepts_a_plain_svg_import() {
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><defs><linearGradient id="g"><stop offset="0" stop-color="#f00"/><stop offset="1" stop-color="#00f"/></linearGradient></defs><circle cx="5" cy="5" r="4" fill="url(#g)"/></svg>"##;
    let artwork = Artwork::from_import(svg).expect("plain SVG is accepted");
    let png = render_png(
        &recipe("classic", Some(emblem(500, 600, 400))),
        Some(&artwork),
        128,
    );
    assert!(png.is_ok());
}

#[test]
fn rejects_hostile_svg() {
    let cases: [(&str, &str); 12] = [
        (
            "script",
            r#"<svg xmlns="http://www.w3.org/2000/svg"><script>alert(1)</script></svg>"#,
        ),
        (
            "event handler",
            r#"<svg xmlns="http://www.w3.org/2000/svg" onload="alert(1)"><rect width="1" height="1"/></svg>"#,
        ),
        (
            "foreignObject",
            r#"<svg xmlns="http://www.w3.org/2000/svg"><foreignObject><p>x</p></foreignObject></svg>"#,
        ),
        (
            "external image",
            r#"<svg xmlns="http://www.w3.org/2000/svg"><image href="https://example.com/a.png"/></svg>"#,
        ),
        (
            "data image",
            r#"<svg xmlns="http://www.w3.org/2000/svg"><image href="data:image/png;base64,AAAA"/></svg>"#,
        ),
        (
            "external use",
            r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink"><use xlink:href="file:///C:/x.svg#a"/></svg>"#,
        ),
        (
            "css import",
            r#"<svg xmlns="http://www.w3.org/2000/svg"><style>@import url("https://example.com/a.css");</style></svg>"#,
        ),
        (
            "external url",
            r#"<svg xmlns="http://www.w3.org/2000/svg"><rect width="1" height="1" fill="url(https://example.com/#a)"/></svg>"#,
        ),
        (
            "javascript url",
            r#"<svg xmlns="http://www.w3.org/2000/svg"><rect width="1" height="1" style="fill:JavaScript:alert(1)"/></svg>"#,
        ),
        (
            "animation",
            r#"<svg xmlns="http://www.w3.org/2000/svg"><rect width="1" height="1"><animate attributeName="x" to="5"/></rect></svg>"#,
        ),
        (
            "filter",
            r#"<svg xmlns="http://www.w3.org/2000/svg"><filter id="f"><feGaussianBlur stdDeviation="9999"/></filter></svg>"#,
        ),
        (
            "link",
            r#"<svg xmlns="http://www.w3.org/2000/svg"><a href="https://example.com"><rect width="1" height="1"/></a></svg>"#,
        ),
    ];
    for (label, svg) in cases {
        assert!(
            matches!(
                Artwork::from_import(svg.as_bytes()),
                Err(RenderError::SvgRejected(_))
            ),
            "{label} must be rejected"
        );
    }
}

#[test]
fn rejects_entities_and_doctype() {
    let billion_laughs = r#"<?xml version="1.0"?><!DOCTYPE svg [<!ENTITY a "aaaaaaaaaa"><!ENTITY b "&a;&a;&a;&a;&a;&a;&a;&a;">]><svg xmlns="http://www.w3.org/2000/svg"><text>&b;</text></svg>"#;
    assert!(matches!(
        Artwork::from_import(billion_laughs.as_bytes()),
        Err(RenderError::SvgRejected(_))
    ));
}

#[test]
fn rejects_malformed_oversized_and_too_complex_svg() {
    assert!(matches!(
        Artwork::from_import(b"not an image"),
        Err(RenderError::SvgInvalid)
    ));
    assert!(matches!(
        Artwork::from_import(b""),
        Err(RenderError::SvgInvalid)
    ));
    assert!(matches!(
        Artwork::from_import(b"<html><body/></html>"),
        Err(RenderError::UnsupportedFormat)
    ));
    assert!(matches!(
        Artwork::from_import(&[0xff, 0xfe, 0x00]),
        Err(RenderError::SvgInvalid)
    ));

    let padding = " ".repeat(limits::MAX_SVG_BYTES);
    let oversized = format!(r#"<svg xmlns="http://www.w3.org/2000/svg">{padding}</svg>"#);
    assert!(matches!(
        Artwork::from_import(oversized.as_bytes()),
        Err(RenderError::ImportTooLarge)
    ));

    let many_nodes = "<g/>".repeat(limits::MAX_SVG_NODES + 1);
    let complex = format!(r#"<svg xmlns="http://www.w3.org/2000/svg">{many_nodes}</svg>"#);
    assert!(matches!(
        Artwork::from_import(complex.as_bytes()),
        Err(RenderError::SvgRejected(_))
    ));

    let depth = limits::MAX_SVG_DEPTH + 5;
    let nested = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg">{}{}</svg>"#,
        "<g>".repeat(depth),
        "</g>".repeat(depth)
    );
    assert!(matches!(
        Artwork::from_import(nested.as_bytes()),
        Err(RenderError::SvgRejected(_))
    ));

    let too_big = vec![b' '; limits::MAX_IMPORT_BYTES + 1];
    assert!(matches!(
        Artwork::from_import(&too_big),
        Err(RenderError::ImportTooLarge)
    ));
}

#[test]
fn accepts_valid_png_and_rejects_bad_png() {
    let mut source = Pixmap::new(8, 4).expect("pixmap");
    source.fill(tiny_skia::Color::from_rgba8(255, 0, 0, 255));
    let png = source.encode_png().expect("encodes");
    let artwork = Artwork::from_import(&png).expect("valid PNG is accepted");
    assert_eq!(artwork.size(), (8.0, 4.0));
    assert!(render_png(
        &recipe("sharp", Some(emblem(500, 600, 300))),
        Some(&artwork),
        48
    )
    .is_ok());

    let truncated = &png[..20];
    assert!(matches!(
        Artwork::from_import(truncated),
        Err(RenderError::PngInvalid)
    ));

    let mut corrupt = png.clone();
    let last = corrupt.len() - 20;
    corrupt.truncate(last);
    assert!(matches!(
        Artwork::from_import(&corrupt),
        Err(RenderError::PngInvalid)
    ));

    // A header that claims a huge image must be refused before decoding.
    let mut huge = png.clone();
    huge[16..20].copy_from_slice(&100_000u32.to_be_bytes());
    assert!(matches!(
        Artwork::from_import(&huge),
        Err(RenderError::PngDimensions)
    ));

    let mut zero = png;
    zero[20..24].copy_from_slice(&0u32.to_be_bytes());
    assert!(matches!(
        Artwork::from_import(&zero),
        Err(RenderError::PngDimensions)
    ));
}
