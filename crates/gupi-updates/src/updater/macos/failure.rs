use crate::releases::Problem;
use serde::Deserialize;
use serde::Serialize;
use std::ffi::CStr;
use std::fmt;
use url::Url;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SparkleStage {
    Feed,
    Download,
    Verify,
    Install,
}

impl SparkleStage {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Feed => "feed",
            Self::Download => "download",
            Self::Verify => "verify",
            Self::Install => "install",
        }
    }
}

#[derive(Deserialize, Serialize)]
struct Cause {
    domain: String,
    code: i64,
    description: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    url: String,
}

#[derive(Deserialize)]
struct Diagnostic {
    stage: SparkleStage,
    target_url: String,
    errors: Vec<Cause>,
}

pub struct SparkleFailure {
    stage: SparkleStage,
    host: Option<String>,
    errors: Vec<Cause>,
}

impl SparkleFailure {
    pub(super) fn from_bridge(payload: Option<&CStr>) -> Option<Self> {
        let mut diagnostic: Diagnostic = serde_json::from_slice(payload?.to_bytes()).ok()?;
        // Sparkle may wrap the original failure in an installation error. The
        // most specific Sparkle cause wins. Code 2001 also wraps feed transport
        // errors, so the delegate's phase distinguishes those from downloads.
        let stage = diagnostic
            .errors
            .iter()
            .rev()
            .filter(|cause| cause.domain == "SUSparkleErrorDomain")
            .find_map(|cause| match cause.code {
                1000..=1007 => Some(SparkleStage::Feed),
                2000 => Some(SparkleStage::Download),
                2001 if diagnostic.stage != SparkleStage::Feed => Some(SparkleStage::Download),
                3000..=3002 => Some(SparkleStage::Verify),
                4000..=4012 => Some(SparkleStage::Install),
                _ => None,
            })
            .unwrap_or(diagnostic.stage);
        let host = diagnostic
            .errors
            .iter()
            .rev()
            .map(|cause| cause.url.as_str())
            .chain(std::iter::once(diagnostic.target_url.as_str()))
            .filter_map(|raw| Url::parse(raw).ok())
            .find_map(|url| url.host_str().map(str::to_owned));

        for cause in &mut diagnostic.errors {
            cause.domain = redact_urls(&cause.domain);
            cause.description = redact_urls(&cause.description);
            cause.url = match Url::parse(&cause.url) {
                Ok(mut url) => {
                    url.set_query(None);
                    url.set_fragment(None);
                    url.into()
                }
                Err(_) => String::new(),
            };
        }
        Some(Self {
            stage,
            host,
            errors: diagnostic.errors,
        })
    }

    pub(super) fn deferred(&self) -> bool {
        self.errors.first().is_some_and(|cause| {
            cause.domain == "SUSparkleErrorDomain" && matches!(cause.code, 4007 | 4008)
        })
    }

    pub fn stage(&self) -> SparkleStage {
        self.stage
    }

    pub(crate) fn feed_problem(&self) -> Problem {
        if self.errors.iter().any(|cause| {
            cause.domain == "SUSparkleErrorDomain"
                && matches!(cause.code, 3 | 4 | 1000 | 1001 | 1004)
        }) {
            Problem::InvalidResponse
        } else {
            Problem::Network
        }
    }

    pub fn host(&self) -> Option<&str> {
        self.host.as_deref()
    }
}

impl fmt::Display for SparkleFailure {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        let errors = serde_json::to_string(&self.errors).map_err(|_| fmt::Error)?;
        out.write_str(&errors)
    }
}

