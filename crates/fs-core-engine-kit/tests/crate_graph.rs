//! Graph row of the kit: it depends on the engine contract only (no host, no engine crate, no component crate, no Blinc, no wire, no
//! async runtime), and it is a dev-only crate: no contract crate lists it as a normal dependency (the contract's own graph row forbids it).
//!
//! Pattern: Example-based manifest scan; mutant: add `fs-rpc` to `[dependencies]` -> red.
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::fs;

/// The only dependencies the kit may have: the contract, and the one foreign CSS parser the theme reader wraps (no host, no engine crate, no
/// component crate, no Blinc, no wire, no async runtime).
const ALLOWED: [&str; 2] = ["fs-core-engine-contract", "cssparser"];

fn dependency_names(manifest: &str) -> Vec<String> {
    let mut inside = false;
    let mut names = Vec::new();
    for line in manifest.lines() {
        if line.starts_with('[') {
            inside = line.contains("dependencies");
        } else if inside && !line.trim_start().starts_with('#') {
            names.extend(line.split_once('=').map(|(name, _)| name.trim().to_owned()));
        }
    }
    names.retain(|name| !name.is_empty());
    names
}

fn forbidden(manifest: &str) -> Vec<String> {
    dependency_names(manifest)
        .into_iter()
        .filter(|n| !ALLOWED.contains(&n.as_str()))
        .collect()
}

#[test]
fn the_kit_depends_on_the_engine_contract_only() {
    let manifest = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")).unwrap();
    assert_eq!(forbidden(&manifest), Vec::<String>::new());
}

#[test]
fn the_scan_sees_a_forbidden_name() {
    let manifest = "[dependencies]\nfs-core-engine-contract = \"1\"\nfs-rpc = \"1\"\n[dev-dependencies]\ntokio = \"1\"\n";
    assert_eq!(forbidden(manifest), ["fs-rpc", "tokio"]);
}
