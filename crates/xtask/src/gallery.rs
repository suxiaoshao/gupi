//! Disposable development fixtures; never reads the user's Pi/Gupi configuration.
use crate::error::Result;
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
use crate::error::XtaskError;
use clap::{Args, Subcommand, ValueEnum};
use std::path::PathBuf;

#[cfg(any(target_os = "linux", target_os = "macos"))]
mod cleanup;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod launch;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod updates;

#[derive(Subcommand)]
pub enum GalleryCommand {
    /// Launch the isolated UI extension; exit with Cmd+Q when finished.
    Ui(UiArgs),
    /// Launch the offline runtime provider; files are retained after exit.
    Runtime(RuntimeArgs),
}
#[derive(Args)]
pub struct UiArgs {
    #[arg(long, default_value = "pi")]
    pi: String,
    #[arg(long)]
    no_build: bool,
    #[arg(long)]
    prepare_only: bool,
    #[arg(long)]
    keep: bool,
    /// Serve the update API and appcast locally for this Gallery.
    #[arg(long, value_enum, conflicts_with_all = ["prepare_only", "cleanup"])]
    updates: Option<UpdateScenario>,
    /// Remove only named, inactive owned fixtures; do not launch.
    #[arg(long, num_args = 1.., value_name = "ROOT_NAME")]
    cleanup: Vec<String>,
    /// Exclusion takes precedence over explicit cleanup selection.
    #[arg(long, value_name = "ROOT_NAME")]
    exclude: Vec<String>,
}
#[derive(Clone, Copy, ValueEnum)]
enum UpdateScenario {
    Available,
    Current,
    Unpublished,
    RateLimited,
    InvalidResponse,
    ConnectionDrop,
    DownloadFailed,
    SignatureMismatch,
}

#[derive(Args)]
pub struct RuntimeArgs {
    #[arg(long)]
    no_build: bool,
    #[arg(long)]
    prepare_only: bool,
    #[arg(long)]
    changes: bool,
    /// Load an already built Gupi into the standard Gallery app on macOS.
    #[arg(long, conflicts_with_all = ["no_build", "prepare_only"])]
    binary: Option<PathBuf>,
    /// Reuse the Gallery app in this private fixture directory.
    #[arg(long, requires = "binary")]
    fixture: Option<PathBuf>,
    /// Seed one unsent draft if the fixture has no conversation workspace.
    #[arg(long)]
    draft: Option<String>,
}
pub fn run(command: GalleryCommand) -> Result<()> {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        launch::run(command)
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let _ = command;
        Err(XtaskError::msg(
            "Gallery supports macOS and Linux only; Windows is not supported",
        ))
    }
}

#[cfg(target_os = "macos")]
pub fn record_runtime(
    binary: PathBuf,
    fixture: PathBuf,
    capture: &crate::performance::Capture<'_>,
) -> Result<()> {
    launch::runtime(
        RuntimeArgs {
            no_build: false,
            prepare_only: false,
            changes: true,
            binary: Some(binary),
            fixture: Some(fixture),
            draft: Some("baseline".into()),
        },
        Some(capture),
    )
}
