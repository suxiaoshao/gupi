use std::ffi::{OsStr, OsString};
use std::fs;
use std::io;
use std::path::Path;
use std::process::{Command, Output};
use std::thread;
use std::time::Duration;

use serde::Deserialize;
use tracing::{info, warn};

use crate::cli::BundleArgs;
use crate::error::{Result, XtaskError};

const WAIT_ATTEMPTS: u8 = 3;
const WAIT_TIMEOUT: &str = "10m";
const RETRY_DELAY: Duration = Duration::from_secs(15);

pub(super) fn notarize(archive: &Path, artifact: &Path, args: &BundleArgs) -> Result<()> {
    let notarytool = Notarytool {
        profile: args.notary_profile.as_deref().expect("validated profile"),
        keychain: args.keychain.as_deref(),
    };
    notarytool.notarize(
        archive,
        artifact,
        |mut command| command.output(),
        thread::sleep,
    )
}

struct Notarytool<'a> {
    profile: &'a str,
    keychain: Option<&'a Path>,
}

#[derive(Deserialize)]
struct Submission {
    id: String,
}

#[derive(Deserialize)]
struct SubmissionStatus {
    status: String,
}

enum WaitOutcome {
    Accepted,
    Retry(String),
    Failed(String),
}

impl Notarytool<'_> {
    fn notarize(
        &self,
        archive: &Path,
        artifact: &Path,
        mut run: impl FnMut(Command) -> io::Result<Output>,
        mut sleep: impl FnMut(Duration),
    ) -> Result<()> {
        let mut submit = self.command("submit", archive.as_os_str());
        submit.arg("--no-wait");
        let output = run(submit)?;
        if !output.status.success() {
            return Err(XtaskError::msg(format!(
                "notarytool submit failed: {}",
                failure_detail(&output)
            )));
        }
        let submission: Submission = plist::from_bytes(&output.stdout)
            .map_err(|err| XtaskError::msg(format!("invalid notarytool submit response: {err}")))?;
        let id = submission.id.trim();
        if id.is_empty() {
            return Err(XtaskError::msg(
                "notarytool submit returned an empty submission ID",
            ));
        }

        info!(submission_id = id, artifact = %artifact.display(), "uploaded notarization submission");
        // Record beside the app or DMG, outside the app bundle and its temporary upload ZIP.
        // The release artifact upload excludes hidden files.
        let mut name = OsString::from(".");
        name.push(
            artifact
                .file_name()
                .expect("notarized artifact has a filename"),
        );
        name.push(".notary-submission-id");
        let record = artifact.with_file_name(name);
        fs::write(&record, format!("{id}\n")).map_err(|err| {
            self.failure(id, &format!("could not write {}: {err}", record.display()))
        })?;

        let mut attempts_left = WAIT_ATTEMPTS;
        loop {
            attempts_left -= 1;
            let mut wait = self.command("wait", OsStr::new(id));
            wait.args(["--timeout", WAIT_TIMEOUT]);
            let output = run(wait).map_err(|err| {
                self.failure(id, &format!("could not run notarytool wait: {err}"))
            })?;
            match classify_wait(&output) {
                WaitOutcome::Accepted => {
                    info!(submission_id = id, "Apple accepted notarization");
                    return Ok(());
                }
                WaitOutcome::Retry(reason) if attempts_left > 0 => {
                    warn!(submission_id = id, attempts_left, %reason, "retrying notarization status");
                    sleep(RETRY_DELAY);
                }
                WaitOutcome::Retry(reason) => {
                    return Err(self.failure(
                        id,
                        &format!("status wait exhausted after {WAIT_ATTEMPTS} attempts: {reason}"),
                    ));
                }
                WaitOutcome::Failed(reason) => return Err(self.failure(id, &reason)),
            }
        }
    }

    fn command(&self, operation: &str, subject: &OsStr) -> Command {
        let mut command = Command::new("xcrun");
        command.args(["notarytool", operation]).arg(subject).args([
            "--keychain-profile",
            self.profile,
            "--output-format",
            "plist",
        ]);
        if let Some(keychain) = self.keychain {
            command.arg("--keychain").arg(keychain);
        }
        command
    }

    fn failure(&self, id: &str, reason: &str) -> XtaskError {
        let mut log = format!(
            "xcrun notarytool log {} --keychain-profile {}",
            shell_quote(id),
            shell_quote(self.profile)
        );
        if let Some(keychain) = self.keychain {
            log.push_str(" --keychain ");
            log.push_str(&shell_quote(&keychain.to_string_lossy()));
        }
        XtaskError::msg(format!(
            "notarization {id} failed: {reason}\nInspect with: {log}"
        ))
    }
}

