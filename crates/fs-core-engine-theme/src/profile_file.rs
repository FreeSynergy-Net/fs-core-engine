//! The data file of an engine profile: `[capabilities]` (a word and `"yes"` or `"no"`) and `[tokens] required = [...]`.
//!
//! Pattern: Adapter (the foreign TOML reader behind one function) over the contract's `EngineProfile`, which checks the words. Every engine
//! reads its `data/engine-profile.toml` here; a file that is not of this shape is refused with the contract's refusal, never `None`.

use fs_core_engine_contract::{EngineProfile, SceneCode, SceneRefusal, refuse};

/// The profile of the text of a profile file.
///
/// # Errors
/// `capability-value-bad` (with `capability` = `profile`) for text that is not TOML or has not the shape above; the refusals of
/// `EngineProfile::from_pairs` for an unknown capability, a value other than yes or no, a capability named twice or a required word that
/// is no token.
pub fn read_engine_profile(text: &str) -> Result<EngineProfile, SceneRefusal> {
    let bad = || refuse(SceneCode::CapabilityValueBad).with_text("capability", "profile");
    let table: toml::Table = text.parse().map_err(|_| bad())?;
    let capabilities: Vec<(&str, &str)> = table
        .get("capabilities")
        .and_then(toml::Value::as_table)
        .ok_or_else(bad)?
        .iter()
        .map(|(word, value)| value.as_str().map(|v| (word.as_str(), v)))
        .collect::<Option<_>>()
        .ok_or_else(bad)?;
    let required: Vec<&str> = table
        .get("tokens")
        .and_then(|t| t.get("required"))
        .and_then(toml::Value::as_array)
        .ok_or_else(bad)?
        .iter()
        .map(toml::Value::as_str)
        .collect::<Option<_>>()
        .ok_or_else(bad)?;
    EngineProfile::from_pairs(capabilities, required)
}
