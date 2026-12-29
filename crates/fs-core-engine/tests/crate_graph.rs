//! Graph row of the engine contract crate: it depends on `fs-core-code` and `fs-core-value` only (no contract, sources or kit crate, no component crate, no
//! Blinc, no wire, no async runtime). Read from the manifest, so a new dependency line shows up at once.
//!
//! Pattern: Example-based manifest scan; mutant: add `fs-rpc` to `[dependencies]` -> red.
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::fs;

/// The only dependencies the engine contract crate may have.
const ALLOWED: [&str; 2] = ["fs-core-code", "fs-core-value"];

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
fn the_contract_crate_depends_on_fs_core_code_only() {
    let manifest = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")).unwrap();
    assert_eq!(forbidden(&manifest), Vec::<String>::new());
}

#[test]
fn the_scan_sees_a_forbidden_name() {
    let manifest = "[dependencies]\nfs-core-code = \"1\"\nfs-core-engine-host = { path = \"c\" }\nfs-components-core = \"1\"\nblinc-core = \"2\"\nfs-rpc = \"1\"\n[dev-dependencies]\ntokio = \"1\"\n";
    assert_eq!(
        forbidden(manifest),
        [
            "fs-core-engine-host",
            "fs-components-core",
            "blinc-core",
            "fs-rpc",
            "tokio"
        ]
    );
}
