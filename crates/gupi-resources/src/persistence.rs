use std::fs;
#[cfg(unix)]
use std::fs::File;
use std::io;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;

pub fn read(path: &Path) -> io::Result<Option<Vec<u8>>> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

/// Atomically replace application-owned state. Callers serialize writes.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    fs::create_dir_all(parent(path)?)?;
    replace(path, bytes, None, || Ok(()))
}

pub(crate) fn write_pi_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    fs::create_dir_all(parent(path)?)?;
    write_pi_atomic_existing_parent(path, bytes, || Ok(()))
}

/// Keep Pi's symlink and the target's permissions. Stage beside the target so
/// replacement remains atomic even when the link crosses filesystems.
pub(crate) fn write_pi_atomic_existing_parent(
    path: &Path,
    bytes: &[u8],
    before_replace: impl FnOnce() -> io::Result<()>,
) -> io::Result<()> {
    let target = pi_target(path)?;
    let permissions = match fs::symlink_metadata(&target) {
        Ok(metadata) if metadata.is_file() => Some(metadata.permissions()),
        Ok(_) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "not a regular file",
            ));
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(error),
    };
    replace(&target, bytes, permissions, || {
        if pi_target(path)? != target {
            return Err(io::Error::other("configuration link changed during save"));
        }
        before_replace()
    })
}

// Follow the final link explicitly so a missing target can still be created in
// its existing directory, as when Pi opens the same path for writing.
fn pi_target(path: &Path) -> io::Result<PathBuf> {
    let mut path = path.to_path_buf();
    for _ in 0..40 {
        match fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.file_type().is_symlink() => {
                path = parent(&path)?.join(fs::read_link(&path)?);
                continue;
            }
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
        let name = path
            .file_name()
            .ok_or_else(|| io::Error::other("missing file name"))?;
        return Ok(parent(&path)?.canonicalize()?.join(name));
    }
    Err(io::Error::other("too many configuration symlinks"))
}

fn parent(path: &Path) -> io::Result<&Path> {
    path.parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .or_else(|| path.file_name().map(|_| Path::new(".")))
        .ok_or_else(|| io::Error::other("missing parent"))
}

fn replace(
    path: &Path,
    bytes: &[u8],
    permissions: Option<fs::Permissions>,
    before_replace: impl FnOnce() -> io::Result<()>,
) -> io::Result<()> {
    let parent = parent(path)?;
    let mut temp = tempfile::NamedTempFile::new_in(parent)?;
    temp.write_all(bytes)?;
    if let Some(permissions) = permissions {
        temp.as_file().set_permissions(permissions)?;
    }
    temp.as_file().sync_all()?;
    before_replace()?;
    temp.persist(path).map_err(|e| e.error)?;
    #[cfg(unix)]
    File::open(parent)?.sync_all()?;
    Ok(())
}

/// A backup is retained even if a later commit fails.
pub fn backup(path: &Path, bytes: &[u8]) -> io::Result<PathBuf> {
    let mut prefix = path
        .file_stem()
        .ok_or_else(|| io::Error::other("missing file name"))?
        .to_os_string();
    prefix.push("-backup-");
    let mut file = tempfile::Builder::new()
        .prefix(&prefix)
        .suffix(".toml")
        .tempfile_in(parent(path)?)?;
    file.write_all(bytes)?;
    file.as_file().sync_all()?;
    let (_, backup) = file.keep().map_err(|e| e.error)?;
    Ok(backup)
}
