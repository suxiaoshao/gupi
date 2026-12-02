//! Sparkle/WinSparkle appcasts for a verified set of Gupi release packages.
//!
//! The release workflow runs this crate's binary, built in a job that compiles nothing
//! else, as the only step that holds the update private key.

use std::{
    collections::BTreeMap,
    fmt, fs,
    io::{self, Read},
    path::Path,
};

use base64::{Engine, prelude::BASE64_STANDARD};
use ed25519_dalek::{Signer, SigningKey, VerifyingKey};
use sha2::{Digest, Sha256};

/// Minimum macOS version advertised by macOS appcasts and used for bundles.
pub const MACOS_MINIMUM_VERSION: &str = "12.0";

#[derive(Debug)]
pub enum Error {
    Io(io::Error),
    Invalid(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => error.fmt(f),
            Self::Invalid(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for Error {}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

pub type Result<T> = std::result::Result<T, Error>;

fn invalid(message: impl Into<String>) -> Error {
    Error::Invalid(message.into())
}

/// Validates a base64 Ed25519 public key and returns its canonical encoding.
pub fn public_key(encoded: &str) -> Result<String> {
    let bytes: [u8; 32] = BASE64_STANDARD
        .decode(encoded.trim())
        .map_err(|_| invalid("invalid GUPI_UPDATE_PUBLIC_KEY"))?
        .try_into()
        .map_err(|_| invalid("update public key must contain 32 bytes"))?;
    VerifyingKey::from_bytes(&bytes).map_err(|_| invalid("invalid Ed25519 public key"))?;
    Ok(BASE64_STANDARD.encode(bytes))
}

/// Decodes the private seed and requires it to match the bundled public key.
pub fn signing_key(secret: &str, public: &str) -> Result<SigningKey> {
    let bytes: [u8; 32] = BASE64_STANDARD
        .decode(secret.trim())
        .map_err(|_| invalid("invalid update signing seed"))?
        .try_into()
        .map_err(|_| {
            invalid("update signing seed must contain 32 bytes (Sparkle's current key format)")
        })?;
    let key = SigningKey::from_bytes(&bytes);
    if BASE64_STANDARD.encode(key.verifying_key().as_bytes()) != public {
        return Err(invalid(
            "update signing key does not match the bundled public key",
        ));
    }
    Ok(key)
}

/// GitHub's owner and repository names can be inserted directly into appcast URLs.
pub fn valid_repository(repository: &str) -> bool {
    repository.split_once('/').is_some_and(|(owner, name)| {
        !owner.is_empty()
            && owner
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
            && !name.is_empty()
            && name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
            && !matches!(name, "." | "..")
    })
}

fn valid_asset_name(name: &str) -> bool {
    name.as_bytes()
        .first()
        .is_some_and(u8::is_ascii_alphanumeric)
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
}

fn package_checksums(dist: &Path) -> Result<BTreeMap<String, String>> {
    let sums = fs::read_to_string(dist.join("SHA256SUMS"))?;
    let mut checksums = BTreeMap::new();
    for line in sums.lines() {
        let (hash, name) = line
            .split_once("  ")
            .ok_or_else(|| invalid("malformed SHA256SUMS line"))?;
        if !valid_asset_name(name)
            || hash.len() != 64
            || !hash.bytes().all(|byte| byte.is_ascii_hexdigit())
        {
            return Err(invalid(format!("invalid SHA256SUMS entry for {name:?}")));
        }
        if checksums.insert(name.to_owned(), hash.to_owned()).is_some() {
            return Err(invalid(format!("{name} is listed twice")));
        }
    }
    if checksums.is_empty() {
        return Err(invalid("SHA256SUMS lists no packages"));
    }
    Ok(checksums)
}

fn sha256(path: &Path) -> Result<String> {
    let mut source = fs::File::open(path)?;
    let mut digest = Sha256::new();
    let mut buffer = [0; 65536];
    loop {
        let count = source.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        digest.update(&buffer[..count]);
    }
    Ok(hex_digest(&digest.finalize()))
}

fn hex_digest(digest: &[u8]) -> String {
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The appcast published for a package, if it is an update channel: Developer ID macOS
/// ZIPs per architecture and Windows MSIs per culture.
pub fn feed_name(package: &str) -> Option<String> {
    if package.ends_with("_macos.zip") {
        let arch = if package.contains("_aarch64_") {
            "aarch64"
        } else {
            "x86_64"
        };
        Some(format!("appcast-macos-{arch}.xml"))
    } else if package.ends_with(".msi") {
        let culture = package.rsplit('_').next().unwrap().trim_suffix(".msi");
        Some(format!("appcast-windows-{culture}.xml"))
    } else {
        None
    }
}

/// Standard Sparkle/WinSparkle appcasts; signatures cover the exact published package bytes.
pub fn write_appcasts(
    dist: &Path,
    version: &str,
    repository: &str,
    key: &SigningKey,
) -> Result<Vec<String>> {
    let mut feeds = BTreeMap::new();
    for (package, expected) in package_checksums(dist)? {
        let path = dist.join(&package);
        if !path.symlink_metadata()?.is_file() {
            return Err(invalid(format!("{package} is not a regular file")));
        }
        let Some(feed) = feed_name(&package) else {
            if sha256(&path)? != expected {
                return Err(invalid(format!("{package} does not match SHA256SUMS")));
            }
            continue;
        };
        let bytes = fs::read(path)?;
        if hex_digest(&Sha256::digest(&bytes)) != expected {
            return Err(invalid(format!("{package} does not match SHA256SUMS")));
        }
        let signature = BASE64_STANDARD.encode(key.sign(&bytes).to_bytes());
        let url = format!("https://github.com/{repository}/releases/download/v{version}/{package}");
        let notes = format!("https://github.com/{repository}/releases/tag/v{version}");
        let minimum = if feed.contains("macos") {
            format!(
                "<sparkle:minimumSystemVersion>{MACOS_MINIMUM_VERSION}</sparkle:minimumSystemVersion>"
            )
        } else {
            String::new()
        };
        let xml = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<rss version=\"2.0\" xmlns:sparkle=\"http://www.andymatuschak.org/xml-namespaces/sparkle\"><channel><title>Gupi</title><item><title>Gupi {version}</title><link>{notes}</link><sparkle:version>{version}</sparkle:version><sparkle:shortVersionString>{version}</sparkle:shortVersionString>{minimum}<enclosure url=\"{url}\" length=\"{}\" type=\"application/octet-stream\" sparkle:edSignature=\"{signature}\" /></item></channel></rss>\n",
            bytes.len()
        );
        if feeds.insert(feed, xml).is_some() {
            return Err(invalid("multiple packages map to the same appcast"));
        }
    }
    if feeds.is_empty() {
        return Err(invalid("SHA256SUMS lists no update packages"));
    }
    for (feed, xml) in &feeds {
        fs::write(dist.join(feed), xml)?;
    }
    Ok(feeds.into_keys().collect())
}

#[cfg(test)]
mod tests;
