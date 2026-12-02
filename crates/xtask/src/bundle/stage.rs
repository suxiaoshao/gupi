//! Unsigned macOS bundle handoff between the build and signing runners.

use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::fs::{self, File};
use std::os::unix::fs::symlink;
use std::path::{Component, Path, PathBuf};

use crate::error::{Result, XtaskError};

pub(super) fn stage_archive(project_dir: &Path, target: &str) -> PathBuf {
    project_dir
        .join("dist/stage")
        .join(target)
        .join("Gupi.app.tar")
}

pub(super) fn write_stage(app_path: &Path, archive: &Path) -> Result<()> {
    let name = app_path
        .file_name()
        .ok_or_else(|| XtaskError::msg("app bundle has no name"))?;
    if let Some(parent) = archive.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut builder = tar::Builder::new(File::create(archive)?);
    builder.follow_symlinks(false);
    builder.append_dir_all(name, app_path)?;
    builder.into_inner()?.sync_all()?;
    Ok(())
}

/// Unpack into fresh staging and require all paths and symlinks to stay inside the app.
pub(super) fn read_stage(archive: &Path, destination: &Path, app_name: &OsStr) -> Result<PathBuf> {
    let mut archive = tar::Archive::new(File::open(archive)?);
    archive.set_overwrite(false);
    let mut entries = BTreeSet::new();
    let mut links = Vec::new();
    let mut has_root = false;
    for entry in archive.entries()? {
        let mut entry = entry?;
        let path = entry.path()?;
        let mut components = path.components();
        if components.next() != Some(Component::Normal(app_name))
            || components.any(|part| !matches!(part, Component::Normal(_)))
        {
            return Err(XtaskError::msg(format!("unexpected staged path {path:?}")));
        }
        let path: PathBuf = path.components().collect();
        if !entries.insert(path.clone()) {
            return Err(XtaskError::msg(format!("duplicate staged path {path:?}")));
        }

        let kind = entry.header().entry_type();
        if path == Path::new(app_name) {
            has_root = kind.is_dir();
        }
        if kind.is_symlink() && path != Path::new(app_name) {
            let target = entry
                .link_name()?
                .ok_or_else(|| XtaskError::msg(format!("missing link target for {path:?}")))?;
            if !relative_link_stays_inside_app(&path, &target) {
                return Err(XtaskError::msg(format!(
                    "staged link leaves the app: {path:?}"
                )));
            }
            links.push((path, target.into_owned()));
        } else if !(kind.is_file() || kind.is_dir()) || !entry.unpack_in(destination)? {
            return Err(XtaskError::msg(format!("invalid staged entry {path:?}")));
        }
    }
    if !has_root {
        return Err(XtaskError::msg(
            "staged archive does not contain an app directory",
        ));
    }

    // Keep symlinks out of the tree while writing files, and then verify their resolved targets.
    let link_paths: BTreeSet<&Path> = links.iter().map(|(path, _)| path.as_path()).collect();
    for (path, target) in &links {
        if path
            .ancestors()
            .skip(1)
            .any(|parent| link_paths.contains(parent))
        {
            return Err(XtaskError::msg(format!(
                "staged link has a symlink parent: {path:?}"
            )));
        }
        let full_path = destination.join(path);
        fs::create_dir_all(
            full_path
                .parent()
                .expect("validated staged path has a parent"),
        )?;
        symlink(target, full_path)?;
    }
    let app = destination.join(app_name);
    let root = app.canonicalize()?;
    for (path, _) in links {
        if !destination.join(&path).canonicalize()?.starts_with(&root) {
            return Err(XtaskError::msg(format!(
                "staged link leaves the app: {path:?}"
            )));
        }
    }
    Ok(app)
}

fn relative_link_stays_inside_app(path: &Path, target: &Path) -> bool {
    let mut depth = path.components().count() - 1;
    for part in target.components() {
        match part {
            Component::Normal(_) => depth += 1,
            Component::CurDir => {}
            Component::ParentDir if depth > 1 => depth -= 1,
            _ => return false,
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt as _;

    #[test]
    fn staged_app_round_trips_framework_links_and_executable_bits() {
        let source = tempfile::tempdir().unwrap();
        let app = source.path().join("Gupi.app");
        let framework = app.join("Contents/Frameworks/Sparkle.framework");
        fs::create_dir_all(framework.join("Versions/B")).unwrap();
        let binary = framework.join("Versions/B/Sparkle");
        fs::write(&binary, b"mach-o").unwrap();
        fs::set_permissions(&binary, fs::Permissions::from_mode(0o755)).unwrap();
        symlink("B", framework.join("Versions/Current")).unwrap();
        symlink("Versions/Current/Sparkle", framework.join("Sparkle")).unwrap();

        let output = tempfile::tempdir().unwrap();
        let archive = stage_archive(output.path(), "aarch64-apple-darwin");
        write_stage(&app, &archive).unwrap();
        let destination = output.path().join("unpacked");
        fs::create_dir(&destination).unwrap();
        let app = read_stage(&archive, &destination, OsStr::new("Gupi.app")).unwrap();
        let framework = app.join("Contents/Frameworks/Sparkle.framework");
        assert_eq!(
            fs::read_link(framework.join("Versions/Current")).unwrap(),
            Path::new("B")
        );
        let binary = framework.join("Sparkle");
        assert_eq!(fs::read(&binary).unwrap(), b"mach-o");
        assert_eq!(
            binary.metadata().unwrap().permissions().mode() & 0o777,
            0o755
        );
    }

    #[test]
    fn signing_input_rejects_a_link_to_a_file_outside_the_app() {
        let directory = tempfile::tempdir().unwrap();
        let app = directory.path().join("Gupi.app");
        fs::create_dir(&app).unwrap();
        let outside = directory.path().join("ordinary.txt");
        fs::write(&outside, "outside").unwrap();
        symlink(&outside, app.join("Outside.txt")).unwrap();
        let archive = directory.path().join("stage.tar");
        write_stage(&app, &archive).unwrap();
        let destination = directory.path().join("unpacked");
        fs::create_dir(&destination).unwrap();
        let error = read_stage(&archive, &destination, OsStr::new("Gupi.app")).unwrap_err();
        assert!(error.to_string().contains("staged link leaves the app"));
    }
}
