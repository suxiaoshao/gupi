//! `gupi-appcast --dist <dir> --version <x.y.z> --repository <owner/repo>`
//!
//! Signs the packages listed in `<dir>/SHA256SUMS` and writes their appcasts next to them.
//! Reads `GUPI_UPDATE_PUBLIC_KEY` and either `GUPI_UPDATE_KEY_FILE` or
//! `GUPI_UPDATE_PRIVATE_KEY`.

use std::{env, fs, path::PathBuf, process::ExitCode};

use gupi_appcast::{Error, Result, public_key, signing_key, valid_repository, write_appcasts};

const USAGE: &str = "usage: gupi-appcast --dist <dir> --version <x.y.z> --repository <owner/repo>";

struct Args {
    dist: PathBuf,
    version: String,
    repository: String,
}

fn parse(mut argv: impl Iterator<Item = String>) -> Result<Args> {
    let (mut dist, mut version, mut repository) = (None, None, None);
    while let Some(flag) = argv.next() {
        let slot = match flag.as_str() {
            "--dist" => &mut dist,
            "--version" => &mut version,
            "--repository" => &mut repository,
            _ => {
                return Err(Error::Invalid(format!(
                    "unexpected argument {flag}\n{USAGE}"
                )));
            }
        };
        let value = argv
            .next()
            .ok_or_else(|| Error::Invalid(format!("{flag} needs a value\n{USAGE}")))?;
        if slot.replace(value).is_some() {
            return Err(Error::Invalid(format!("{flag} given twice")));
        }
    }
    let missing = || Error::Invalid(USAGE.to_owned());
    let version = version.ok_or_else(missing)?;
    let repository = repository.ok_or_else(missing)?;
    if version.is_empty() || !version.chars().all(|c| c.is_ascii_digit() || c == '.') {
        return Err(Error::Invalid(format!("invalid version {version}")));
    }
    if !valid_repository(&repository) {
        return Err(Error::Invalid(format!("invalid repository {repository}")));
    }
    Ok(Args {
        dist: dist.ok_or_else(missing)?.into(),
        version,
        repository,
    })
}

fn run() -> Result<Vec<String>> {
    let args = parse(env::args().skip(1))?;
    let public = env::var("GUPI_UPDATE_PUBLIC_KEY")
        .ok()
        .filter(|key| !key.trim().is_empty())
        .ok_or_else(|| Error::Invalid("GUPI_UPDATE_PUBLIC_KEY is not set".into()))?;
    let public = public_key(&public)?;
    let secret = match env::var_os("GUPI_UPDATE_KEY_FILE") {
        Some(path) => fs::read_to_string(path)?,
        None => env::var("GUPI_UPDATE_PRIVATE_KEY").map_err(|_| {
            Error::Invalid(
                "signed updates require GUPI_UPDATE_PRIVATE_KEY or GUPI_UPDATE_KEY_FILE".into(),
            )
        })?,
    };
    let key = signing_key(&secret, &public)?;
    write_appcasts(&args.dist, &args.version, &args.repository, &key)
}

fn main() -> ExitCode {
    match run() {
        Ok(feeds) => {
            for feed in feeds {
                println!("{feed}");
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("gupi-appcast: {error}");
            ExitCode::FAILURE
        }
    }
}
