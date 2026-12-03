use crate::{
    cli::UpdaterCommand,
    context::workspace_root,
    error::{Result, XtaskError},
};
use base64::{Engine, prelude::BASE64_STANDARD};
use ed25519_dalek::SigningKey;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

pub fn run(command: UpdaterCommand) -> Result<()> {
    match command {
        UpdaterCommand::Prepare { platform } => {
            println!("{}", sdk(&workspace_root()?, &platform)?.display());
        }
        UpdaterCommand::Keygen { output } => {
            let mut seed = [0; 32];
            getrandom::fill(&mut seed)
                .map_err(|_| XtaskError::msg("system random source failed"))?;
            let key = SigningKey::from_bytes(&seed);
            let mut options = fs::OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600);
            }
            let mut file = options.open(output)?;
            writeln!(file, "{}", BASE64_STANDARD.encode(key.as_bytes()))?;
            println!("{}", BASE64_STANDARD.encode(key.verifying_key().as_bytes()));
        }
    }
    Ok(())
}

pub fn public_key() -> Result<Option<String>> {
    std::env::var("GUPI_UPDATE_PUBLIC_KEY")
        .ok()
        .filter(|key| !key.trim().is_empty())
        .map(|key| {
            gupi_appcast::public_key(&key).map_err(|error| XtaskError::msg(error.to_string()))
        })
        .transpose()
}

pub fn sdk(root: &Path, platform: &str) -> Result<PathBuf> {
    let (name, url, hash) = match platform {
        "macos" => (
            "Sparkle-2.10.1",
            "https://github.com/sparkle-project/Sparkle/releases/download/2.10.1/Sparkle-2.10.1.tar.xz",
            "1a856d2a9edb8e628de88121d7be04cf0e2167f8641650b78fca00b14244cf27",
        ),
        "windows" => (
            "WinSparkle-0.9.4",
            "https://github.com/vslavik/winsparkle/releases/download/v0.9.4/WinSparkle-0.9.4.zip",
            "6037df37fc263bd1650a1c4949681a9d40ffe991d01f35892a406cb5d103c976",
        ),
        _ => return Err(XtaskError::msg("updater platform must be macos or windows")),
    };
    let cache = root.join("target/updater");
    let archive = pinned_download(&cache, url, hash)?;
    let unpacked = cache.join(name);
    if !unpacked.join(".verified").is_file() {
        if unpacked.exists() {
            fs::remove_dir_all(&unpacked)?;
        }
        fs::create_dir_all(&unpacked)?;
        crate::cmd::run_cmd_os(
            "tar",
            &[
                "-xf".as_ref(),
                archive.as_os_str(),
                "-C".as_ref(),
                unpacked.as_os_str(),
            ],
            None,
        )?;
        fs::write(unpacked.join(".verified"), hash)?;
    }
    Ok(unpacked)
}

/// Downloads `url` into `cache` once and returns it after checking its SHA-256.
pub(crate) fn pinned_download(cache: &Path, url: &str, hash: &str) -> Result<PathBuf> {
    fs::create_dir_all(cache)?;
    let archive = cache.join(url.rsplit('/').next().unwrap());
    if !archive.is_file() {
        let download = tempfile::NamedTempFile::new_in(cache)?;
        crate::cmd::run_cmd_os(
            "curl",
            &[
                "--fail".as_ref(),
                "--location".as_ref(),
                "--silent".as_ref(),
                "--show-error".as_ref(),
                "--proto".as_ref(),
                "=https".as_ref(),
                "--max-time".as_ref(),
                "180".as_ref(),
                "--output".as_ref(),
                download.path().as_os_str(),
                url.as_ref(),
            ],
            None,
        )?;
        if crate::release::sha256(download.path())? != hash {
            return Err(XtaskError::msg(format!("{url}: checksum mismatch")));
        }
        download
            .persist(&archive)
            .map_err(|error| XtaskError::msg(error.to_string()))?;
    }
    if crate::release::sha256(&archive)? != hash {
        return Err(XtaskError::msg(format!(
            "{}: cached download checksum mismatch",
            archive.display()
        )));
    }
    Ok(archive)
}
