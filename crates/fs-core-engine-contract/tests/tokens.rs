//! Tests: the token table has one word per token, a theme is refused whole for an unknown token or a value of the wrong kind, and the
//! text of a value reads back as the same value.
//!
//! Pattern: Table of cases - each test builds one theme from pairs and reads the answer.

use fs_core_engine_contract::{SceneCode, Token, TokenKind, TokenSet, TokenValue};

#[test]
fn every_token_has_its_own_word_and_parses_back() {
    let mut words: Vec<&str> = Token::ALL.iter().map(|t| t.word()).collect();
    words.sort_unstable();
    words.dedup();
    assert_eq!(words.len(), Token::ALL.len());
    for token in Token::ALL {
        assert_eq!(Token::parse(token.word()).expect("a token"), token);
    }
}

#[test]
fn a_word_that_is_no_token_is_refused() {
    let refused = Token::parse("sparkle").unwrap_err();
    assert_eq!(refused.code(), SceneCode::TokenUnknown);
}

#[test]
fn the_four_lengths_are_lengths_and_the_rest_are_colours() {
    let lengths: Vec<&str> = Token::ALL
        .into_iter()
        .filter(|t| t.kind() == TokenKind::Length)
        .map(Token::word)
        .collect();
    assert_eq!(lengths, ["space-small", "space", "space-large", "radius"]);
}

#[test]
fn a_colour_reads_with_and_without_alpha_and_a_length_in_pixels() {
    let page = TokenValue::parse(Token::Page, "#f7f8fb").expect("a colour");
    assert_eq!(page, TokenValue::Colour([0xf7, 0xf8, 0xfb, 255]));
    let dim = TokenValue::parse(Token::Page, "#f7f8fb80").expect("a colour");
    assert_eq!(dim, TokenValue::Colour([0xf7, 0xf8, 0xfb, 0x80]));
    assert_eq!(
        TokenValue::parse(Token::Radius, "4px").expect("a length"),
        TokenValue::Length(4)
    );
}

#[test]
fn the_text_of_a_value_reads_back_as_the_same_value() {
    for (token, text) in [
        (Token::Ink, "#1d2230"),
        (Token::Accent, "#dbe6ff80"),
        (Token::Space, "8px"),
    ] {
        let value = TokenValue::parse(token, text).expect("a value");
        assert_eq!(value.text(), text);
    }
}

#[test]
fn a_value_of_the_wrong_kind_or_shape_is_refused() {
    for (token, text) in [
        (Token::Page, "red"),
        (Token::Page, "#fff"),
        (Token::Page, "#gggggg"),
        (Token::Page, "4px"),
        (Token::Radius, "#000000"),
        (Token::Radius, "4"),
        (Token::Radius, "-4px"),
        (Token::Radius, "1025px"),
        (Token::Radius, "px"),
    ] {
        let refused = TokenValue::parse(token, text).unwrap_err();
        assert_eq!(refused.code(), SceneCode::TokenValueBad, "{text}");
    }
}

#[test]
fn a_theme_with_an_unknown_token_is_refused_whole() {
    let refused = TokenSet::from_pairs([("page", "#ffffff"), ("sparkle", "#000000")]).unwrap_err();
    assert_eq!(refused.code(), SceneCode::TokenUnknown);
}

#[test]
fn a_token_given_twice_is_refused() {
    let refused = TokenSet::from_pairs([("page", "#ffffff"), ("page", "#000000")]).unwrap_err();
    assert_eq!(refused.code(), SceneCode::TokenDuplicate);
}

#[test]
fn a_set_says_which_tokens_it_does_not_give() {
    let set = TokenSet::from_pairs([("page", "#ffffff"), ("radius", "2px")]).expect("a set");
    assert_eq!(
        set.get(Token::Page),
        Some(TokenValue::Colour([255, 255, 255, 255]))
    );
    assert_eq!(set.get(Token::Ink), None);
    assert_eq!(set.missing().len(), Token::ALL.len() - 2);
    assert_eq!(set.iter().count(), 2);
}
