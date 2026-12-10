use serde::{Deserialize, Serialize};

use crate::{RecipeError, Rgb};

/// The only recipe schema version this build reads or writes.
pub const SCHEMA_VERSION: u32 = 1;

/// Upper bound on template identifiers, in bytes.
pub const MAX_TEMPLATE_ID_LEN: usize = 32;

/// Upper bound on icon collection and icon names, in bytes.
pub const MAX_ICON_NAME_LEN: usize = 64;

/// Positions and sizes are integers in thousandths of the canvas side, so
/// recipes compare and hash exactly.
pub const PERMILLE_MAX: u16 = 1000;

/// Smallest allowed emblem size, in thousandths of the canvas side.
pub const EMBLEM_SCALE_MIN: u16 = 100;

/// Untrusted recipe as received from the UI or a recipe file.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RecipeInput {
    pub schema_version: u32,
    pub template_id: String,
    pub primary_color: String,
    pub accent_color: String,
    #[serde(default)]
    pub emblem: Option<EmblemInput>,
}

/// Untrusted emblem placement.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EmblemInput {
    pub source: EmblemSource,
    pub color: String,
    pub x: u16,
    pub y: u16,
    pub scale: u16,
}

/// Where an emblem's artwork comes from.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum EmblemSource {
    /// An icon from a bundled, license-verified collection.
    Library { collection: String, name: String },
    /// Artwork the user imported in this session, referenced by an opaque id.
    Custom { id: u32 },
}

/// A validated emblem: artwork reference, tint and placement.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Emblem {
    source: EmblemSource,
    color: Rgb,
    x: u16,
    y: u16,
    scale: u16,
}

impl Emblem {
    #[must_use]
    pub fn source(&self) -> &EmblemSource {
        &self.source
    }

    /// Tint for library icons. Imported artwork keeps its own colors.
    #[must_use]
    pub fn color(&self) -> Rgb {
        self.color
    }

    /// Horizontal center in thousandths of the canvas width.
    #[must_use]
    pub fn x(&self) -> u16 {
        self.x
    }

    /// Vertical center in thousandths of the canvas height.
    #[must_use]
    pub fn y(&self) -> u16 {
        self.y
    }

    /// Longest side in thousandths of the canvas side.
    #[must_use]
    pub fn scale(&self) -> u16 {
        self.scale
    }
}

impl TryFrom<EmblemInput> for Emblem {
    type Error = RecipeError;

    fn try_from(input: EmblemInput) -> Result<Self, Self::Error> {
        if let EmblemSource::Library { collection, name } = &input.source {
            if !is_valid_slug(collection, MAX_ICON_NAME_LEN) || !is_valid_icon_name(name) {
                return Err(RecipeError::InvalidEmblemSource);
            }
        }
        let position_in_range = input.x <= PERMILLE_MAX && input.y <= PERMILLE_MAX;
        let scale_in_range = (EMBLEM_SCALE_MIN..=PERMILLE_MAX).contains(&input.scale);
        if !position_in_range || !scale_in_range {
            return Err(RecipeError::InvalidEmblemPlacement);
        }
        Ok(Self {
            source: input.source,
            color: Rgb::parse_hex(&input.color)?,
            x: input.x,
            y: input.y,
            scale: input.scale,
        })
    }
}

/// A validated, normalized recipe. It can only be built through `TryFrom<RecipeInput>`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StyleRecipe {
    schema_version: u32,
    template_id: String,
    primary_color: Rgb,
    accent_color: Rgb,
    emblem: Option<Emblem>,
}

impl StyleRecipe {
    #[must_use]
    pub fn template_id(&self) -> &str {
        &self.template_id
    }

    #[must_use]
    pub fn primary_color(&self) -> Rgb {
        self.primary_color
    }

    #[must_use]
    pub fn accent_color(&self) -> Rgb {
        self.accent_color
    }

    #[must_use]
    pub fn emblem(&self) -> Option<&Emblem> {
        self.emblem.as_ref()
    }
}

impl TryFrom<RecipeInput> for StyleRecipe {
    type Error = RecipeError;

    fn try_from(input: RecipeInput) -> Result<Self, Self::Error> {
        if input.schema_version != SCHEMA_VERSION {
            return Err(RecipeError::UnsupportedSchemaVersion {
                found: input.schema_version,
                expected: SCHEMA_VERSION,
            });
        }
        if !is_valid_slug(&input.template_id, MAX_TEMPLATE_ID_LEN) {
            return Err(RecipeError::InvalidTemplateId);
        }
        Ok(Self {
            schema_version: SCHEMA_VERSION,
            template_id: input.template_id,
            primary_color: Rgb::parse_hex(&input.primary_color)?,
            accent_color: Rgb::parse_hex(&input.accent_color)?,
            emblem: input.emblem.map(Emblem::try_from).transpose()?,
        })
    }
}

