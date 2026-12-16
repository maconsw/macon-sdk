//! The rules of `API-POLICY.md` that the compiler does not enforce.

use std::fs;
use std::path::{Path, PathBuf};

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The `.rs` files directly in `dir` of this crate (at least one).
fn sources(dir: &str) -> Vec<PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(dir);
    let files: Vec<_> = fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
        .collect();
    assert!(!files.is_empty(), "no sources in {}", dir.display());
    files
}

/// Examples share the dependencies of this package, so the compiler would accept a direct `macon_ui` import.
#[test]
fn examples_use_only_the_sdk() {
    for file in sources("examples") {
        let text = read(&file);
        for upstream in ["macon_ui", "macon_engine"] {
            assert!(
                !text.contains(upstream),
                "{} names {upstream}",
                file.display()
            );
        }
    }
}

#[test]
fn upstream_items_are_re_exported_by_name() {
    for file in sources("src") {
        for line in read(&file).lines() {
            assert!(
                !(line.starts_with("pub use ") && line.contains('*')),
                "{}: glob re-export `{line}`",
                file.display()
            );
        }
    }
}

/// Moving a pin must also move the compatibility table.
#[test]
fn the_compatibility_table_names_the_locked_commits() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let lock = read(&root.join("Cargo.lock"));
    let policy = read(&root.join("API-POLICY.md"));
    for name in ["macon-ui", "macon-engine"] {
        let source = format!("source = \"git+https://github.com/maconsw/{name}?rev=");
        let commit = lock
            .lines()
            .find(|line| line.starts_with(&source))
            .and_then(|line| line.trim_end_matches('"').rsplit('#').next())
            .unwrap_or_else(|| panic!("{name} is not locked to a commit"));
        assert!(
            policy.contains(commit),
            "API-POLICY.md does not list {name} {commit}"
        );
    }
}
