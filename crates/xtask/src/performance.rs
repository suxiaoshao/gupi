//! Record repeatable macOS Runtime Gallery runs and compare their trace metrics.
use std::{
    fs::File,
    io::{BufWriter, Write as _},
    path::{Path, PathBuf},
};

use clap::Subcommand;

use crate::error::{Result, XtaskError};

#[cfg(target_os = "macos")]
mod record;
mod summary;

#[derive(Subcommand)]
pub enum PerformanceCommand {
    /// Run the offline changes fixture once for each listed run name.
    Record {
        #[arg(long)]
        directory: PathBuf,
        #[arg(long)]
        binary: PathBuf,
        #[arg(required = true)]
        runs: Vec<String>,
    },
    /// Save the wall times (Unix milliseconds) reported by the scroll action.
    MarkScroll {
        run: PathBuf,
        start_ms: u64,
        delivered_ms: u64,
        #[arg(long, default_value_t = 1000)]
        window_ms: u64,
    },
    /// Print metrics and sample standard deviations as JSON.
    Summarize {
        #[arg(required = true)]
        runs: Vec<PathBuf>,
        #[arg(long)]
        scroll_ms: Option<u64>,
    },
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(super) struct Capture<'a> {
    pub trace: &'a Path,
    #[cfg(target_os = "macos")]
    pub samples: &'a Path,
}

pub fn run(command: PerformanceCommand) -> Result<()> {
    match command {
        PerformanceCommand::Record {
            directory,
            binary,
            runs,
        } => {
            #[cfg(target_os = "macos")]
            return record::run(&directory, &binary, &runs);
            #[cfg(not(target_os = "macos"))]
            {
                let _ = (directory, binary, runs);
                Err(XtaskError::msg("Performance recording requires macOS"))
            }
        }
        PerformanceCommand::MarkScroll {
            run,
            start_ms,
            delivered_ms,
            window_ms,
        } => mark_scroll(&run, start_ms, delivered_ms, window_ms),
        PerformanceCommand::Summarize { runs, scroll_ms } => summary::run(&runs, scroll_ms),
    }
}

fn mark_scroll(run: &Path, start_ms: u64, delivered_ms: u64, window_ms: u64) -> Result<()> {
    let end_ms = start_ms
        .checked_add(window_ms)
        .filter(|&end| start_ms <= delivered_ms && delivered_ms <= end && window_ms > 0)
        .ok_or_else(|| XtaskError::msg("Invalid scroll timestamps"))?;
    let ns = |ms: u64| {
        ms.checked_mul(1_000_000)
            .ok_or_else(|| XtaskError::msg("Invalid wall timestamp"))
    };
    let mut output = BufWriter::new(File::create_new(run.join("scroll.jsonl"))?);
    writeln!(
        output,
        "{}",
        serde_json::json!({"wall_ns": ns(start_ms)?, "target": [700, 460], "pages": 1, "direction": "up"})
    )?;
    writeln!(
        output,
        "{}",
        serde_json::json!({"wall_ns": ns(end_ms)?, "delivery_returned_ns": ns(delivered_ms)?})
    )?;
    output.flush()?;
    Ok(())
}

pub(super) fn decode_error(error: serde_json::Error) -> XtaskError {
    XtaskError::msg(format!("Invalid performance data: {error}"))
}
