//! Shared helpers for Advent of Code 2026 solutions.
//!
//! Kept deliberately minimal: add a helper here only when a second day
//! actually needs it.

use std::fs;
use std::path::{Path, PathBuf};

/// Repository root, derived from this crate's location on disk, so input
/// paths resolve the same no matter where `cargo run` is invoked.
fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("`common` crate lives directly under the repository root")
        .to_path_buf()
}

/// Reads a puzzle input file, e.g. `common::read_input("inputs/day01.txt")`.
pub fn read_input(rel_path: impl AsRef<Path>) -> std::io::Result<String> {
    fs::read_to_string(repo_root().join(rel_path))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_relative_to_repo_root() {
        assert!(read_input("Cargo.toml").unwrap().contains("[workspace]"));
    }
}
