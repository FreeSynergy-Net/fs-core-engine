//! Tests: the theme reader takes the `:root` tokens and the part rules of the subset, reports what it leaves out, and refuses a theme
//! with an unknown token, a bad value or a missing token.
//!
//! Pattern: Table of cases - each test reads one small CSS text.

use fs_core_engine_contract::{SceneCode, Token, TokenKind};
use fs_core_engine_kit::{LeftOutWhy, read_theme_css};

fn root(skip: Option<Token>) -> String {
    let mut text = String::from(":root {\n");
    for token in Token::ALL {
        if Some(token) == skip {
            continue;
        }
        let value = match token.kind() {
            TokenKind::Length => "4px",
            _ => "#102030",
        };
        text.push_str(&format!("  --fs-{}: {value};\n", token.word()));
    }
    text.push_str("}\n");
    text
}

#[test]
fn a_complete_theme_gives_its_tokens_its_part_rules_and_what_it_leaves_out() {
    let css = format!(
        "{}/* a part rule */\n.fs-grid-row {{ background: var(--fs-surface); padding: 4px; gap: 2px; }}\n\
         .fs-item-disabled .fs-item-label {{ color: #888888; }}\n.fs-detail-page-title {{ font-weight: 700 }}\n",
        root(None)
    );
    let read = read_theme_css("night", &css).expect("a theme");
    assert!(read.tokens.missing().is_empty());
    let classes: Vec<&str> = read.rules.iter().map(|r| r.class.as_str()).collect();
    assert_eq!(classes, ["fs-grid-row", "fs-detail-page-title"]);
    let row = &read.rules[0];
    assert_eq!(
        row.declarations,
        [
            ("background".to_owned(), "var(--fs-surface)".to_owned()),
            ("padding".to_owned(), "4px".to_owned())
        ]
    );
    assert_eq!(read.rules[1].declarations[0].1, "700");
    let left: Vec<(&str, LeftOutWhy)> = read
        .left_out
        .iter()
        .map(|l| (l.what.as_str(), l.why))
        .collect();
    assert_eq!(
        left,
        [
            (".fs-grid-row { gap }", LeftOutWhy::PropertyNotInSubset),
            (
                ".fs-item-disabled .fs-item-label",
                LeftOutWhy::SelectorNotInSubset
            ),
        ]
    );
}

#[test]
fn a_theme_with_an_unknown_token_is_refused_whole() {
    let css = root(None).replace("}\n", "  --fs-sparkle: #ffffff;\n}\n");
    let refused = read_theme_css("night", &css).unwrap_err();
    assert_eq!(refused.code(), SceneCode::TokenUnknown);
}

#[test]
fn a_theme_with_a_bad_value_is_refused_whole() {
    let css = root(None).replace("#102030", "red");
    let refused = read_theme_css("night", &css).unwrap_err();
    assert_eq!(refused.code(), SceneCode::TokenValueBad);
}

#[test]
fn a_theme_that_lacks_a_token_is_look_unsupported() {
    let refused = read_theme_css("night", &root(Some(Token::Ink))).unwrap_err();
    assert_eq!(refused.code(), SceneCode::LookUnsupported);
}

#[test]
fn a_custom_property_that_is_not_a_token_prefix_is_not_read() {
    let css = root(None).replace("}\n", "  --other: 1;\n}\n");
    assert!(read_theme_css("night", &css).is_ok());
}

#[test]
fn text_with_no_rule_has_no_tokens() {
    let refused = read_theme_css("night", "just words").unwrap_err();
    assert_eq!(refused.code(), SceneCode::LookUnsupported);
}
