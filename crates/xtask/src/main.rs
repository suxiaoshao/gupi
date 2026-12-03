mod bundle;
mod cli;
mod cmd;
mod context;
mod error;
mod gallery;
#[cfg(target_os = "macos")]
mod icons;
mod manifest;
mod performance;
mod release;
mod updater;
mod winget;

use clap::Parser;
use tracing::{Level, event, level_filters::LevelFilter};
use tracing_subscriber::{Layer, fmt, layer::SubscriberExt, util::SubscriberInitExt};

fn main() {
    tracing_subscriber::registry()
        .with(
            fmt::layer()
                .with_timer(fmt::time::LocalTime::rfc_3339())
                .event_format(fmt::format().pretty())
                .with_filter(LevelFilter::INFO),
        )
        .init();

    let cli = cli::Cli::parse();
    let result = match cli.command {
        cli::Commands::Bundle(args) => bundle::run(args),
        cli::Commands::Gallery { command } => gallery::run(command),
        cli::Commands::Icons => {
            #[cfg(target_os = "macos")]
            {
                icons::run()
            }
            #[cfg(not(target_os = "macos"))]
            {
                Err(error::XtaskError::msg(
                    "Icon generation requires macOS and Xcode Icon Composer",
                ))
            }
        }
        cli::Commands::Performance { command } => performance::run(command),
        cli::Commands::Release { command } => release::run(command),
        cli::Commands::Updater { command } => updater::run(command),
        cli::Commands::Winget(args) => winget::run(args),
    };

    if let Err(err) = result {
        event!(Level::ERROR, "{err}");
        std::process::exit(1);
    }
}
