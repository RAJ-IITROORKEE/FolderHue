//! Original FolderHue folder silhouettes, drawn on a 256x256 canvas.
//!
//! Each template is generated as SVG text from validated colors only, so the
//! output is trusted input for the renderer.

use folderhue_core::Rgb;

/// Side of the design canvas all templates are drawn on.
pub(crate) const CANVAS: f32 = 256.0;

/// Template that draws no folder at all: the icon alone represents the folder.
pub const ICON_ONLY: &str = "none";

/// Identifiers of the built-in templates, in display order.
pub const TEMPLATE_IDS: [&str; 4] = ["classic", "sharp", "pocket", ICON_ONLY];

/// Returns the SVG for a template, or `None` for an unknown identifier.
pub(crate) fn svg(template_id: &str, primary: Rgb, accent: Rgb) -> Option<String> {
    let light = mix(primary, WHITE, 180);
    let shade = mix(primary, BLACK, 140);
    let body = match template_id {
        "classic" => format!(
            r#"<path d="M24 72a16 16 0 0 1 16-16h56a16 16 0 0 1 11.3 4.7L122 76h94a16 16 0 0 1 16 16v24H24z" fill="{accent}"/>
<rect x="24" y="92" width="208" height="124" rx="16" fill="url(#front)"/>
<rect x="24" y="200" width="208" height="16" rx="8" fill="{shade}" opacity="0.25"/>"#
        ),
        "sharp" => format!(
            r#"<path d="M20 60h80l20 20h116v40H20z" fill="{accent}"/>
<path d="M20 96h216v112a8 8 0 0 1-8 8H28a8 8 0 0 1-8-8z" fill="url(#front)"/>
<path d="M20 96h216v10H20z" fill="{light}" opacity="0.45"/>"#
        ),
        "pocket" => format!(
            r#"<path d="M24 68a14 14 0 0 1 14-14h62l18 18h100a14 14 0 0 1 14 14v116a14 14 0 0 1-14 14H38a14 14 0 0 1-14-14z" fill="{accent}"/>
<rect x="44" y="84" width="168" height="80" rx="6" fill="{paper}"/>
<path d="M24 132a14 14 0 0 1 14-14h50a14 14 0 0 0 9.9-4.1l7.8-7.8a14 14 0 0 1 9.9-4.1h102.4a14 14 0 0 1 14 14v86a14 14 0 0 1-14 14H38a14 14 0 0 1-14-14z" fill="url(#front)"/>"#,
            paper = mix(WHITE, accent, 60),
        ),
        ICON_ONLY => String::new(),
        _ => return None,
    };
    Some(format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" width="256" height="256">
<defs><linearGradient id="front" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{light}"/><stop offset="1" stop-color="{primary}"/></linearGradient></defs>
{body}
</svg>"#
    ))
}

const WHITE: Rgb = Rgb {
    r: 255,
    g: 255,
    b: 255,
};
const BLACK: Rgb = Rgb { r: 0, g: 0, b: 0 };

/// Blends `amount` thousandths of `other` into `base`.
fn mix(base: Rgb, other: Rgb, amount: u32) -> Rgb {
    let channel = |from: u8, to: u8| {
        let blended = (u32::from(from) * (1000 - amount) + u32::from(to) * amount + 500) / 1000;
        u8::try_from(blended).unwrap_or(u8::MAX)
    };
    Rgb {
        r: channel(base.r, other.r),
        g: channel(base.g, other.g),
        b: channel(base.b, other.b),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GREEN: Rgb = Rgb {
        r: 16,
        g: 185,
        b: 129,
    };

    #[test]
    fn every_listed_template_exists() {
        for template_id in TEMPLATE_IDS {
            assert!(svg(template_id, GREEN, BLACK).is_some(), "{template_id}");
        }
    }

    #[test]
    fn unknown_template_is_none() {
        assert!(svg("missing", GREEN, BLACK).is_none());
        assert!(svg("", GREEN, BLACK).is_none());
    }

    #[test]
    fn mix_reaches_both_ends() {
        assert_eq!(mix(GREEN, WHITE, 0), GREEN);
        assert_eq!(mix(GREEN, WHITE, 1000), WHITE);
    }
}
