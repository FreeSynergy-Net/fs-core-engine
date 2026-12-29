//! Tests: the theme reader takes the `:root` tokens and the part rules of the subset, reports what it leaves out, and refuses a theme
//! with an unknown token, a bad value or a missing token.
//!
//! Pattern: Table of cases - each test reads one small CSS text.

use std::fmt::Write;

use fs_core_engine_contract::{SceneCode, Token, TokenKind};
use fs_core_engine_theme::{LeftOutWhy, MAX_RULES, MAX_THEME_BYTES, read_theme_css};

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
        writeln!(text, "  --fs-{}: {value};", token.word()).expect("a string takes text");
    }
    text.push_str("}\n");
    text
}

#[test]
fn a_complete_theme_gives_its_tokens_its_part_rules_and_what_it_leaves_out() {
    let css = format!(
        "{}/* a part rule */\n.fs-grid-row {{ background: var(--fs-surface); padding: 4px; gap: 2px; color: url(x.png); }}\n\
         .fs-item-disabled .fs-item-label {{ color: #888888; }}\n.fs-detail-page-title {{ font-weight: 700 }}\n",
        root(None)
    );
    let read = read_theme_css("night", &css).expect("a theme");
    assert_eq!(read.tokens.missing().len(), 0);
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
            (".fs-grid-row { color }", LeftOutWhy::ValueNotInSubset),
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

#[test]
fn a_custom_property_in_root_that_is_not_a_token_is_listed() {
    let css = root(None).replace("}\n", "  --other: 1;\n}\n");
    let read = read_theme_css("night", &css).expect("a theme");
    assert_eq!(read.left_out.len(), 1);
    assert_eq!(read.left_out[0].why, LeftOutWhy::NotAToken);
}

#[test]
fn values_of_the_subset_are_kept_and_others_are_listed() {
    let css = format!(
        "{}.fs-a-b {{ border: 1px solid var(--fs-line); opacity: 0.5; background: #fff }}\n\
         .fs-a-c {{ background: var(--fs-sparkle); color: expression(x) }}\n",
        root(None)
    );
    let read = read_theme_css("night", &css).expect("a theme");
    assert_eq!(read.rules[0].declarations.len(), 3);
    assert_eq!(read.rules[1].declarations.len(), 0);
    assert_eq!(read.left_out.len(), 2);
}

#[test]
fn a_theme_over_the_ceilings_is_refused_as_bounds_bad() {
    let huge = format!("{}/*{}*/", root(None), "x".repeat(MAX_THEME_BYTES));
    assert_eq!(
        read_theme_css("night", &huge).unwrap_err().code(),
        SceneCode::BoundsBad
    );
    let mut many = root(None);
    for n in 0..=MAX_RULES {
        writeln!(many, ".fs-a-b{n} {{ color: #000 }}").expect("a string takes text");
    }
    assert_eq!(
        read_theme_css("night", &many).unwrap_err().code(),
        SceneCode::BoundsBad
    );
}

#[test]
fn a_value_of_the_wrong_kind_for_its_property_is_listed() {
    let css = format!(
        "{}.fs-a-b {{ color: bold; padding: #fff; background: var(--fs-space); opacity: 4px; border: 1px solid var(--fs-line) }}\n",
        root(None)
    );
    let read = read_theme_css("night", &css).expect("a theme");
    // `bold` is a keyword and `color` takes keywords: the keyword list is one global list (card K5: per-property keyword lists)
    assert_eq!(read.rules[0].declarations.len(), 2);
    assert_eq!(read.left_out.len(), 3);
    assert!(
        read.left_out
            .iter()
            .all(|l| l.why == LeftOutWhy::ValueNotInSubset)
    );
}

#[test]
fn scene_tokens_are_read_beside_the_ui_tokens_and_an_unknown_one_refuses_the_theme() {
    let css = root(None).replace(
        "}\n",
        "  --fs-scene-background: #000000;\n  --fs-scene-camera-fov: 60deg;\n  --fs-scene-post-effect: bloom;\n}\n",
    );
    let read = read_theme_css("night", &css).expect("a theme");
    assert_eq!(read.scene.iter().count(), 3);
    assert_eq!(read.tokens.missing().len(), 0);
    let bad = root(None).replace("}\n", "  --fs-scene-sparkle: 1;\n}\n");
    assert_eq!(
        read_theme_css("night", &bad).unwrap_err().code(),
        SceneCode::TokenUnknown
    );
    let plain = read_theme_css("night", &root(None)).expect("a theme");
    assert_eq!(plain.scene.iter().count(), 0);
}