fn redact_urls(description: &str) -> String {
    let mut redacted = String::with_capacity(description.len());
    // A localized description can include several URLs, with or without quotes.
    for token in description
        .split_inclusive(|ch: char| ch.is_whitespace() || ch == '"' || ch == '<' || ch == '>')
    {
        let end = token
            .trim_end_matches(|ch: char| ch.is_whitespace() || ch == '"' || ch == '<' || ch == '>')
            .len();
        let lower = token[..end].to_ascii_lowercase();
        let start = [lower.find("https://"), lower.find("http://")]
            .into_iter()
            .flatten()
            .min();
        let keep = start
            .and_then(|start| lower[start..].find(['?', '#']).map(|query| start + query))
            .unwrap_or(end);
        redacted.push_str(&token[..keep]);
        redacted.push_str(&token[end..]);
    }
    redacted
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::releases::Release;
    use crate::updates::{self, Status};
    use gpui_kit::TestAppContext;
    use std::ffi::CString;

    /// The failing redirected appcast and a failing archive download offer
    /// Retry for the same release. Verification and install failures instead
    /// offer the install-failed recovery path.
    #[gpui_kit::test]
    fn sparkle_failures_keep_the_release_and_the_correct_recovery(cx: &mut TestAppContext) {
        let release = Release::new(
            semver::Version::new(0, 1, 14),
            "https://github.com/suxiaoshao/gupi/releases/tag/v0.1.14".into(),
        );
        let owner = cx.update(updates::get);
        let cases = [
            ("feed", 2001, SparkleStage::Feed),
            ("download", 2001, SparkleStage::Download),
            ("verify", 3001, SparkleStage::Verify),
            ("verify", 4005, SparkleStage::Install),
        ];
        for (phase, code, stage) in cases {
            let mut errors = vec![serde_json::json!({
                "domain": "SUSparkleErrorDomain", "code": code,
                "description": "Sparkle update failed", "url": ""
            })];
            if code == 2001 {
                errors.extend([
                    serde_json::json!({
                        "domain": "SUSparkleErrorDomain", "code": 2001,
                        "description": "Download failed", "url": ""
                    }),
                    serde_json::json!({
                        "domain": "NSURLErrorDomain", "code": -1200,
                        "description": "TLS handshake failed at <https://release-assets.githubusercontent.com/appcast.xml?sig=test-signature#test-fragment>.",
                        "url": "https://release-assets.githubusercontent.com/appcast.xml?jwt=test-token"
                    }),
                ]);
            }
            let payload = serde_json::json!({
                "stage": phase,
                "target_url": "https://github.com/suxiaoshao/gupi/releases/download/v0.1.14/appcast.xml",
                "errors": errors,
            });
            let payload = CString::new(payload.to_string()).unwrap();
            let failure = SparkleFailure::from_bridge(Some(&payload)).unwrap();
            assert_eq!(failure.stage(), stage);
            if code == 2001 {
                assert_eq!(failure.host(), Some("release-assets.githubusercontent.com"));
                let log = failure.to_string();
                assert!(
                    log.contains(r#""domain":"NSURLErrorDomain","code":-1200"#),
                    "{log}"
                );
                assert!(
                    log.contains("https://release-assets.githubusercontent.com/appcast.xml"),
                    "{log}"
                );
                assert!(
                    !log.contains("sig=")
                        && !log.contains("jwt=")
                        && !log.contains("test-fragment"),
                    "{log}"
                );
            }
            owner.update(cx, |owner, cx| {
                owner.set_status_for_test(Status::Available(release.clone()));
                assert_eq!(owner.start_install(cx), Some(release.clone()));
                owner.sparkle_failed(&failure, cx);
                match owner.status() {
                    Status::NativeCheckFailed {
                        release: known,
                        problem,
                    } => {
                        assert!(matches!(stage, SparkleStage::Feed | SparkleStage::Download));
                        assert_eq!(*problem, Problem::Network);
                        assert_eq!(known, &release);
                    }
                    Status::InstallFailed(known) => {
                        assert!(matches!(
                            stage,
                            SparkleStage::Verify | SparkleStage::Install
                        ));
                        assert_eq!(known, &release);
                    }
                    _ => panic!("the update must remain recoverable"),
                }
                assert_eq!(owner.start_install(cx), Some(release.clone()));
            });
        }
    }
}
