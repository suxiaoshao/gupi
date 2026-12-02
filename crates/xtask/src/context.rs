use std::path::{Path, PathBuf};

use crate::error::{Result, XtaskError};

/// Release jobs run a prebuilt xtask from another job, so prefer the checkout that
/// contains the working directory over the path xtask was compiled from.
pub fn workspace_root() -> Result<PathBuf> {
    if let Ok(dir) = std::env::current_dir()
        && let Some(root) = find_checkout(&dir)
    {
        return Ok(root);
    }
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest_dir
        .ancestors()
        .nth(2)
        .map(Path::to_path_buf)
        .ok_or_else(|| XtaskError::msg("failed to resolve workspace root"))
}

fn find_checkout(dir: &Path) -> Option<PathBuf> {
    dir.ancestors()
        .find(|dir| {
            dir.join("Cargo.toml").is_file() && dir.join("crates/xtask/Cargo.toml").is_file()
        })
        .map(Path::to_path_buf)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checkout_is_found_from_any_directory_inside_it() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join("crates/xtask/src")).unwrap();
        std::fs::write(root.path().join("Cargo.toml"), "").unwrap();
        std::fs::write(root.path().join("crates/xtask/Cargo.toml"), "").unwrap();
        for dir in [root.path(), &root.path().join("crates/xtask/src")] {
            assert_eq!(find_checkout(dir).as_deref(), Some(root.path()));
        }
        let outside = tempfile::tempdir().unwrap();
        assert_eq!(find_checkout(outside.path()), None);
    }
}
