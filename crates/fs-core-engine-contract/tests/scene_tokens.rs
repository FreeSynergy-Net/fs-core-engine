//! Tests: the scene tokens are a closed list with a kind each; numbers, angles and the post-effect word are read by one reader and read back
//! as the same text; a theme with an unknown scene token or a value of the wrong kind is refused whole.
//!
//! Pattern: Table of cases.

use fs_core_engine_contract::{
    PostEffect, SceneCode, SceneToken, SceneTokenSet, TokenKind, TokenValue,
};

#[test]
fn every_scene_token_has_its_own_word_and_parses_back() {
    let mut words: Vec<&str> = SceneToken::ALL.iter().map(|t| t.word()).collect();
    words.sort_unstable();
    words.dedup();
    assert_eq!(words.len(), SceneToken::ALL.len());
    for token in SceneToken::ALL {
        assert_eq!(SceneToken::parse(token.word()).expect("a token"), token);
    }
    assert_eq!(
        SceneToken::parse("sparkle").unwrap_err().code(),
        SceneCode::TokenUnknown
    );
}

#[test]
fn the_kinds_are_colour_number_angle_and_word() {
    let of = |k: TokenKind| {
        SceneToken::ALL
            .into_iter()
            .filter(|t| t.kind() == k)
            .count()
    };
    assert_eq!(of(TokenKind::Colour), 5);
    assert_eq!(of(TokenKind::Number), 5);
    assert_eq!(of(TokenKind::Angle), 3);
    assert_eq!(of(TokenKind::Word), 1);
}

#[test]
fn numbers_angles_and_words_read_and_read_back() {
    for (kind, text) in [
        (TokenKind::Number, "1.5"),
        (TokenKind::Number, "0"),
        (TokenKind::Number, "1000"),
        (TokenKind::Angle, "45deg"),
        (TokenKind::Angle, "360deg"),
        (TokenKind::Angle, "12.25deg"),
        (TokenKind::Angle, "-45deg"),
        (TokenKind::Angle, "-360deg"),
        (TokenKind::Word, "bloom"),
        (TokenKind::Colour, "#102030"),
    ] {
        let value = TokenValue::parse_kind(kind, "x", text).expect(text);
        assert_eq!(value.text(), text);
    }
    assert_eq!(
        TokenValue::parse_kind(TokenKind::Number, "x", "2.50").expect("a number"),
        TokenValue::Number(2500)
    );
    assert_eq!(
        TokenValue::parse_kind(TokenKind::Word, "x", "vignette").expect("a word"),
        TokenValue::Word(PostEffect::Vignette)
    );
}

#[test]
fn a_value_of_the_wrong_kind_or_out_of_range_is_refused() {
    for (kind, text) in [
        (TokenKind::Number, "-1"),
        (TokenKind::Number, "1.2345"),
        (TokenKind::Number, "1001"),
        (TokenKind::Number, "."),
        (TokenKind::Number, "1deg"),
        (TokenKind::Angle, "361deg"),
        (TokenKind::Angle, "-361deg"),
        (TokenKind::Angle, "--5deg"),
        (TokenKind::Angle, "45"),
        (TokenKind::Angle, "deg"),
        (TokenKind::Word, "glow"),
        (TokenKind::Word, ""),
    ] {
        let refused = TokenValue::parse_kind(kind, "x", text).unwrap_err();
        assert_eq!(refused.code(), SceneCode::TokenValueBad, "{text}");
    }
}

#[test]
fn a_scene_set_refuses_an_unknown_token_a_bad_value_and_a_token_twice() {
    let set = SceneTokenSet::from_pairs([
        ("background", "#000000"),
        ("light-intensity", "2"),
        ("camera-fov", "60deg"),
        ("post-effect", "none"),
    ])
    .expect("a set");
    assert_eq!(set.iter().count(), 4);
    assert_eq!(
        set.get(SceneToken::PostEffect),
        Some(TokenValue::Word(PostEffect::None))
    );
    assert_eq!(set.get(SceneToken::FogColour), None);
    assert_eq!(
        SceneTokenSet::from_pairs([("sparkle", "1")])
            .unwrap_err()
            .code(),
        SceneCode::TokenUnknown
    );
    assert_eq!(
        SceneTokenSet::from_pairs([("camera-fov", "wide")])
            .unwrap_err()
            .code(),
        SceneCode::TokenValueBad
    );
    assert_eq!(
        SceneTokenSet::from_pairs([("background", "#000000"), ("background", "#ffffff")])
            .unwrap_err()
            .code(),
        SceneCode::TokenDuplicate
    );
}

#[test]
fn a_value_outside_the_range_of_its_token_is_refused() {
    let bad = |word: &str, text: &str| {
        SceneTokenSet::from_pairs([(word, text)])
            .expect_err("outside the range")
            .code()
    };
    for (word, text) in [
        ("material-roughness", "1.5"),
        ("material-metallic", "2"),
        ("camera-fov", "0deg"),
        ("camera-fov", "180deg"),
        ("light-pitch", "91deg"),
        ("light-pitch", "-91deg"),
        ("light-yaw", "-1deg"),
    ] {
        assert_eq!(bad(word, text), SceneCode::TokenValueBad, "{word} {text}");
    }
    let set = SceneTokenSet::from_pairs([
        ("material-roughness", "1"),
        ("camera-fov", "179deg"),
        ("light-pitch", "-90deg"),
    ])
    .expect("inside the ranges");
    assert_eq!(
        set.get(SceneToken::LightPitch).map(TokenValue::text),
        Some("-90deg".to_owned())
    );
}

#[test]
fn every_range_is_inside_the_kind_of_its_token() {
    for token in SceneToken::ALL {
        match (token.kind(), token.range()) {
            (TokenKind::Number | TokenKind::Angle, Some((low, high))) => assert!(low < high),
            (TokenKind::Colour | TokenKind::Word, None) => {}
            (kind, range) => panic!("{} {kind:?} {range:?}", token.word()),
        }
    }
}
