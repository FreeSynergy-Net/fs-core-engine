//! Tests: the capability words are a closed set, a profile takes only `yes` and `no`, an unnamed capability is `no`, the fallback table is
//! followed in order, and a theme is refused only for a REQUIRED token it lacks.
//!
//! Pattern: Table of cases - each test builds one profile from pairs and reads the answer.

use fs_core_engine_contract::{Capability, EngineProfile, SceneCode, Shown, Token, TokenSet};

fn profile(yes: &[&str], required: &[&str]) -> EngineProfile {
    let pairs: Vec<(&str, &str)> = yes.iter().map(|w| (*w, "yes")).collect();
    EngineProfile::from_pairs(pairs, required.iter().copied()).expect("a profile")
}

#[test]
fn every_capability_has_its_own_word_and_parses_back() {
    let mut words: Vec<&str> = Capability::ALL.iter().map(|c| c.word()).collect();
    words.sort_unstable();
    words.dedup();
    assert_eq!(words.len(), Capability::ALL.len());
    for capability in Capability::ALL {
        assert_eq!(
            Capability::parse(capability.word()).expect("a word"),
            capability
        );
    }
    assert_eq!(
        Capability::parse("sparkle").unwrap_err().code(),
        SceneCode::CapabilityUnknown
    );
}

#[test]
fn a_profile_takes_yes_and_no_only_and_an_unnamed_capability_is_no() {
    let p =
        EngineProfile::from_pairs([("shadow", "yes"), ("gradient", "no")], []).expect("profile");
    assert_eq!(p.shows(), [Capability::Shadow]);
    for bad in ["unknown", "true", "", "Yes"] {
        let refused = EngineProfile::from_pairs([("shadow", bad)], []).unwrap_err();
        assert_eq!(refused.code(), SceneCode::CapabilityValueBad, "{bad}");
    }
    let unknown = EngineProfile::from_pairs([("sparkle", "yes")], []).unwrap_err();
    assert_eq!(unknown.code(), SceneCode::CapabilityUnknown);
}

#[test]
fn glass_falls_back_to_translucency_then_flat_and_the_rest_to_flat() {
    let glass = profile(&["backdrop-blur", "translucency"], &[]);
    assert_eq!(
        glass.resolve(Capability::BackdropBlur),
        Shown::As(Capability::BackdropBlur)
    );
    let translucent = profile(&["translucency"], &[]);
    assert_eq!(
        translucent.resolve(Capability::BackdropBlur),
        Shown::Instead(Capability::Translucency)
    );
    let flat = profile(&[], &[]);
    assert_eq!(flat.resolve(Capability::BackdropBlur), Shown::Flat);
    assert_eq!(flat.resolve(Capability::Shadow), Shown::Flat);
    assert_eq!(flat.resolve(Capability::ThreeDScene), Shown::Flat);
}

#[test]
fn a_theme_is_refused_only_for_a_required_token_it_lacks() {
    let needs_page = profile(&[], &["page"]);
    let empty = TokenSet::from_pairs([]).expect("an empty set");
    let refused = needs_page.check_theme("night", &empty).unwrap_err();
    assert_eq!(refused.code(), SceneCode::LookUnsupported);
    assert_eq!(needs_page.missing(&empty), [Token::Page]);
    let page = TokenSet::from_pairs([("page", "#ffffff")]).expect("a set");
    assert!(needs_page.check_theme("night", &page).is_ok());
    // a profile that requires nothing accepts any theme: a token it does not need is no error
    assert!(profile(&[], &[]).check_theme("night", &empty).is_ok());
}

#[test]
fn a_required_word_that_is_no_token_is_refused() {
    let refused = EngineProfile::from_pairs([], ["sparkle"]).unwrap_err();
    assert_eq!(refused.code(), SceneCode::TokenUnknown);
}

#[test]
fn a_capability_named_twice_is_refused_and_the_refusal_of_a_theme_names_the_missing_token() {
    let twice = EngineProfile::from_pairs([("shadow", "yes"), ("shadow", "no")], []).unwrap_err();
    assert_eq!(twice.code(), SceneCode::CapabilityValueBad);
    let needs = profile(&[], &["ink", "page"]);
    let empty = TokenSet::from_pairs([]).expect("an empty set");
    let refused = needs.check_theme("night", &empty).unwrap_err();
    assert!(
        format!("{refused:?}").contains("ink"),
        "the first missing token is named"
    );
}
