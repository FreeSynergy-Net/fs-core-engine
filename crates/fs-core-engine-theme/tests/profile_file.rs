//! Tests: a profile file reads into the contract's profile, and a file of the wrong shape or with a wrong word is refused with a coded refusal.
//!
//! Pattern: Table of cases - each test reads one small TOML text.

use fs_core_engine_contract::{Capability, SceneCode};
use fs_core_engine_theme::read_engine_profile;

const GOOD: &str = "[capabilities]\nshadow = \"yes\"\ngradient = \"no\"\n\n[tokens]\nrequired = [\"page\", \"ink\"]\n";

#[test]
fn a_good_file_reads_into_a_profile() {
    let profile = read_engine_profile(GOOD).expect("a profile");
    assert_eq!(profile.shows(), [Capability::Shadow]);
    assert_eq!(profile.required().len(), 2);
}

#[test]
fn text_that_is_not_toml_or_has_the_wrong_shape_is_refused() {
    for text in [
        "not toml at all [",
        "[tokens]\nrequired = [\"page\"]\n",
        "[capabilities]\nshadow = \"yes\"\n",
        "[capabilities]\nshadow = 1\n\n[tokens]\nrequired = []\n",
        "[capabilities]\nshadow = \"yes\"\n\n[tokens]\nrequired = [3]\n",
    ] {
        let refused = read_engine_profile(text).unwrap_err();
        assert_eq!(refused.code(), SceneCode::CapabilityValueBad, "{text}");
    }
}

#[test]
fn a_wrong_word_or_value_is_the_refusal_of_the_profile() {
    let unknown = read_engine_profile(&GOOD.replace("shadow", "sparkle")).unwrap_err();
    assert_eq!(unknown.code(), SceneCode::CapabilityUnknown);
    let value = read_engine_profile(&GOOD.replace("\"yes\"", "\"maybe\"")).unwrap_err();
    assert_eq!(value.code(), SceneCode::CapabilityValueBad);
    let token = read_engine_profile(&GOOD.replace("\"ink\"", "\"sparkle\"")).unwrap_err();
    assert_eq!(token.code(), SceneCode::TokenUnknown);
}
