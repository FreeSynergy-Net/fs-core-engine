//! The engine profile: the capability words (a closed set, data), what an engine shows of them, which tokens it requires, and the one
//! fallback table.
//!
//! Pattern: Value Object (a profile is checked when it is made) + Table (the fallbacks are data in one place). Every capability is `yes` or
//! `no`: "unknown" is not a value, a word nobody checked is `no`. An engine ships its profile as data and reports it in
//! `EngineCapabilities`; a theme is judged against it: a token the profile REQUIRES that the theme lacks refuses the look, a property the
//! engine cannot show falls back along the table and goes on the left-out list (one partial notice), never a silent fallback.
//!
//! Written with AI help (Claude Sonnet 5.5).

use crate::refusal::{SceneCode, SceneRefusal, refuse};
use crate::tokens::{Token, TokenSet};

/// What a look may ask of an engine. A closed set: a new word is a minor release of the contract.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Capability {
    /// A colour with an alpha below full.
    Translucency,
    /// The blurred background behind a translucent surface (glass).
    BackdropBlur,
    /// A soft shadow under a surface.
    Shadow,
    /// A rounded corner.
    RoundedCorner,
    /// A gradient fill.
    Gradient,
    /// A scene of three dimensions (a map, a preview).
    ThreeDScene,
}

impl Capability {
    /// Every capability, in the order of the table.
    pub const ALL: [Self; 6] = [
        Self::Translucency,
        Self::BackdropBlur,
        Self::Shadow,
        Self::RoundedCorner,
        Self::Gradient,
        Self::ThreeDScene,
    ];

    /// The kebab-case word.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Translucency => "translucency",
            Self::BackdropBlur => "backdrop-blur",
            Self::Shadow => "shadow",
            Self::RoundedCorner => "rounded-corner",
            Self::Gradient => "gradient",
            Self::ThreeDScene => "3d-scene",
        }
    }

    /// The capability of a word.
    ///
    /// # Errors
    /// `capability-unknown` (with `capability`) for a word that is no capability.
    pub fn parse(word: &str) -> Result<Self, SceneRefusal> {
        Self::ALL
            .into_iter()
            .find(|c| c.word() == word)
            .ok_or_else(|| refuse(SceneCode::CapabilityUnknown).with_text("capability", word))
    }

    /// The next thing to try when an engine cannot show this: glass falls back to a flat translucent colour, everything else to the flat
    /// look (`None`). The flat look still draws the border of a surface (a shadow falls back to the border line). The one fallback table of
    /// the system.
    #[must_use]
    pub const fn fallback(self) -> Option<Self> {
        match self {
            Self::BackdropBlur => Some(Self::Translucency),
            Self::Translucency
            | Self::Shadow
            | Self::RoundedCorner
            | Self::Gradient
            | Self::ThreeDScene => None,
        }
    }
}

/// What an engine does with a look that asks for a capability.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shown {
    /// The engine shows what was asked.
    As(Capability),
    /// The engine shows the first fallback it can (the asked capability is on the left-out list).
    Instead(Capability),
    /// The engine shows the flat look; the asked capability is on the left-out list.
    Flat,
}

/// The profile of an engine: what it shows and which tokens it needs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EngineProfile {
    shows: Vec<Capability>,
    required: Vec<Token>,
}

impl EngineProfile {
    /// The profile of the words `(capability, "yes" | "no")` and the words of the required tokens. A capability not named is `no`.
    ///
    /// # Errors
    /// `capability-unknown` for a word that is no capability, `capability-value-bad` for a value that is not `yes` or `no`,
    /// `token-unknown` for a required word that is no token.
    pub fn from_pairs<'a>(
        capabilities: impl IntoIterator<Item = (&'a str, &'a str)>,
        required: impl IntoIterator<Item = &'a str>,
    ) -> Result<Self, SceneRefusal> {
        let mut shows = Vec::new();
        let mut named = Vec::new();
        for (word, value) in capabilities {
            let capability = Capability::parse(word)?;
            if named.contains(&capability) {
                // a profile says each capability once
                return Err(refuse(SceneCode::CapabilityValueBad).with_text("capability", word));
            }
            named.push(capability);
            match value {
                "yes" => shows.push(capability),
                "no" => {}
                _ => {
                    return Err(refuse(SceneCode::CapabilityValueBad).with_text("capability", word));
                }
            }
        }
        shows.sort_unstable();
        shows.dedup();
        let required = required
            .into_iter()
            .map(Token::parse)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self { shows, required })
    }

    /// The capabilities the engine shows.
    #[must_use]
    pub fn shows(&self) -> &[Capability] {
        &self.shows
    }

    /// The tokens a theme must give for this engine.
    #[must_use]
    pub fn required(&self) -> &[Token] {
        &self.required
    }

    /// What the engine shows when a look asks for `wanted`: the thing itself, the first fallback it can show, or the flat look.
    #[must_use]
    pub fn resolve(&self, wanted: Capability) -> Shown {
        let mut next = Some(wanted);
        while let Some(capability) = next {
            if self.shows.contains(&capability) {
                return if capability == wanted {
                    Shown::As(capability)
                } else {
                    Shown::Instead(capability)
                };
            }
            next = capability.fallback();
        }
        Shown::Flat
    }

    /// The required tokens the theme lacks.
    #[must_use]
    pub fn missing(&self, tokens: &TokenSet) -> Vec<Token> {
        self.required
            .iter()
            .copied()
            .filter(|t| tokens.get(*t).is_none())
            .collect()
    }

    /// Judges a theme: the look is refused only when a REQUIRED token is missing.
    ///
    /// # Errors
    /// `look-unsupported` (with `look` and the first missing `token`) when a token the profile requires is missing.
    pub fn check_theme(&self, look: &str, tokens: &TokenSet) -> Result<(), SceneRefusal> {
        match self.missing(tokens).first() {
            None => Ok(()),
            Some(token) => Err(refuse(SceneCode::LookUnsupported)
                .with_text("look", look)
                .with_text("token", token.word())),
        }
    }
}
