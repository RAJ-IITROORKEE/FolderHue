use std::fmt;

use serde::{Serialize, Serializer};

use crate::RecipeError;

/// An opaque sRGB color. Serialized as lowercase `#rrggbb`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    /// Parses `#RGB` or `#RRGGBB` (case-insensitive). Anything else is rejected.
    pub fn parse_hex(input: &str) -> Result<Self, RecipeError> {
        let digits = input.strip_prefix('#').ok_or(RecipeError::InvalidColor)?;
        match digits.as_bytes() {
            [r, g, b] => Ok(Self {
                r: hex_nibble(*r)? * 17,
                g: hex_nibble(*g)? * 17,
                b: hex_nibble(*b)? * 17,
            }),
            [r_high, r_low, g_high, g_low, b_high, b_low] => Ok(Self {
                r: hex_byte(*r_high, *r_low)?,
                g: hex_byte(*g_high, *g_low)?,
                b: hex_byte(*b_high, *b_low)?,
            }),
            _ => Err(RecipeError::InvalidColor),
        }
    }
}

fn hex_nibble(digit: u8) -> Result<u8, RecipeError> {
    match digit {
        b'0'..=b'9' => Ok(digit - b'0'),
        b'a'..=b'f' => Ok(digit - b'a' + 10),
        b'A'..=b'F' => Ok(digit - b'A' + 10),
        _ => Err(RecipeError::InvalidColor),
    }
}

fn hex_byte(high: u8, low: u8) -> Result<u8, RecipeError> {
    let high = hex_nibble(high)?;
    let low = hex_nibble(low)?;
    Ok((high << 4) | low)
}

impl fmt::Display for Rgb {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }
}

impl Serialize for Rgb {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_long_form_case_insensitively() {
        let expected = Rgb {
            r: 0x10,
            g: 0xb9,
            b: 0x81,
        };
        assert_eq!(Rgb::parse_hex("#10b981"), Ok(expected));
        assert_eq!(Rgb::parse_hex("#10B981"), Ok(expected));
    }

    #[test]
    fn expands_short_form() {
        let expected = Rgb {
            r: 0xff,
            g: 0x00,
            b: 0xaa,
        };
        assert_eq!(Rgb::parse_hex("#f0a"), Ok(expected));
    }

    #[test]
    fn displays_normalized_lowercase() {
        let color = Rgb::parse_hex("#ABC").map(|color| color.to_string());
        assert_eq!(color.as_deref(), Ok("#aabbcc"));
    }

    #[test]
    fn rejects_malformed_input() {
        let malformed = [
            "",
            "#",
            "10b981",
            "#10b98",
            "#10b9811",
            "#10b98g",
            "#ÿÿ",
            "# 0b981",
            "rgb(1,2,3)",
            "#10b981\n",
        ];
        for input in malformed {
            assert_eq!(
                Rgb::parse_hex(input),
                Err(RecipeError::InvalidColor),
                "input {input:?} must be rejected"
            );
        }
    }

    #[test]
    fn rejects_oversized_input_without_panicking() {
        let oversized = format!("#{}", "f".repeat(1_000_000));
        assert_eq!(Rgb::parse_hex(&oversized), Err(RecipeError::InvalidColor));
    }
}
