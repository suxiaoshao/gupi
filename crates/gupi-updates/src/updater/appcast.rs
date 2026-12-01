use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use ed25519_dalek::Signature;
use ed25519_dalek::VerifyingKey;
use std::io;

const SPARKLE: &str = "http://www.andymatuschak.org/xml-namespaces/sparkle";

#[derive(serde::Deserialize, serde::Serialize)]
pub(super) struct InstallerSignature {
    pub(super) length: u64,
    encoded: String,
}

impl InstallerSignature {
    pub(super) fn verify(&self, public_key: &str, bytes: &[u8]) -> io::Result<()> {
        if bytes.len() as u64 != self.length {
            return Err(invalid("MSI length does not match the update manifest"));
        }
        let key = STANDARD
            .decode(public_key)
            .ok()
            .and_then(|key| key.try_into().ok())
            .and_then(|key| VerifyingKey::from_bytes(&key).ok())
            .ok_or_else(|| invalid("invalid embedded update public key"))?;
        key.verify_strict(bytes, &decode_signature(&self.encoded)?)
            .map_err(|_| invalid("MSI signature verification failed"))
    }
}

fn invalid(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

fn decode_signature(encoded: &str) -> io::Result<Signature> {
    let bytes = STANDARD
        .decode(encoded)
        .map_err(|_| invalid("invalid update signature encoding"))?;
    Signature::from_slice(&bytes).map_err(|_| invalid("invalid update signature length"))
}

fn parse(xml: &str, version: &str, package_url: &str) -> io::Result<InstallerSignature> {
    let document = roxmltree::Document::parse_with_options(
        xml,
        roxmltree::ParsingOptions {
            nodes_limit: 10_000,
            ..Default::default()
        },
    )
    .map_err(|_| invalid("invalid update appcast XML"))?;
    let rss = document.root_element();
    let mut signatures = rss
        .children()
        .filter(|node| rss.has_tag_name("rss") && node.has_tag_name("channel"))
        .flat_map(|channel| channel.children().filter(|node| node.has_tag_name("item")))
        .filter(|item| {
            item.children()
                .any(|node| node.has_tag_name((SPARKLE, "version")) && node.text() == Some(version))
        })
        .flat_map(|item| {
            item.children()
                .filter(|node| node.has_tag_name("enclosure"))
        })
        .filter(|node| node.attribute("url") == Some(package_url));
    let enclosure = signatures
        .next()
        .ok_or_else(|| invalid("update appcast is missing the selected MSI"))?;
    if signatures.next().is_some() {
        return Err(invalid("update appcast has duplicate MSI enclosures"));
    }
    let length = enclosure
        .attribute("length")
        .and_then(|length| length.parse().ok())
        .filter(|length| *length > 0)
        .ok_or_else(|| invalid("update appcast is missing the MSI length"))?;
    let encoded = enclosure
        .attribute((SPARKLE, "edSignature"))
        .ok_or_else(|| invalid("update appcast is missing the MSI signature"))?;
    decode_signature(encoded)?;
    Ok(InstallerSignature {
        length,
        encoded: encoded.to_owned(),
    })
}

#[cfg(target_os = "windows")]
pub(super) async fn download_signature(
    release: &crate::releases::Release,
    culture: &str,
) -> Result<InstallerSignature, String> {
    const MAX_FEED_BYTES: usize = 1024 * 1024;
    let version = release.version.to_string();
    let feed = super::feed_url(&release.url, &format!("appcast-windows-{culture}.xml"));
    let package = super::feed_url(&release.url, &format!("Gupi_{version}_x64_{culture}.msi"));
    let client = reqwest::Client::builder()
        .user_agent(concat!("Gupi/", env!("CARGO_PKG_VERSION")))
        .https_only(true)
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|error| error.to_string())?;
    let mut response = client
        .get(feed)
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(|error| error.to_string())?;
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|error| error.to_string())? {
        if chunk.len() > MAX_FEED_BYTES - bytes.len() {
            return Err("update appcast exceeds the size limit".to_owned());
        }
        bytes.extend_from_slice(&chunk);
    }
    let xml = std::str::from_utf8(&bytes).map_err(|_| "update appcast is not UTF-8")?;
    parse(xml, &version, &package).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests;
