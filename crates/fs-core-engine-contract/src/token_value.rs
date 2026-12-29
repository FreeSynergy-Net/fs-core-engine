//! One value of a theme token and the one reader of every kind of value.
//!
//! Pattern: Value Object (a value is checked when it is read) + a closed list of words (the post effects).
//!
//! Written with AI help (Claude Sonnet 5.5).

use crate::refusal::{SceneCode, SceneRefusal, refuse};
use crate::tokens::{LENGTH_MAX_PX, Token, TokenKind};

/// One value of a token.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum TokenValue {
    /// A colour (red, green, blue, alpha).
    Colour([u8; 4]),
    /// A length in whole pixels.
    Length(u16),
    /// A number in thousandths.
    Number(u32),
    /// An angle in thousandths of a degree (signed: a light may point below the horizon).
    Angle(i32),
    /// A post effect of a scene.
    Word(PostEffect),
}

/// The post effects a scene look may name; a closed list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PostEffect {
    /// No effect.
    None,
    /// A glow around bright parts.
    Bloom,
    /// Darker corners.
    Vignette,
    /// A line around shapes.
    Outline,
}

impl PostEffect {
    /// The kebab-case word.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Bloom => "bloom",
            Self::Vignette => "vignette",
            Self::Outline => "outline",
        }
    }

    const ALL: [Self; 4] = [Self::None, Self::Bloom, Self::Vignette, Self::Outline];
}

/// The largest number of a scene token (a whole part), in units.
pub const NUMBER_MAX: u32 = 1000;

impl TokenValue {
    /// The value of the text `text` for a token of `kind`: a colour is `#rrggbb` or `#rrggbbaa`, a length is `<n>px` with `n` at most
    /// [`LENGTH_MAX_PX`].
    ///
    /// # Errors
    /// `token-value-bad` (with `token`, the word given by the caller) when the text is not of that kind.
    pub fn parse(token: Token, text: &str) -> Result<Self, SceneRefusal> {
        Self::parse_kind(token.kind(), token.word(), text)
    }

    /// The value of the text for a token of `kind`, named `name` in a refusal (the one reader of all kinds).
    ///
    /// # Errors
    /// `token-value-bad` (with `token` = `name`) when the text is not of that kind.
    pub fn parse_kind(kind: TokenKind, name: &str, text: &str) -> Result<Self, SceneRefusal> {
        let bad = || refuse(SceneCode::TokenValueBad).with_text("token", name);
        match kind {
            TokenKind::Colour => {
                let hex = text.strip_prefix('#').ok_or_else(bad)?;
                if !(hex.len() == 6 || hex.len() == 8)
                    || !hex.bytes().all(|b| b.is_ascii_hexdigit())
                {
                    return Err(bad());
                }
                let byte = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).map_err(|_| bad());
                let alpha = if hex.len() == 8 { byte(6)? } else { 255 };
                Ok(Self::Colour([byte(0)?, byte(2)?, byte(4)?, alpha]))
            }
            TokenKind::Length => {
                let digits = text.strip_suffix("px").ok_or_else(bad)?;
                if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(bad());
                }
                let px: u16 = digits.parse().map_err(|_| bad())?;
                if px > LENGTH_MAX_PX {
                    return Err(bad());
                }
                Ok(Self::Length(px))
            }
            TokenKind::Number => thousandths(text, NUMBER_MAX)
                .map(Self::Number)
                .ok_or_else(bad),
            TokenKind::Angle => text
                .strip_suffix("deg")
                .and_then(|digits| {
                    let (negative, magnitude) = digits
                        .strip_prefix('-')
                        .map_or((false, digits), |rest| (true, rest));
                    let n = i32::try_from(thousandths(magnitude, 360)?).ok()?;
                    Some(if negative { -n } else { n })
                })
                .map(Self::Angle)
                .ok_or_else(bad),
            TokenKind::Word => PostEffect::ALL
                .into_iter()
                .find(|e| e.word() == text)
                .map(Self::Word)
                .ok_or_else(bad),
        }
    }

    /// The amount of a number or an angle in thousandths (`None` for a colour, a length and a word).
    #[must_use]
    pub fn amount(self) -> Option<i32> {
        match self {
            Self::Number(n) => i32::try_from(n).ok(),
            Self::Angle(n) => Some(n),
            _ => None,
        }
    }

    /// The text of the value, as [`TokenValue::parse`] reads it.
    #[must_use]
    pub fn text(self) -> String {
        match self {
            Self::Colour([r, g, b, 255]) => format!("#{r:02x}{g:02x}{b:02x}"),
            Self::Colour([r, g, b, a]) => format!("#{r:02x}{g:02x}{b:02x}{a:02x}"),
            Self::Length(px) => format!("{px}px"),
            Self::Number(n) => decimal(n),
            Self::Angle(n) if n < 0 => format!("-{}deg", decimal(n.unsigned_abs())),
            Self::Angle(n) => format!("{}deg", decimal(n.unsigned_abs())),
            Self::Word(effect) => effect.word().to_owned(),
        }
    }
}

/// `digits` as thousandths: a non-negative decimal with at most three decimals and a whole part of at most `max`.
fn thousandths(digits: &str, max: u32) -> Option<u32> {
    let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
    if whole.is_empty()
        || fraction.len() > 3
        || !whole
            .bytes()
            .chain(fraction.bytes())
            .all(|b| b.is_ascii_digit())
    {
        return None;
    }
    let whole: u32 = whole.parse().ok()?;
    let fraction: u32 = format!("{fraction:0<3}").parse().ok()?;
    let total = whole.checked_mul(1000)?.checked_add(fraction)?;
    (total <= max * 1000).then_some(total)
}

/// Thousandths as a decimal text without trailing zeros (`1500` -> `1.5`, `2000` -> `2`).
fn decimal(thousandths: u32) -> String {
    let (whole, fraction) = (thousandths / 1000, thousandths % 1000);
    if fraction == 0 {
        whole.to_string()
    } else {
        format!("{whole}.{fraction:03}")
            .trim_end_matches('0')
            .to_owned()
    }
}
