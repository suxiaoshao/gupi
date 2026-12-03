use reqwest::Client;
use reqwest::StatusCode;
use reqwest::header;
use semver::Version;
use serde::Deserialize;
use std::time::Duration;

const LATEST_PATH: &str = "/repos/suxiaoshao/gupi/releases/latest";
const RELEASE_TAG_PATH: &str = "/suxiaoshao/gupi/releases/tag/";
const MAX_RESPONSE_BYTES: usize = 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Release {
    pub version: Version,
    pub url: String,
}
impl Release {
    pub fn new(version: Version, url: String) -> Self {
        Self { version, url }
    }
}

#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct Cache {
    etag: Option<header::HeaderValue>,
    pub release: Option<Release>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Problem {
    #[error("release request failed")]
    Network,
    #[error("GitHub release request was rate limited")]
    RateLimited,
    #[error("invalid release response")]
    InvalidResponse,
}

impl Problem {
    pub fn key(self) -> &'static str {
        match self {
            Self::Network => "updates-error-network",
            Self::RateLimited => "updates-error-rate-limit",
            Self::InvalidResponse => "updates-error-response",
        }
    }
}

#[derive(Deserialize)]
struct PublishedRelease {
    tag_name: String,
    draft: bool,
    prerelease: bool,
}

fn parse(bytes: &[u8], release_base: &str) -> Result<Option<Release>, Problem> {
    let release: PublishedRelease =
        serde_json::from_slice(bytes).map_err(|_| Problem::InvalidResponse)?;
    if release.draft || release.prerelease {
        return Ok(None);
    }
    let version = Version::parse(
        release
            .tag_name
            .strip_prefix('v')
            .unwrap_or(&release.tag_name),
    )
    .map_err(|_| Problem::InvalidResponse)?;
    if !version.pre.is_empty() {
        return Ok(None);
    }
    // Construct the destination from the configured repository, never a remote URL field.
    let mut url = url::Url::parse(release_base).map_err(|_| Problem::InvalidResponse)?;
    url.path_segments_mut()
        .unwrap()
        .pop_if_empty()
        .push(&release.tag_name);
    Ok(Some(Release {
        version,
        url: url.into(),
    }))
}

pub fn is_newer(release: &Release, current: &Version) -> bool {
    // Build metadata does not contribute to SemVer precedence.
    release.version.cmp_precedence(current).is_gt()
}

pub async fn latest(cache: Option<Cache>) -> Result<Cache, Problem> {
    let client = Client::builder()
        .user_agent(concat!("Gupi/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(15))
        .https_only(true)
        .redirect(reqwest::redirect::Policy::none());

    #[cfg(debug_assertions)]
    if let Some(origin) = local_update_origin()? {
        let client = client
            .https_only(false)
            .no_proxy()
            .build()
            .map_err(|_| Problem::Network)?;
        return fetch(&client, &origin, &origin, cache).await;
    }

    let client = client.build().map_err(|_| Problem::Network)?;
    fetch(
        &client,
        "https://api.github.com",
        "https://github.com",
        cache,
    )
    .await
}

#[cfg(debug_assertions)]
fn local_update_origin() -> Result<Option<String>, Problem> {
    let Some(raw) = std::env::var_os("GUPI_UPDATE_ENDPOINT") else {
        return Ok(None);
    };
    let url = raw.to_str().and_then(|raw| url::Url::parse(raw).ok());
    // The debug override is a local fixture, with no redirects to remote hosts.
    url.filter(|url| {
        url.scheme() == "http"
            && url.host_str() == Some("127.0.0.1")
            && url.username().is_empty()
            && url.password().is_none()
            && url.path() == "/"
            && url.query().is_none()
            && url.fragment().is_none()
    })
    .map(|url| Some(url.origin().ascii_serialization()))
    .ok_or(Problem::InvalidResponse)
}

async fn fetch(
    client: &Client,
    api_origin: &str,
    release_origin: &str,
    cache: Option<Cache>,
) -> Result<Cache, Problem> {
    let endpoint = format!("{api_origin}{LATEST_PATH}");
    let release_base = format!("{release_origin}{RELEASE_TAG_PATH}");
    let response = request(client, &endpoint, cache.as_ref())
        .send()
        .await
        .map_err(|_| Problem::Network)?;
    read_response(response, cache, &release_base).await
}

fn request(client: &Client, endpoint: &str, cache: Option<&Cache>) -> reqwest::RequestBuilder {
    let mut request = client
        .get(endpoint)
        .header(header::ACCEPT, "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28");
    if let Some(etag) = cache.and_then(|cache| cache.etag.as_ref()) {
        request = request.header(header::IF_NONE_MATCH, etag.clone());
    }
    request
}

async fn read_response(
    mut response: reqwest::Response,
    cache: Option<Cache>,
    release_base: &str,
) -> Result<Cache, Problem> {
    match response.status() {
        StatusCode::NOT_MODIFIED => return cache.ok_or(Problem::InvalidResponse),
        // The fixed public repository has no published Latest release yet.
        StatusCode::NOT_FOUND => return Ok(Cache::default()),
        StatusCode::FORBIDDEN | StatusCode::TOO_MANY_REQUESTS => return Err(Problem::RateLimited),
        StatusCode::OK => {}
        _ => return Err(Problem::Network),
    }
    if response
        .content_length()
        .is_some_and(|length| length > MAX_RESPONSE_BYTES as u64)
    {
        return Err(Problem::InvalidResponse);
    }
    let etag = response.headers().get(header::ETAG).cloned();
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| Problem::Network)? {
        if body.len() + chunk.len() > MAX_RESPONSE_BYTES {
            return Err(Problem::InvalidResponse);
        }
        body.extend_from_slice(&chunk);
    }
    Ok(Cache {
        etag,
        release: parse(&body, release_base)?,
    })
}

#[cfg(test)]
mod tests;
