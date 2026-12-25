//! The deny row: no crate of the old families (`fs-kernel-*`, `fs-lib-*`) is in the dependency tree of this repository (a repo of the new core
//! holds no crate of the frozen old families). Read from `Cargo.lock`, so a transitive dependency shows up too.
//!
//! Pattern: Example-based lock scan; mutant: a lock with `fs-kernel-types` in it is red.
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::fs;

fn old_family(lock: &str) -> Vec<String> {
    lock.lines()
        .filter_map(|line| line.strip_prefix("name = \""))
        .filter_map(|rest| rest.strip_suffix('"'))
        .filter(|name| name.starts_with("fs-kernel-") || name.starts_with("fs-lib-"))
        .map(str::to_owned)
        .collect()
}

#[test]
fn no_crate_of_the_old_families_is_in_the_lock() {
    let lock =
        fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../Cargo.lock")).unwrap();
    assert_eq!(old_family(&lock), Vec::<String>::new());
}

#[test]
fn the_scan_sees_an_old_crate_and_a_lib() {
    let lock = "[[package]]\nname = \"serde\"\n\n[[package]]\nname = \"fs-kernel-types\"\n\n[[package]]\nname = \"fs-lib-tiles\"\n";
    assert_eq!(old_family(lock), ["fs-kernel-types", "fs-lib-tiles"]);
}
