use gpui_kit::*;
use gpui_operation::{Operation, RunId};
use gpui_tokio::Tokio;
use pi_rpc::probe::{PROBE_TIMEOUT, PiProbeData, ProbeFailure, probe_with_env};
use tokio::time::Instant;

type PiOperation = Operation<PiProbeData, ProbeFailure, Task<()>>;
pub struct PiProbeController {
    operation: PiOperation,
    requested: Option<String>,
    draining: bool,
}
impl Default for PiProbeController {
    fn default() -> Self {
        Self::new()
    }
}
impl PiProbeController {
    pub fn is_running(&self) -> bool {
        self.operation.is_running()
    }
    pub fn data(&self) -> Option<&PiProbeData> {
        self.operation.data()
    }
    pub fn problem(&self) -> Option<&ProbeFailure> {
        self.operation.problem()
    }
    #[cfg(feature = "test-support")]
    pub fn operation_mut_for_test(&mut self) -> &mut PiOperation {
        &mut self.operation
    }

    pub fn new() -> Self {
        Self {
            operation: PiOperation::new(),
            requested: None,
            draining: false,
        }
    }
    pub fn matches_command(&self, command: Option<&str>) -> bool {
        self.requested.as_deref() == Some(command_key(command))
    }
    pub fn ready_for(&self, command: Option<&str>) -> Option<&PiProbeData> {
        self.operation.data().filter(|_| {
            self.matches_command(command)
                && !self.operation.is_running()
                && self.operation.problem().is_none()
        })
    }
    pub fn request(&mut self, command: Option<String>, retry: bool, cx: &mut Context<Self>) {
        if self.draining {
            return;
        }
        let command = command_key(command.as_deref());
        if self.requested.as_deref() != Some(command) {
            self.operation.reset();
            self.requested = Some(command.to_owned());
        } else if !retry {
            return;
        }
        let started = self
            .operation
            .start(|run| Self::spawn_probe(command.to_owned(), retry, run, cx));
        if started.is_some() {
            cx.notify();
        }
    }
    pub fn stop(&mut self) {
        self.draining = true;
        self.operation.cancel();
    }
    fn spawn_probe(
        command: String,
        reload_environment: bool,
        run: RunId,
        cx: &mut Context<Self>,
    ) -> Task<()> {
        let environment = crate::environment::current(cx);
        let worker = Tokio::spawn(cx, async move {
            let snapshot = environment.load(reload_environment).await;
            probe_with_env(
                command,
                snapshot.variables(),
                Instant::now() + PROBE_TIMEOUT,
            )
            .await
            .map_err(|error| match error {
                ProbeFailure::Command(error) => ProbeFailure::Command(snapshot.explain(error)),
                ProbeFailure::Io(error) => ProbeFailure::Command(snapshot.explain(error)),
                error => error,
            })
        });
        cx.spawn(async move |owner, cx| {
            let started = std::time::Instant::now();
            let result = worker
                .await
                .unwrap_or_else(|e| Err(ProbeFailure::Command(e.to_string())));
            tracing::info!(
                elapsed_ms = started.elapsed().as_millis(),
                success = result.is_ok(),
                problem = ?result.as_ref().err(),
                "Pi probe completed"
            );
            let _ = owner.update(cx, |owner, cx| {
                if !owner.operation.complete(run, result).is_stale() {
                    cx.notify();
                }
            });
        })
    }
}
fn command_key(command: Option<&str>) -> &str {
    command
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("pi")
}

#[cfg(test)]
mod readiness_tests {
    use super::{PiProbeController, PiProbeData, ProbeFailure};
    use gpui_kit::{AppContext as _, Task, TestAppContext};

    #[gpui_kit::test]
    fn a_previous_probe_cannot_authorize_a_replacement_command(cx: &mut TestAppContext) {
        let directory = tempfile::tempdir().unwrap();
        let first = directory.path().join("first");
        let second = directory
            .path()
            .join("second")
            .to_string_lossy()
            .into_owned();
        cx.update(|cx| {
            gpui_tokio::init(cx);
            let probe = cx.new(|_| PiProbeController::new());
            probe.update(cx, |probe, cx| {
                // Deliver the first result before either asynchronous callback can run.
                probe.request(Some(first.to_string_lossy().into_owned()), false, cx);
                let old_run = probe.operation.run().unwrap();
                probe.request(Some(second.clone()), false, cx);
                let late = PiProbeData {
                    command: first,
                    version: "1.5.0".into(),
                };
                assert!(probe.operation.complete(old_run, Ok(late)).is_stale());
                assert!(probe.is_running());
                assert!(probe.ready_for(Some(&second)).is_none());
                probe.stop();
            });
        });
    }

    #[test]
    fn readiness_requires_the_committed_command_and_a_completed_success() {
        let mut probe = PiProbeController::new();
        probe.requested = Some("replacement-pi".into());
        probe.operation.settle(Ok(PiProbeData {
            command: "resolved/replacement-pi".into(),
            version: "0.85.1".into(),
        }));
        // A successful draft check cannot authorize the previously applied command.
        assert!(probe.ready_for(Some("invalid-pi")).is_none());
        assert!(probe.ready_for(None).is_none());
        assert!(probe.ready_for(Some("replacement-pi")).is_some());
        assert!(probe.ready_for(Some("  replacement-pi  ")).is_some());

        // Retained data cannot authorize startup during or after a failed refresh.
        let run = probe.operation.start(|_| Task::ready(())).unwrap();
        assert!(probe.ready_for(Some("replacement-pi")).is_none());
        assert!(
            !probe
                .operation
                .complete(run, Err(ProbeFailure::InvalidVersion))
                .is_stale()
        );
        assert!(probe.operation.data().is_some());
        assert!(probe.ready_for(Some("replacement-pi")).is_none());
    }
}