fn classify_wait(output: &Output) -> WaitOutcome {
    let response = plist::from_bytes::<SubmissionStatus>(&output.stdout);
    if let Ok(response) = &response
        && matches!(response.status.as_str(), "Invalid" | "Rejected")
    {
        return WaitOutcome::Failed(format!("Apple reported {}", response.status));
    }
    if output.status.success() {
        return match response {
            Ok(response) => match response.status.as_str() {
                "Accepted" => WaitOutcome::Accepted,
                "In Progress" => {
                    WaitOutcome::Retry("Apple is still processing the submission".into())
                }
                status => WaitOutcome::Failed(format!("unexpected notarization status: {status}")),
            },
            Err(err) => WaitOutcome::Failed(format!("invalid notarytool wait response: {err}")),
        };
    }

    let stderr = String::from_utf8_lossy(&output.stderr);
    let reason = format!("notarytool wait failed: {}", failure_detail(output));
    if is_transient_wait_error(&stderr) {
        WaitOutcome::Retry(reason)
    } else {
        WaitOutcome::Failed(reason)
    }
}

fn is_transient_wait_error(stderr: &str) -> bool {
    // An HTTP response takes precedence over a nested network error in its diagnostic.
    if let Some((_, status)) = stderr.split_once("HTTPError(statusCode: ")
        && let Some(code) = status
            .trim_start_matches("Optional(")
            .get(..3)
            .and_then(|digits| digits.parse::<u16>().ok())
    {
        return matches!(code, 408 | 429 | 500 | 502..=504);
    }
    // notarytool reports a separate diagnostic when its own --timeout elapses.
    if stderr.contains("second(s) was reached before processing completed.") {
        return true;
    }
    let url_error = stderr
        .split_once("Error Domain=NSURLErrorDomain Code=")
        .and_then(|(_, code)| {
            code.split(|ch: char| ch != '-' && !ch.is_ascii_digit())
                .next()
        });
    matches!(
        url_error,
        Some("-1001" | "-1003" | "-1004" | "-1005" | "-1006" | "-1009")
    )
}

fn failure_detail(output: &Output) -> String {
    let stderr = String::from_utf8_lossy(&output.stderr);
    if stderr.trim().is_empty() {
        output.status.to_string()
    } else {
        stderr.trim().to_owned()
    }
}

fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::process::ExitStatusExt;
    use std::process::ExitStatus;

    const ID: &str = "00000000-1234-5678-9abc-0123456789ab";
    const NETWORK_TIMEOUT: &str = "Error: HTTPError(statusCode: nil, error: Error Domain=NSURLErrorDomain Code=-1001 \"The request timed out.\")";
    const WAIT_TIMEOUT_ERROR: &str =
        "Error: Timeout of 600 second(s) was reached before processing completed.";

    #[test]
    fn follows_the_original_submission_through_a_timeout_to_acceptance() {
        for error in [
            NETWORK_TIMEOUT,
            "Error: HTTPError(statusCode: Optional(503), error: nil)",
        ] {
            run_notarization([
                tool_error(error),
                plist_output(0, "status", "In Progress"),
                plist_output(0, "status", "Accepted"),
            ])
            .unwrap();
        }
    }

    #[test]
    fn rejected_submissions_fail_immediately_with_the_log_command() {
        for (code, status) in [(0, "Invalid"), (1, "Rejected")] {
            let error = run_notarization([plist_output(code, "status", status)])
                .unwrap_err()
                .to_string();
            assert!(error.contains(&format!("Apple reported {status}")));
            assert!(error.contains(&format!(
                "xcrun notarytool log '{ID}' --keychain-profile 'test profile' --keychain '/tmp/test keychain'"
            )));
        }
    }

    #[test]
    fn the_wait_budget_is_bounded_even_when_apple_is_still_processing() {
        let error = run_notarization([
            tool_error(WAIT_TIMEOUT_ERROR),
            tool_error(WAIT_TIMEOUT_ERROR),
            tool_error(WAIT_TIMEOUT_ERROR),
        ])
        .unwrap_err()
        .to_string();
        assert!(error.contains("exhausted after 3 attempts"));
        assert!(error.contains(ID));
        assert!(error.contains("xcrun notarytool log"));
    }

    #[test]
    fn authentication_and_unexpected_responses_fail_without_retrying() {
        for (output, expected) in [
            (
                tool_error(
                    "Error: HTTPError(statusCode: Optional(401), error: Error Domain=NSURLErrorDomain Code=-1001)",
                ),
                "Optional(401)",
            ),
            (
                tool_error("Error: Keychain profile not found"),
                "Keychain profile",
            ),
            (
                plist_output(0, "status", "Unknown"),
                "unexpected notarization status",
            ),
            (
                plist_output(0, "id", ID),
                "invalid notarytool wait response",
            ),
        ] {
            let error = run_notarization([output]).unwrap_err().to_string();
            assert!(error.contains(expected));
            assert!(error.contains(ID));
            assert!(error.contains("xcrun notarytool log"));
        }
    }

    fn run_notarization(waits: impl IntoIterator<Item = Output>) -> Result<()> {
        let directory = tempfile::tempdir().unwrap();
        let archive = directory.path().join("upload/Gupi.zip");
        let app = directory.path().join("Gupi.app");
        let record = directory.path().join(".Gupi.app.notary-submission-id");
        let mut responses = std::iter::once(plist_output(0, "id", ID)).chain(waits);
        let mut commands = 0;
        let mut delays = Vec::new();
        let notarytool = Notarytool {
            profile: "test profile",
            keychain: Some(Path::new("/tmp/test keychain")),
        };
        let result = notarytool.notarize(
            &archive,
            &app,
            |command| {
                assert_eq!(command.get_program(), "xcrun");
                let args: Vec<_> = command.get_args().collect();
                assert_eq!(args[0], "notarytool");
                assert_eq!(
                    args[3..9],
                    [
                        "--keychain-profile",
                        "test profile",
                        "--output-format",
                        "plist",
                        "--keychain",
                        "/tmp/test keychain",
                    ]
                );
                if commands == 0 {
                    assert_eq!(args[1], "submit");
                    assert_eq!(args[2], archive.as_os_str());
                    assert_eq!(args[9..], ["--no-wait"]);
                } else {
                    assert_eq!(args[1], "wait");
                    assert_eq!(args[2], ID);
                    assert_eq!(args[9..], ["--timeout", "10m"]);
                    assert_eq!(fs::read_to_string(&record).unwrap(), format!("{ID}\n"));
                }
                commands += 1;
                Ok(responses.next().expect("unexpected notarytool call"))
            },
            |delay| delays.push(delay),
        );
        assert!(
            responses.next().is_none(),
            "stopped before the expected result"
        );
        assert_eq!(delays, vec![Duration::from_secs(15); commands - 2]);
        result
    }

    fn plist_output(code: i32, key: &str, value: &str) -> Output {
        let mut stdout = Vec::new();
        plist::to_writer_xml(
            &mut stdout,
            &std::collections::BTreeMap::from([(key, value)]),
        )
        .unwrap();
        Output {
            status: ExitStatus::from_raw(code << 8),
            stdout,
            stderr: Vec::new(),
        }
    }

    fn tool_error(stderr: &str) -> Output {
        Output {
            status: ExitStatus::from_raw(1 << 8),
            stdout: Vec::new(),
            stderr: stderr.as_bytes().to_vec(),
        }
    }
}
