//! Structural checks on untrusted SVG before it is handed to the renderer.
//!
//! The renderer never executes scripts and is configured never to load
//! external resources, so these checks are defense in depth plus resource
//! bounds: only static, self-contained drawings are accepted.

use resvg::usvg::roxmltree;

use crate::limits::{MAX_SVG_BYTES, MAX_SVG_DEPTH, MAX_SVG_NODES};
use crate::RenderError;

/// Elements that are never accepted in imported artwork.
const DENIED_ELEMENTS: &[&str] = &[
    "script",
    "foreignobject",
    "image",
    "feimage",
    "filter",
    "animate",
    "animatetransform",
    "animatemotion",
    "animatecolor",
    "set",
    "a",
    "iframe",
    "object",
    "embed",
    "audio",
    "video",
    "canvas",
];

/// Parses and checks an SVG document. DTDs (and with them entity
/// declarations) are refused by the XML parser itself.
pub(crate) fn parse_checked(bytes: &[u8]) -> Result<roxmltree::Document<'_>, RenderError> {
    if bytes.len() > MAX_SVG_BYTES {
        return Err(RenderError::ImportTooLarge);
    }
    let text = std::str::from_utf8(bytes).map_err(|_| RenderError::SvgInvalid)?;
    let options = roxmltree::ParsingOptions {
        allow_dtd: false,
        nodes_limit: u32::try_from(MAX_SVG_NODES).unwrap_or(u32::MAX),
        ..roxmltree::ParsingOptions::default()
    };
    let document =
        roxmltree::Document::parse_with_options(text, options).map_err(|error| match error {
            roxmltree::Error::DtdDetected => {
                RenderError::SvgRejected("document type declarations are not allowed")
            }
            roxmltree::Error::NodesLimitReached => {
                RenderError::SvgRejected("the drawing is too complex")
            }
            _ => RenderError::SvgInvalid,
        })?;

    if !document
        .root_element()
        .tag_name()
        .name()
        .eq_ignore_ascii_case("svg")
    {
        return Err(RenderError::UnsupportedFormat);
    }
    for node in document.descendants() {
        if node.is_element() {
            check_element(node)?;
        } else if node.is_text() {
            check_css(node.text().unwrap_or_default())?;
        }
    }
    Ok(document)
}

fn check_element(node: roxmltree::Node<'_, '_>) -> Result<(), RenderError> {
    if node.ancestors().count() > MAX_SVG_DEPTH {
        return Err(RenderError::SvgRejected("the drawing is nested too deeply"));
    }
    let name = node.tag_name().name().to_ascii_lowercase();
    if DENIED_ELEMENTS.contains(&name.as_str()) {
        return Err(RenderError::SvgRejected(
            "scripts, embedded content, filters and animation are not allowed",
        ));
    }
    for attribute in node.attributes() {
        let attribute_name = attribute.name().to_ascii_lowercase();
        let value = attribute.value();
        if attribute_name.starts_with("on") {
            return Err(RenderError::SvgRejected("event handlers are not allowed"));
        }
        if attribute_name == "href" && !value.trim_start().starts_with('#') {
            return Err(RenderError::SvgRejected(
                "external references are not allowed",
            ));
        }
        check_css(value)?;
    }
    Ok(())
}

/// Rejects CSS or attribute text that could point outside the document.
fn check_css(text: &str) -> Result<(), RenderError> {
    let lowercase = text.to_ascii_lowercase();
    if lowercase.contains("javascript:") || lowercase.contains("@import") {
        return Err(RenderError::SvgRejected(
            "external references are not allowed",
        ));
    }
    let mut remainder = lowercase.as_str();
    while let Some(position) = remainder.find("url(") {
        let target =
            remainder[position + 4..].trim_start_matches([' ', '\t', '\n', '\r', '"', '\'']);
        if !target.starts_with('#') {
            return Err(RenderError::SvgRejected(
                "external references are not allowed",
            ));
        }
        remainder = &remainder[position + 4..];
    }
    Ok(())
}
