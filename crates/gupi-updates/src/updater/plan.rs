use super::appcast::InstallerSignature;
use super::locked_file::LockedFile;
use std::io;
use std::io::Read;
use std::path::Path;

pub const CLEANUP_ARGUMENT: &str = "--gupi-cleanup-update";

// Passed over a private stdin pipe, never a globally writable command file.
#[derive(serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InstallPlan {
    pub parent: u32,
    pub installer: std::path::PathBuf,
    pub executable: std::path::PathBuf,
    pub log: std::path::PathBuf,
    pub failure_message: String,
    pub(super) signature: InstallerSignature,
}
impl InstallPlan {
    pub fn with_verified_installer<T>(
        &self,
        install: impl FnOnce(&Path) -> io::Result<T>,
    ) -> io::Result<T> {
        let public_key = super::windows::update_public_key().map_err(io::Error::other)?;
        self.verify_and_install(public_key, install)
    }

    fn verify_and_install<T>(
        &self,
        public_key: &str,
        install: impl FnOnce(&Path) -> io::Result<T>,
    ) -> io::Result<T> {
        let mut installer = LockedFile::open(&self.installer)?;
        let length = installer.file.metadata()?.len();
        if length != self.signature.length {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "MSI length does not match the update manifest",
            ));
        }
        let mut bytes = Vec::new();
        bytes
            .try_reserve_exact(usize::try_from(length).map_err(io::Error::other)?)
            .map_err(io::Error::other)?;
        installer
            .file
            .by_ref()
            .take(length)
            .read_to_end(&mut bytes)?;
        self.signature.verify(public_key, &bytes)?;
        drop(bytes);
        // Keep the file and pathname locked for the entire installer invocation.
        install(&installer.path)
    }
}

#[cfg(test)]
mod tests;
