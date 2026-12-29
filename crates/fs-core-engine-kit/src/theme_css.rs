//! The one reader of a theme written as CSS: the tokens, the part rules of the defined subset, and what it leaves out.
//!
//! Pattern: Adapter (the foreign `cssparser` behind one function) + Report (a left-out list instead of a guess). A theme is CSS. It has a
//! `:root` block with every `--fs-` custom property that is a token of the contract (an unknown one refuses the whole theme, a missing one
//! refuses it as `look-unsupported`), and rules whose selector is ONE class `.fs-<block>-<part>` with properties of a fixed list
//! ([`ALLOWED_PROPERTIES`], data). Everything else is returned in `left_out` with its reason: a CSS engine takes the CSS as it is, an engine
//! with no CSS (Bevy, a terminal) takes the tokens and the part rules and shows one partial notice for the left-out list. No guessing, no
//! fallback colour.
//!
//! Written with AI help (Claude Sonnet 5.5).

use cssparser::{ParseError, Parser, Token};
use fs_core_engine_contract::{SceneCode, SceneRefusal, TokenSet, refuse};

/// The properties a part rule may carry, kept as data. Layout (width, gap, alignment, overflow) is the drawer's, never a theme's.
pub const ALLOWED_PROPERTIES: [&str; 13] = [
    "color",
    "background",
    "border",
    "border-top",
    "border-bottom",
    "border-left",
    "border-right",
    "border-radius",
    "padding",
    "font-size",
    "font-weight",
    "text-decoration",
    "opacity",
];

/// The prefix of a token custom property.
const TOKEN_PREFIX: &str = "--fs-";

/// One rule of the defined subset: a part class and its declarations in the order written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartRule {
    /// The class without the dot (`fs-<block>-<part>`).
    pub class: String,
    /// The `(property, value)` pairs that are in [`ALLOWED_PROPERTIES`].
    pub declarations: Vec<(String, String)>,
}

/// Why something was left out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum LeftOutWhy {
    /// The selector is not one `.fs-<block>-<part>` class (a descendant, a pseudo-class, an element, a list).
    SelectorNotInSubset,
    /// The property is not in [`ALLOWED_PROPERTIES`].
    PropertyNotInSubset,
}

/// One thing the reader did not take: the selector (or `selector { property }`) as written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeftOut {
    /// What was left out, as written.
    pub what: String,
    /// Why.
    pub why: LeftOutWhy,
}

/// What a theme says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThemeRead {
    /// The tokens (every token of the contract).
    pub tokens: TokenSet,
    /// The part rules of the subset.
    pub rules: Vec<PartRule>,
    /// What was left out; an engine with no CSS shows one partial notice for a non-empty list.
    pub left_out: Vec<LeftOut>,
}

type Block = Vec<(String, String)>;

/// Reads the theme `css`.
///
/// # Errors
/// `token-unknown` for a `--fs-` property that is no token, `token-value-bad` for a value not of its kind (the theme is refused whole),
/// `look-unsupported` (with `look`) when a token is missing or the text is not CSS.
pub fn read_theme_css(look: &str, css: &str) -> Result<ThemeRead, SceneRefusal> {
    let not_css = || refuse(SceneCode::LookUnsupported).with_text("look", look);
    let mut parser = Parser::new(css);
    let mut root: Block = Vec::new();
    let mut rules = Vec::new();
    let mut left_out = Vec::new();
    while !parser.is_exhausted() {
        // whitespace and comments before a rule are not part of its selector
        parser.skip_whitespace();
        let start = parser.position();
        let mut found = false;
        while let Ok(token) = parser.next() {
            if matches!(token, Token::CurlyBracketBlock) {
                found = true;
                break;
            }
        }
        if !found {
            break;
        }
        let selector = parser
            .slice_from(start)
            .trim_end_matches('{')
            .trim()
            .to_owned();
        let block = parser
            .parse_nested_block(declarations)
            .map_err(|_| not_css())?;
        if selector == ":root" {
            root.extend(block);
        } else if let Some(class) = part_class(&selector) {
            let (kept, dropped): (Block, Block) = block
                .into_iter()
                .partition(|(property, _)| ALLOWED_PROPERTIES.contains(&property.as_str()));
            left_out.extend(dropped.into_iter().map(|(property, _)| LeftOut {
                what: format!("{selector} {{ {property} }}"),
                why: LeftOutWhy::PropertyNotInSubset,
            }));
            rules.push(PartRule {
                class,
                declarations: kept,
            });
        } else {
            left_out.push(LeftOut {
                what: selector,
                why: LeftOutWhy::SelectorNotInSubset,
            });
        }
    }
    let pairs: Vec<(&str, &str)> = root
        .iter()
        .filter_map(|(name, value)| {
            name.strip_prefix(TOKEN_PREFIX)
                .map(|word| (word, value.as_str()))
        })
        .collect();
    let tokens = TokenSet::from_pairs(pairs)?;
    if !tokens.missing().is_empty() {
        return Err(not_css());
    }
    Ok(ThemeRead {
        tokens,
        rules,
        left_out,
    })
}

/// The class of a selector that is exactly one `.fs-<block>-<part>` class.
fn part_class(selector: &str) -> Option<String> {
    let class = selector.strip_prefix('.')?;
    let rest = class.strip_prefix("fs-")?;
    let kebab = |s: &str| {
        !s.is_empty()
            && s.split('-').all(|w| {
                !w.is_empty()
                    && w.bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
            })
    };
    (kebab(rest) && rest.contains('-')).then(|| class.to_owned())
}

/// The declarations of one block: `(property, value)` as written, the value without its closing `;`.
fn declarations(block: &mut Parser<'_>) -> Result<Block, ParseError<()>> {
    let mut out = Vec::new();
    while !block.is_exhausted() {
        let property = match block.next() {
            Ok(Token::Ident(name)) => name.to_string(),
            Ok(_) => continue,
            Err(_) => break,
        };
        block.expect_colon().map_err(ParseError::from)?;
        let start = block.position();
        while let Ok(token) = block.next_including_whitespace() {
            if matches!(token, Token::Semicolon) {
                break;
            }
        }
        let value = block.slice_from(start).trim_end_matches(';').trim();
        out.push((property, value.to_owned()));
    }
    Ok(out)
}
