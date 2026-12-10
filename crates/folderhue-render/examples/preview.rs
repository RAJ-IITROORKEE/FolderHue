//! Development tool: renders sample icons to PNG and ICO files so the output
//! can be looked at.
//!
//!     cargo run -p folderhue-render --example preview -- <output directory>

use std::path::PathBuf;
use std::time::Instant;

use folderhue_core::{EmblemInput, EmblemSource, RecipeInput, StyleRecipe, SCHEMA_VERSION};
use folderhue_render::{render_ico, render_icon_sheet, render_png, Artwork, ICON_ONLY};

/// template, folder color, tab color, collection, icon, icon size (permille)
const SAMPLES: [(&str, &str, &str, &str, &str, u16); 5] = [
    ("classic", "#047857", "#064e3b", "lucide", "star", 420),
    ("sharp", "#1d4ed8", "#1e3a8a", "devicon", "python", 440),
    (
        "pocket",
        "#b45309",
        "#78350f",
        "fluent-emoji",
        "framed-picture",
        440,
    ),
    (ICON_ONLY, "#000000", "#000000", "devicon", "blender", 920),
    (
        ICON_ONLY,
        "#000000",
        "#000000",
        "simple-icons",
        "autocad",
        920,
    ),
];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let output = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .ok_or("usage: preview <output directory>")?,
    );
    std::fs::create_dir_all(&output)?;

    for (template_id, primary, accent, collection, icon, scale) in SAMPLES {
        let found = folderhue_library::find(collection, icon).ok_or("sample icon exists")?;
        let icon_only = template_id == ICON_ONLY;
        let tint = found
            .entry
            .suggested_color
            .filter(|_| icon_only)
            .unwrap_or("#ffffff");
        let recipe = StyleRecipe::try_from(RecipeInput {
            schema_version: SCHEMA_VERSION,
            template_id: template_id.to_owned(),
            primary_color: primary.to_owned(),
            accent_color: accent.to_owned(),
            emblem: Some(EmblemInput {
                source: EmblemSource::Library {
                    collection: collection.to_owned(),
                    name: icon.to_owned(),
                },
                color: tint.to_owned(),
                x: 500,
                y: if icon_only { 500 } else { 610 },
                scale,
            }),
        })?;
        let svg = found.entry.to_svg(found.collection.style, tint);
        let artwork = Artwork::from_svg(svg.as_bytes())?;
        let label = format!("{template_id}-{icon}");

        for size in [256, 48, 16] {
            let started = Instant::now();
            let png = render_png(&recipe, Some(&artwork), size)?;
            println!(
                "{label} {size}px png: {} bytes in {:?}",
                png.len(),
                started.elapsed()
            );
            std::fs::write(output.join(format!("{label}-{size}.png")), png)?;
        }
        let started = Instant::now();
        let ico = render_ico(&recipe, Some(&artwork))?;
        println!(
            "{label} ico: {} bytes in {:?}",
            ico.len(),
            started.elapsed()
        );
        std::fs::write(output.join(format!("{label}.ico")), ico)?;
    }

    for (label, collection, query) in [
        ("all-folder", None, "folder"),
        ("devicon", Some("devicon"), ""),
        ("emoji", Some("fluent-emoji"), ""),
        ("brands-auto", Some("simple-icons"), "auto"),
    ] {
        let page = folderhue_library::search(collection, query, 0, 54);
        let icons = page
            .items
            .iter()
            .map(|icon| {
                let svg = icon.entry.to_svg(icon.collection.style, "#d4d4d8");
                Artwork::from_svg(svg.as_bytes())
            })
            .collect::<Result<Vec<_>, _>>()?;
        let started = Instant::now();
        let sheet = render_icon_sheet(&icons, 80, 6)?;
        println!(
            "sheet {label} ({} icons): {} bytes in {:?}",
            icons.len(),
            sheet.len(),
            started.elapsed()
        );
        std::fs::write(output.join(format!("sheet-{label}.png")), sheet)?;
    }
    Ok(())
}
