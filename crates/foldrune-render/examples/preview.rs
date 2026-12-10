//! Development tool: renders sample icons to PNG and ICO files so the output
//! can be looked at.
//!
//!     cargo run -p foldrune-render --example preview -- <output directory>

use std::path::PathBuf;
use std::time::Instant;

use foldrune_core::{EmblemInput, EmblemSource, RecipeInput, StyleRecipe, SCHEMA_VERSION};
use foldrune_render::{render_ico, render_icon_sheet, render_png, Artwork, TEMPLATE_IDS};

const SAMPLES: [(&str, &str, &str, &str); 3] = [
    ("classic", "#10b981", "#047857", "star"),
    ("sharp", "#3b82f6", "#1d4ed8", "code"),
    ("pocket", "#f59e0b", "#b45309", "music"),
];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let output = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .ok_or("usage: preview <output directory>")?,
    );
    std::fs::create_dir_all(&output)?;

    for (template_id, primary, accent, icon) in SAMPLES {
        let recipe = StyleRecipe::try_from(RecipeInput {
            schema_version: SCHEMA_VERSION,
            template_id: template_id.to_owned(),
            primary_color: primary.to_owned(),
            accent_color: accent.to_owned(),
            emblem: Some(EmblemInput {
                source: EmblemSource::Library {
                    collection: foldrune_library::LUCIDE.to_owned(),
                    name: icon.to_owned(),
                },
                color: "#ffffff".to_owned(),
                x: 500,
                y: 610,
                scale: 420,
            }),
        })?;
        let emblem = recipe.emblem().ok_or("sample has an emblem")?;
        let entry =
            foldrune_library::find(foldrune_library::LUCIDE, icon).ok_or("sample icon exists")?;
        let artwork = Artwork::from_stroke_icon(entry.body, emblem.color())?;

        for size in [256, 48, 16] {
            let started = Instant::now();
            let png = render_png(&recipe, Some(&artwork), size)?;
            println!(
                "{template_id} {size}px png: {} bytes in {:?}",
                png.len(),
                started.elapsed()
            );
            std::fs::write(output.join(format!("{template_id}-{size}.png")), png)?;
        }
        let started = Instant::now();
        let ico = render_ico(&recipe, Some(&artwork))?;
        println!(
            "{template_id} ico: {} bytes in {:?}",
            ico.len(),
            started.elapsed()
        );
        std::fs::write(output.join(format!("{template_id}.ico")), ico)?;
    }
    assert_eq!(TEMPLATE_IDS.len(), SAMPLES.len());

    let color = foldrune_core::Rgb::parse_hex("#30363d")?;
    let page = foldrune_library::search("", 0, 54);
    let icons = page
        .items
        .iter()
        .map(|entry| Artwork::from_stroke_icon(entry.body, color))
        .collect::<Result<Vec<_>, _>>()?;
    let started = Instant::now();
    let sheet = render_icon_sheet(&icons, 80, 6)?;
    println!(
        "icon sheet (54 icons): {} bytes in {:?}",
        sheet.len(),
        started.elapsed()
    );
    std::fs::write(output.join("sheet.png"), sheet)?;
    Ok(())
}
