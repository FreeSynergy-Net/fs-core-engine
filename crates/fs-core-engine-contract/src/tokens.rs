//! The theme tokens: the one vocabulary of a theme (its names and the kind of each value), and the set of values a theme gives them.
//!
//! Pattern: Value Object (a token set is checked when it is made) + Registry of names (one table; the words are produced from it, never
//! typed a second time). A theme is DATA: a token set. An engine only maps the tokens to its own styling (Blinc to the custom properties
//! `--fs-` + the token word, Bevy to its palette); it adds no value of its own and no default of its own. A token the engine cannot map
//! makes the engine refuse the look (`look-unsupported`), never draw a silent fallback. The set of tokens grows additively.
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::collections::BTreeMap;

use crate::refusal::{SceneCode, SceneRefusal, refuse};
use crate::token_value::TokenValue;

/// The largest length of a token, in pixels.
pub const LENGTH_MAX_PX: u16 = 1024;

/// What a value of a token is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum TokenKind {
    /// A colour: red, green, blue, alpha.
    Colour,
    /// A length in whole pixels, at most [`LENGTH_MAX_PX`].
    Length,
    /// A plain number (a scene's light, fog, roughness): non-negative, three decimals.
    Number,
    /// An angle in degrees, 0 to 360, three decimals.
    Angle,
    /// One word of a closed list (the post effect of a scene).
    Word,
}

/// The name of one token. New tokens are added at the end of [`Token::ALL`]; the type is non-exhaustive, so adding one is not breaking.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Token {
    /// The page behind everything.
    Page,
    /// A surface on the page.
    Surface,
    /// A bar (menu, status).
    Bar,
    /// A line between two areas.
    Line,
    /// The text.
    Ink,
    /// The quiet text.
    InkDim,
    /// The accent of a chosen thing.
    Accent,
    /// The text on the accent.
    AccentInk,
    /// The background of a problem.
    Problem,
    /// The text of a problem.
    ProblemInk,
    /// The background of a title.
    Title,
    /// The small space.
    SpaceSmall,
    /// The space.
    Space,
    /// The large space.
    SpaceLarge,
    /// The radius of a corner.
    Radius,
}

impl Token {
    /// Every token, in the order of the table.
    pub const ALL: [Self; 15] = [
        Self::Page,
        Self::Surface,
        Self::Bar,
        Self::Line,
        Self::Ink,
        Self::InkDim,
        Self::Accent,
        Self::AccentInk,
        Self::Problem,
        Self::ProblemInk,
        Self::Title,
        Self::SpaceSmall,
        Self::Space,
        Self::SpaceLarge,
        Self::Radius,
    ];

    /// The kebab-case word of the token.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Page => "page",
            Self::Surface => "surface",
            Self::Bar => "bar",
            Self::Line => "line",
            Self::Ink => "ink",
            Self::InkDim => "ink-dim",
            Self::Accent => "accent",
            Self::AccentInk => "accent-ink",
            Self::Problem => "problem",
            Self::ProblemInk => "problem-ink",
            Self::Title => "title",
            Self::SpaceSmall => "space-small",
            Self::Space => "space",
            Self::SpaceLarge => "space-large",
            Self::Radius => "radius",
        }
    }

    /// The kind of the value of the token.
    #[must_use]
    pub const fn kind(self) -> TokenKind {
        match self {
            Self::SpaceSmall | Self::Space | Self::SpaceLarge | Self::Radius => TokenKind::Length,
            Self::Page
            | Self::Surface
            | Self::Bar
            | Self::Line
            | Self::Ink
            | Self::InkDim
            | Self::Accent
            | Self::AccentInk
            | Self::Problem
            | Self::ProblemInk
            | Self::Title => TokenKind::Colour,
        }
    }

    /// The token of a word.
    ///
    /// # Errors
    /// `token-unknown` (with `token`) for a word that is no token.
    pub fn parse(word: &str) -> Result<Self, SceneRefusal> {
        Self::ALL
            .into_iter()
            .find(|t| t.word() == word)
            .ok_or_else(|| refuse(SceneCode::TokenUnknown).with_text("token", word))
    }
}

/// The values of a theme. Made only from checked values, so a name is a token and a value is of its kind.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TokenSet {
    values: BTreeMap<Token, TokenValue>,
}

impl TokenSet {
    /// The set of the pairs `(word, text)` of a theme file.
    ///
    /// # Errors
    /// `token-unknown` for a word that is no token (the theme is refused whole), `token-value-bad` for a value not of its kind; a word
    /// given twice is `token-duplicate` (a theme says each token once).
    pub fn from_pairs<'a>(
        pairs: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> Result<Self, SceneRefusal> {
        let mut values = BTreeMap::new();
        for (word, text) in pairs {
            let token = Token::parse(word)?;
            let value = TokenValue::parse(token, text)?;
            if values.insert(token, value).is_some() {
                return Err(refuse(SceneCode::TokenDuplicate).with_text("token", word));
            }
        }
        Ok(Self { values })
    }

    /// The value of a token, when the theme gives one.
    #[must_use]
    pub fn get(&self, token: Token) -> Option<TokenValue> {
        self.values.get(&token).copied()
    }

    /// The tokens of [`Token::ALL`] this theme does not give.
    #[must_use]
    pub fn missing(&self) -> Vec<Token> {
        Token::ALL
            .into_iter()
            .filter(|t| !self.values.contains_key(t))
            .collect()
    }

    /// The pairs of the set in the order of [`Token::ALL`].
    pub fn iter(&self) -> impl Iterator<Item = (Token, TokenValue)> + '_ {
        Token::ALL
            .into_iter()
            .filter_map(|t| self.values.get(&t).map(|v| (t, *v)))
    }
}
