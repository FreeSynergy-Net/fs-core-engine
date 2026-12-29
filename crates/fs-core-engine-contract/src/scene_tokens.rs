//! The scene tokens: the vocabulary of the LOOK of a 3D scene in a theme (light, camera defaults, background, fog, material presets, post
//! effect). Only the look is a token; geometry and scene content stay data objects.
//!
//! Pattern: Value Object + Registry of names (one table; the CSS custom property is `--fs-scene-` + the word, produced from the table). An
//! engine with the capability `3d-scene` takes the set; an engine without it never sees it. A theme that carries scene tokens is no error
//! for an engine without the capability; the notice is only for a 3D BLOCK placed there.
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::collections::BTreeMap;

use crate::refusal::{SceneCode, SceneRefusal, refuse};
use crate::token_value::{NUMBER_MAX, TokenValue};
use crate::tokens::TokenKind;

/// The general largest number of a scene token in thousandths (`NUMBER_MAX` units).
const GENERAL_MAX: i32 = 1_000_000;
const _: () = assert!(NUMBER_MAX as i64 * 1000 == GENERAL_MAX as i64);

/// The name of one scene token. New ones are added at the end of [`SceneToken::ALL`]; the type is non-exhaustive.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum SceneToken {
    /// The background of the scene.
    Background,
    /// The ambient light.
    Ambient,
    /// The colour of the main light.
    LightColour,
    /// The strength of the main light.
    LightIntensity,
    /// The direction of the main light, left to right.
    LightYaw,
    /// The direction of the main light, up and down.
    LightPitch,
    /// The field of view of the camera.
    CameraFov,
    /// The distance of the camera.
    CameraDistance,
    /// The colour of the fog.
    FogColour,
    /// The density of the fog.
    FogDensity,
    /// The base colour of a material.
    MaterialBase,
    /// The roughness of a material.
    MaterialRoughness,
    /// The metallic quality of a material.
    MaterialMetallic,
    /// The post effect.
    PostEffect,
}

impl SceneToken {
    /// Every scene token, in the order of the table.
    pub const ALL: [Self; 14] = [
        Self::Background,
        Self::Ambient,
        Self::LightColour,
        Self::LightIntensity,
        Self::LightYaw,
        Self::LightPitch,
        Self::CameraFov,
        Self::CameraDistance,
        Self::FogColour,
        Self::FogDensity,
        Self::MaterialBase,
        Self::MaterialRoughness,
        Self::MaterialMetallic,
        Self::PostEffect,
    ];

    /// The kebab-case word (the custom property is `--fs-scene-` + this word).
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Background => "background",
            Self::Ambient => "ambient",
            Self::LightColour => "light-colour",
            Self::LightIntensity => "light-intensity",
            Self::LightYaw => "light-yaw",
            Self::LightPitch => "light-pitch",
            Self::CameraFov => "camera-fov",
            Self::CameraDistance => "camera-distance",
            Self::FogColour => "fog-colour",
            Self::FogDensity => "fog-density",
            Self::MaterialBase => "material-base",
            Self::MaterialRoughness => "material-roughness",
            Self::MaterialMetallic => "material-metallic",
            Self::PostEffect => "post-effect",
        }
    }

    /// The kind of the value of the token.
    #[must_use]
    pub const fn kind(self) -> TokenKind {
        match self {
            Self::Background
            | Self::Ambient
            | Self::LightColour
            | Self::FogColour
            | Self::MaterialBase => TokenKind::Colour,
            Self::LightIntensity
            | Self::CameraDistance
            | Self::FogDensity
            | Self::MaterialRoughness
            | Self::MaterialMetallic => TokenKind::Number,
            Self::LightYaw | Self::LightPitch | Self::CameraFov => TokenKind::Angle,
            Self::PostEffect => TokenKind::Word,
        }
    }

    /// The range of the token in thousandths (smallest, largest), for a number or an angle; `None` for a colour and a word. A value
    /// outside it is `token-value-bad`: a roughness above 1 or a camera that sees 400 degrees has no look to draw.
    #[must_use]
    pub const fn range(self) -> Option<(i32, i32)> {
        match self {
            Self::LightIntensity | Self::CameraDistance | Self::FogDensity => {
                Some((0, GENERAL_MAX))
            }
            Self::MaterialRoughness | Self::MaterialMetallic => Some((0, 1000)),
            Self::LightYaw => Some((0, 360_000)),
            Self::LightPitch => Some((-90_000, 90_000)),
            Self::CameraFov => Some((1000, 179_000)),
            Self::Background
            | Self::Ambient
            | Self::LightColour
            | Self::FogColour
            | Self::MaterialBase
            | Self::PostEffect => None,
        }
    }

    /// The scene token of a word.
    ///
    /// # Errors
    /// `token-unknown` (with `token`) for a word that is no scene token.
    pub fn parse(word: &str) -> Result<Self, SceneRefusal> {
        Self::ALL
            .into_iter()
            .find(|t| t.word() == word)
            .ok_or_else(|| refuse(SceneCode::TokenUnknown).with_text("token", word))
    }
}

/// The scene values of a theme. Made only from checked values.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SceneTokenSet {
    values: BTreeMap<SceneToken, TokenValue>,
}

impl SceneTokenSet {
    /// The set of the pairs `(word, text)`, the word without the prefix `--fs-scene-`.
    ///
    /// # Errors
    /// `token-unknown` for a word that is no scene token, `token-duplicate` for a word given twice, `token-value-bad` for a value not of its
    /// kind or outside the [`SceneToken::range`] of its token.
    pub fn from_pairs<'a>(
        pairs: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> Result<Self, SceneRefusal> {
        let mut values = BTreeMap::new();
        for (word, text) in pairs {
            let token = SceneToken::parse(word)?;
            let value = TokenValue::parse_kind(token.kind(), word, text)?;
            if let (Some((low, high)), Some(amount)) = (token.range(), value.amount())
                && !(low..=high).contains(&amount)
            {
                return Err(refuse(SceneCode::TokenValueBad).with_text("token", word));
            }
            if values.insert(token, value).is_some() {
                return Err(refuse(SceneCode::TokenDuplicate).with_text("token", word));
            }
        }
        Ok(Self { values })
    }

    /// The value of a scene token, when the theme gives one.
    #[must_use]
    pub fn get(&self, token: SceneToken) -> Option<TokenValue> {
        self.values.get(&token).copied()
    }

    /// The pairs of the set in the order of [`SceneToken::ALL`].
    pub fn iter(&self) -> impl Iterator<Item = (SceneToken, TokenValue)> + '_ {
        SceneToken::ALL
            .into_iter()
            .filter_map(|t| self.values.get(&t).map(|v| (t, *v)))
    }
}
