use serde::{Deserialize, Serialize};

use crate::{RecipeError, Rgb};

/// The only recipe schema version this build reads or writes.
pub const SCHEMA_VERSION: u32 = 1;

/// Upper bound on template identifiers, in bytes.
pub const MAX_TEMPLATE_ID_LEN: usize = 32;

/// Untrusted recipe as received from the UI or a recipe file.
///
/// Phase 1 carries only the fields needed for the preview placeholder;
/// emblem, transform and text fields from DESIGN.md arrive in Phase 2.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RecipeInput {
    pub schema_version: u32,
    pub template_id: String,
    pub primary_color: String,
    pub accent_color: String,
}

/// A validated, normalized recipe. It can only be built through `TryFrom<RecipeInput>`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StyleRecipe {
    schema_version: u32,
    template_id: String,
    primary_color: Rgb,
    accent_color: Rgb,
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
        if !is_valid_template_id(&input.template_id) {
            return Err(RecipeError::InvalidTemplateId);
        }
        Ok(Self {
            schema_version: SCHEMA_VERSION,
            template_id: input.template_id,
            primary_color: Rgb::parse_hex(&input.primary_color)?,
            accent_color: Rgb::parse_hex(&input.accent_color)?,
        })
    }
}

fn is_valid_template_id(candidate: &str) -> bool {
    let bytes = candidate.as_bytes();
    let starts_with_letter = bytes.first().is_some_and(u8::is_ascii_lowercase);
    let allowed_characters = bytes
        .iter()
        .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || *byte == b'-');
    starts_with_letter && allowed_characters && bytes.len() <= MAX_TEMPLATE_ID_LEN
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
    fn serializes_camel_case_with_normalized_colors() {
        let json = StyleRecipe::try_from(valid_input())
            .ok()
            .and_then(|recipe| serde_json::to_string(&recipe).ok());
        assert_eq!(
            json.as_deref(),
            Some(
                r##"{"schemaVersion":1,"templateId":"classic","primaryColor":"#10b981","accentColor":"#004477"}"##
            )
        );
    }

    #[test]
    fn deserialization_rejects_unknown_and_missing_fields() {
        let unknown_field = r##"{"schemaVersion":1,"templateId":"classic","primaryColor":"#fff","accentColor":"#000","path":"C:\\"}"##;
        let missing_field = r##"{"schemaVersion":1,"templateId":"classic","primaryColor":"#fff"}"##;
        assert!(serde_json::from_str::<RecipeInput>(unknown_field).is_err());
        assert!(serde_json::from_str::<RecipeInput>(missing_field).is_err());
    }
}
