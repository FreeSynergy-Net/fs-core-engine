//! Graph row of the theme crate: it depends on the engine contract, the one CSS parser and the TOML reader only (no host, no engine crate, no component crate,
//! no Blinc, no wire, no async runtime).
//!
//! Pattern: Example-based manifest scan; mutant: add `fs-rpc` to `[dependencies]` -> red.

use std::fs;

/// The only dependencies the theme crate may have.
const ALLOWED: [&str; 3] = ["fs-core-engine-contract", "cssparser", "toml"];

#[test]
fn the_theme_crate_depends_on_the_contract_and_the_css_parser_only() {
    let manifest =
        fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")).expect("manifest");
    let mut inside = false;
    let mut names = Vec::new();
    for line in manifest.lines() {
        if line.starts_with('[') {
            inside = line == "[dependencies]";
        } else if inside && !line.trim_start().starts_with('#') {
            names.extend(line.split_once('=').map(|(name, _)| name.trim().to_owned()));
        }
    }
    let stray: Vec<&String> = names
        .iter()
        .filter(|n| !ALLOWED.contains(&n.as_str()))
        .collect();
    assert_eq!(stray, Vec::<&String>::new());
}
