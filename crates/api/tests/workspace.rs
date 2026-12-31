//! Plan 1, Task 1 (Issue #2): the workspace layout and toolchain. PRD-001 NFR-6.

use std::path::PathBuf;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read_toml(name: &str) -> toml::Table {
    let text = std::fs::read_to_string(repo_root().join(name))
        .unwrap_or_else(|e| panic!("{name} at the repo root: {e}"));
    text.parse().unwrap()
}

// AC-4
#[test]
fn workspace_has_core_scraper_and_api() {
    let manifest = read_toml("Cargo.toml");
    let mut members: Vec<&str> = manifest["workspace"]["members"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m.as_str().unwrap())
        .collect();
    members.sort();

    assert_eq!(members, ["crates/api", "crates/core", "crates/scraper"]);
    for member in members {
        assert!(
            repo_root().join(member).join("Cargo.toml").is_file(),
            "{member}/Cargo.toml is missing"
        );
    }
}

// AC-5
#[test]
fn toolchain_is_stable_with_rustfmt_and_clippy() {
    let toolchain = read_toml("rust-toolchain.toml");
    let section = &toolchain["toolchain"];

    assert_eq!(section["channel"].as_str(), Some("stable"));
    let components: Vec<&str> = section["components"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c.as_str().unwrap())
        .collect();
    assert!(
        components.contains(&"rustfmt"),
        "components: {components:?}"
    );
    assert!(components.contains(&"clippy"), "components: {components:?}");
}