/// Lowercase ASCII letters, digits, hyphens and underscores, starting with a
/// letter or digit (brand names such as `1password` start with a digit).
fn is_valid_icon_name(candidate: &str) -> bool {
    let bytes = candidate.as_bytes();
    let starts_alphanumeric = bytes
        .first()
        .is_some_and(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit());
    let allowed_characters = bytes.iter().all(|byte| {
        byte.is_ascii_lowercase() || byte.is_ascii_digit() || *byte == b'-' || *byte == b'_'
    });
    starts_alphanumeric && allowed_characters && bytes.len() <= MAX_ICON_NAME_LEN
}

/// Lowercase ASCII letters, digits and hyphens, starting with a letter.
fn is_valid_slug(candidate: &str, max_len: usize) -> bool {
    let bytes = candidate.as_bytes();
    let starts_with_letter = bytes.first().is_some_and(u8::is_ascii_lowercase);
    let allowed_characters = bytes
        .iter()
        .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || *byte == b'-');
    starts_with_letter && allowed_characters && bytes.len() <= max_len
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_input() -> RecipeInput {
        RecipeInput {
            schema_version: SCHEMA_VERSION,
            template_id: "classic".to_owned(),
            primary_color: "#10B981".to_owned(),
            accent_color: "#047".to_owned(),
            emblem: None,
        }
    }

    fn valid_emblem() -> EmblemInput {
        EmblemInput {
            source: EmblemSource::Library {
                collection: "lucide".to_owned(),
                name: "star".to_owned(),
            },
            color: "#FFF".to_owned(),
            x: 500,
            y: 600,
            scale: 400,
        }
    }

    #[test]
    fn normalizes_valid_input() {
        let recipe = StyleRecipe::try_from(valid_input());
        let colors = recipe.as_ref().map(|recipe| {
            (
                recipe.primary_color().to_string(),
                recipe.accent_color().to_string(),
            )
        });
        assert_eq!(colors, Ok(("#10b981".to_owned(), "#004477".to_owned())));
        assert_eq!(recipe.as_ref().map(StyleRecipe::template_id), Ok("classic"));
    }

    #[test]
    fn rejects_unknown_schema_version() {
        let input = RecipeInput {
            schema_version: 2,
            ..valid_input()
        };
        assert_eq!(
            StyleRecipe::try_from(input),
            Err(RecipeError::UnsupportedSchemaVersion {
                found: 2,
                expected: SCHEMA_VERSION
            })
        );
    }

    #[test]
    fn rejects_invalid_template_ids() {
        let too_long = "a".repeat(MAX_TEMPLATE_ID_LEN + 1);
        let invalid_ids = [
            "",
            "Classic",
            "1classic",
            "-classic",
            "../classic",
            "classic folder",
            "classic.svg",
            "clássic",
            too_long.as_str(),
        ];
        for template_id in invalid_ids {
            let input = RecipeInput {
                template_id: template_id.to_owned(),
                ..valid_input()
            };
            assert_eq!(
                StyleRecipe::try_from(input),
                Err(RecipeError::InvalidTemplateId),
                "template id {template_id:?} must be rejected"
            );
        }
    }

    #[test]
    fn accepts_template_id_at_length_limit() {
        let input = RecipeInput {
            template_id: "a".repeat(MAX_TEMPLATE_ID_LEN),
            ..valid_input()
        };
        assert!(StyleRecipe::try_from(input).is_ok());
    }

    #[test]
    fn rejects_invalid_colors_in_either_slot() {
        let bad_primary = RecipeInput {
            primary_color: "red".to_owned(),
            ..valid_input()
        };
        let bad_accent = RecipeInput {
            accent_color: "#12345".to_owned(),
            ..valid_input()
        };
        assert_eq!(
            StyleRecipe::try_from(bad_primary),
            Err(RecipeError::InvalidColor)
        );
        assert_eq!(
            StyleRecipe::try_from(bad_accent),
            Err(RecipeError::InvalidColor)
        );
    }

    #[test]
    fn accepts_and_normalizes_emblem() {
        let input = RecipeInput {
            emblem: Some(valid_emblem()),
            ..valid_input()
        };
        let recipe = StyleRecipe::try_from(input).ok();
        let emblem = recipe.as_ref().and_then(StyleRecipe::emblem);
        assert_eq!(
            emblem.map(|emblem| emblem.color().to_string()).as_deref(),
            Some("#ffffff")
        );
        assert_eq!(
            emblem.map(|emblem| (emblem.x(), emblem.y(), emblem.scale())),
            Some((500, 600, 400))
        );
    }

    #[test]
    fn rejects_emblem_placement_out_of_range() {
        let out_of_range = [
            (1001, 500, 400),
            (500, 1001, 400),
            (500, 500, 99),
            (500, 500, 1001),
            (u16::MAX, u16::MAX, u16::MAX),
        ];
        for (x, y, scale) in out_of_range {
            let input = RecipeInput {
                emblem: Some(EmblemInput {
                    x,
                    y,
                    scale,
                    ..valid_emblem()
                }),
                ..valid_input()
            };
            assert_eq!(
                StyleRecipe::try_from(input),
                Err(RecipeError::InvalidEmblemPlacement),
                "placement ({x}, {y}, {scale}) must be rejected"
            );
        }
    }

    #[test]
    fn rejects_invalid_library_references() {
        let too_long = "a".repeat(MAX_ICON_NAME_LEN + 1);
        let invalid_names = [
            "",
            "Star",
            "../star",
            "star.svg",
            "a b",
            "-star",
            "_star",
            too_long.as_str(),
        ];
        for name in invalid_names {
            let input = RecipeInput {
                emblem: Some(EmblemInput {
                    source: EmblemSource::Library {
                        collection: "lucide".to_owned(),
                        name: name.to_owned(),
                    },
                    ..valid_emblem()
                }),
                ..valid_input()
            };
            assert_eq!(
                StyleRecipe::try_from(input),
                Err(RecipeError::InvalidEmblemSource),
                "icon name {name:?} must be rejected"
            );
        }
    }

    #[test]
    fn accepts_icon_names_with_digits_and_underscores() {
        for name in ["1password", "c", "dot-net", "folder_open", "3m"] {
            let input = RecipeInput {
                emblem: Some(EmblemInput {
                    source: EmblemSource::Library {
                        collection: "simple-icons".to_owned(),
                        name: name.to_owned(),
                    },
                    ..valid_emblem()
                }),
                ..valid_input()
            };
            assert!(
                StyleRecipe::try_from(input).is_ok(),
                "icon name {name:?} must be accepted"
            );
        }
    }

    #[test]
    fn rejects_invalid_emblem_color() {
        let input = RecipeInput {
            emblem: Some(EmblemInput {
                color: "white".to_owned(),
                ..valid_emblem()
            }),
            ..valid_input()
        };
        assert_eq!(StyleRecipe::try_from(input), Err(RecipeError::InvalidColor));
    }

    #[test]
    fn serializes_camel_case_with_normalized_colors() {
        let json = StyleRecipe::try_from(valid_input())
            .ok()
            .and_then(|recipe| serde_json::to_string(&recipe).ok());
        assert_eq!(
            json.as_deref(),
            Some(
                r##"{"schemaVersion":1,"templateId":"classic","primaryColor":"#10b981","accentColor":"#004477","emblem":null}"##
            )
        );
    }

    #[test]
    fn deserializes_emblem_sources_by_kind() {
        let library = r##"{"schemaVersion":1,"templateId":"classic","primaryColor":"#fff","accentColor":"#000","emblem":{"source":{"kind":"library","collection":"lucide","name":"star"},"color":"#fff","x":500,"y":500,"scale":300}}"##;
        let custom = r##"{"schemaVersion":1,"templateId":"classic","primaryColor":"#fff","accentColor":"#000","emblem":{"source":{"kind":"custom","id":7},"color":"#fff","x":500,"y":500,"scale":300}}"##;
        let parsed_library = serde_json::from_str::<RecipeInput>(library).ok();
        let parsed_custom = serde_json::from_str::<RecipeInput>(custom).ok();
        assert!(matches!(
            parsed_library
                .and_then(|input| input.emblem)
                .map(|emblem| emblem.source),
            Some(EmblemSource::Library { .. })
        ));
        assert_eq!(
            parsed_custom
                .and_then(|input| input.emblem)
                .map(|emblem| emblem.source),
            Some(EmblemSource::Custom { id: 7 })
        );
    }

    #[test]
    fn deserialization_rejects_unknown_and_missing_fields() {
        let unknown_field = r##"{"schemaVersion":1,"templateId":"classic","primaryColor":"#fff","accentColor":"#000","path":"C:\\"}"##;
        let missing_field = r##"{"schemaVersion":1,"templateId":"classic","primaryColor":"#fff"}"##;
        let unknown_source = r##"{"schemaVersion":1,"templateId":"classic","primaryColor":"#fff","accentColor":"#000","emblem":{"source":{"kind":"file","path":"C:\\x.svg"},"color":"#fff","x":1,"y":1,"scale":300}}"##;
        assert!(serde_json::from_str::<RecipeInput>(unknown_field).is_err());
        assert!(serde_json::from_str::<RecipeInput>(missing_field).is_err());
        assert!(serde_json::from_str::<RecipeInput>(unknown_source).is_err());
    }
}
