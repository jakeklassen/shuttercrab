//! Shuttercrab builds against its own copies of GPUI's Windows layer and its
//! Direct3D renderer (`vendor/gpui_platform_windows` and
//! `vendor/gpui_renderer_d3d11`, see `vendor/gpui_platform_windows/SHUTTERCRAB.md`).
//! When GPUI moves to newer crates than the copies, Cargo only warns that a
//! patch is unused and quietly builds the unpatched crate from crates.io
//! instead, so every fix in the copy would be lost with the build still
//! passing. These tests fail in that case: update the copies as
//! `SHUTTERCRAB.md` describes.

use std::path::Path;

/// The crates Shuttercrab carries a copy of, under `vendor/`.
const VENDORED: [&str; 2] = ["gpui_platform_windows", "gpui_renderer_d3d11"];

fn workspace_file(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("reading {}: {e}", path.display()))
}

/// The lockfile's entry for `name`: the lines after its name, up to the next
/// package.
fn locked<'a>(lock: &'a str, name: &str) -> Vec<&'a str> {
    let mut lines = lock.lines();
    let heading = format!(r#"name = "{name}""#);
    lines
        .by_ref()
        .find(|line| *line == heading)
        .unwrap_or_else(|| panic!("Cargo.lock has no {name}"));
    lines.take_while(|line| !line.is_empty()).collect()
}

#[test]
fn no_patch_goes_unused() {
    let lock = workspace_file("Cargo.lock");
    assert!(
        !lock.contains("[[patch.unused]]"),
        "a [patch.crates-io] entry is unused (see [[patch.unused]] in Cargo.lock); \
         update the copies in vendor/ as vendor/gpui_platform_windows/SHUTTERCRAB.md describes"
    );
}

#[test]
fn gpui_windows_crates_are_the_vendored_copies() {
    let lock = workspace_file("Cargo.lock");
    for name in VENDORED {
        let entry = locked(&lock, name);
        assert!(
            !entry.iter().any(|line| line.starts_with("source = ")),
            "{name} comes from a registry, not vendor/{name}; \
             update the copy as vendor/gpui_platform_windows/SHUTTERCRAB.md describes"
        );

        let manifest = workspace_file(&format!("vendor/{name}/Cargo.toml"));
        let vendored = manifest
            .lines()
            .find_map(|line| line.strip_prefix("version = "))
            .unwrap_or_else(|| panic!("vendor/{name}/Cargo.toml has no version"));
        let locked = entry
            .iter()
            .find_map(|line| line.strip_prefix("version = "))
            .unwrap_or_else(|| panic!("Cargo.lock's {name} has no version"));
        assert_eq!(
            locked, vendored,
            "Cargo.lock and vendor/{name} disagree on the version"
        );
    }
}
