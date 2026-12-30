//! Event-owned execution facts. Cached RPC snapshots are not a second lifecycle.
use serde_json::Value;
use std::collections::HashSet;

#[derive(Default)]
pub(super) enum RunState {
    #[default]
    Idle,
    Active {
        messages: HashSet<String>,
        started_at: i64,
    },
}
impl RunState {
    pub fn active_messages(&self) -> Option<&HashSet<String>> {
        match self {
            Self::Idle => None,
            Self::Active { messages, .. } => Some(messages),
        }
    }
    pub fn started_at(&self) -> Option<i64> {
        match self {
            Self::Idle => None,
            Self::Active { started_at, .. } => Some(*started_at),
        }
    }
    pub fn start(&mut self) {
        *self = Self::Active {
            messages: HashSet::new(),
            started_at: (time::OffsetDateTime::now_utc().unix_timestamp_nanos() / 1_000_000) as i64,
        };
    }
    pub fn observe_streaming(&mut self, streaming: bool) {
        // agent_end may precede queued work/retries. Only agent_settled ends a run.
        if streaming && self.active_messages().is_none() {
            self.start();
        }
    }
    pub fn record_message(&mut self, signature: String) {
        if let Self::Active { messages, .. } = self {
            messages.insert(signature);
        }
    }
}

#[derive(Default)]
pub(super) struct StopState {
    generation: u64,
    attempt: Option<StopAttempt>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum StopTarget {
    Operation,
    SubmittedPrompt,
    Run,
}

struct StopAttempt {
    target: StopTarget,
    error: Option<String>,
    acknowledged_before_start: bool,
}

impl StopState {
    pub(super) fn pending(&self) -> bool {
        self.attempt.as_ref().is_some_and(|a| a.error.is_none())
    }

    pub(super) fn stopping_operation(&self) -> bool {
        self.attempt
            .as_ref()
            .is_some_and(|a| a.target == StopTarget::Operation && a.error.is_none())
    }

    pub(super) fn error(&self) -> Option<&str> {
        self.attempt.as_ref()?.error.as_deref()
    }

    pub(super) fn clear_error(&mut self) {
        if self.error().is_some() {
            self.attempt = None;
        }
    }

    pub(super) fn generation(&self) -> u64 {
        self.generation
    }

    pub(super) fn begin(&mut self, target: StopTarget) -> Option<u64> {
        if self.pending() {
            return None;
        }
        self.generation = self.generation.wrapping_add(1);
        self.attempt = Some(StopAttempt {
            target,
            error: None,
            acknowledged_before_start: false,
        });
        Some(self.generation)
    }

    pub(super) fn reply(&mut self, generation: u64, result: Result<(), String>) -> Option<bool> {
        let attempt = self
            .attempt
            .as_mut()
            .filter(|a| self.generation == generation && a.error.is_none())?;
        if let Err(error) = result {
            attempt.error = Some(error);
        } else if attempt.target == StopTarget::Operation {
            self.attempt = None;
            return Some(true);
        } else if attempt.target == StopTarget::SubmittedPrompt {
            attempt.acknowledged_before_start = true;
        }
        // A successful reply does not distinguish a stopped run from normal
        // completion. This applies even before its first agent_start.
        Some(false)
    }

    pub(super) fn agent_started(&mut self, initial: bool) {
        if let Some(attempt) = &mut self.attempt {
            if attempt.acknowledged_before_start {
                // Pi can return from abort while prompt preflight is still
                // idle. The new run needs its own explicit stop.
                self.attempt = None;
            } else if attempt.error.is_none() || attempt.target == StopTarget::SubmittedPrompt {
                attempt.target = StopTarget::Run;
            } else if initial {
                self.attempt = None;
            }
        }
    }

    pub(super) fn prompt_did_not_start(&mut self) {
        if self
            .attempt
            .as_ref()
            .is_some_and(|a| a.target == StopTarget::SubmittedPrompt)
        {
            self.attempt = None;
        }
    }

    pub(super) fn settle(&mut self, aborted: bool) {
        if aborted || self.pending() {
            self.attempt = None;
        }
    }

    pub(super) fn reset(&mut self) {
        self.attempt = None;
    }
}

#[derive(Clone)]
pub enum ToolExecution {
    Running(Value),
    Complete(Value),
    Failed(Value),
}

/// Pi owns scheduling; this deadline only describes its announced waiting period.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RetryProgress {
    pub attempt: u64,
    pub max_attempts: u64,
    pub deadline: std::time::Instant,
    pub reason: String,
}
impl RetryProgress {
    pub fn from_event(event: &Value) -> Option<Self> {
        let delay = event["delayMs"].as_u64()?;
        Some(Self {
            attempt: event["attempt"].as_u64()?,
            max_attempts: event["maxAttempts"].as_u64()?,
            deadline: std::time::Instant::now()
                .checked_add(std::time::Duration::from_millis(delay))?,
            reason: event["errorMessage"]
                .as_str()
                .unwrap_or_default()
                .to_owned(),
        })
    }
    pub fn remaining(&self) -> u64 {
        self.deadline
            .saturating_duration_since(std::time::Instant::now())
            .as_secs_f64()
            .ceil() as u64
    }
}

impl super::Session {
    pub(super) fn receive_tool(&mut self, kind: &str, raw: &Value) {
        use std::sync::Arc;
        let id = raw["toolCallId"].as_str().unwrap_or_default();
        if !self.tools.iter().any(|tool| tool.id == id) {
            self.tools.push(Arc::new(super::ToolActivity::new(
                id.into(),
                raw["toolName"].as_str().unwrap_or_default().into(),
                raw.get("args").cloned().unwrap_or(Value::Null),
                ToolExecution::Running(Value::Null),
            )));
        }
        let tool = Arc::make_mut(self.tools.iter_mut().find(|tool| tool.id == id).unwrap());
        if let Some(parent) = raw["parentToolCallId"].as_str() {
            tool.parent = Some(parent.into());
        }
        match kind {
            "tool_execution_start" => tool.duration_ms = None,
            "tool_execution_end" => tool.duration_ms = raw["durationMs"].as_u64(),
            _ => {}
        }
        let previous = match (kind, &tool.execution) {
            ("tool_execution_start", _) => &Value::Null,
            (
                _,
                ToolExecution::Running(value)
                | ToolExecution::Complete(value)
                | ToolExecution::Failed(value),
            ) => value,
        };
        let output = raw
            .get("partialResult")
            .or_else(|| raw.get("result"))
            .unwrap_or(previous)
            .clone();
        tool.execution = match kind {
            "tool_execution_start" => ToolExecution::Running(output),
            "tool_execution_end" if raw["isError"].as_bool().unwrap_or(false) => {
                ToolExecution::Failed(output)
            }
            "tool_execution_end" => ToolExecution::Complete(output),
            _ => match &tool.execution {
                ToolExecution::Running(_) => ToolExecution::Running(output),
                ToolExecution::Complete(_) => ToolExecution::Complete(output),
                ToolExecution::Failed(_) => ToolExecution::Failed(output),
            },
        };
    }
}

#[cfg(test)]
mod tests {
    use super::super::{ConversationState, Session, SessionError, Submission};
    use gpui_kit::{AppContext, Task, TestAppContext};
    use std::prelude::v1::test;
    use tokio::sync::oneshot;

    #[gpui_kit::test]
    fn stop_request_can_retry_and_preserves_an_unrelated_error(cx: &mut TestAppContext) {
        cx.update(gupi_pi_runtime::init);
        cx.update(crate::host::install_headless);
        let state = cx.new(|cx| ConversationState::new("unused-pi".into(), cx));
        let (reject, first) = oneshot::channel();
        state.update(cx, |state, cx| {
            let mut session = Session::from_rpc_messages(&[]);
            session.error = Some(SessionError::Runtime("another error".into()));
            state.sessions.insert("fixture".into(), session);
            state.request_stop("fixture", async { first.await.unwrap() }, cx);
            state.request_stop("fixture", async { panic!("duplicate abort") }, cx);
        });
        cx.run_until_parked();
        state.read_with(cx, |state, _| {
            let session = &state.sessions["fixture"];
            assert!(session.stopping());
            assert!(!session.interrupted());
            assert!(session.stop_error().is_none());
        });

        reject.send(Err("abort rejected".into())).unwrap();
        cx.run_until_parked();
        state.read_with(cx, |state, _| {
            let session = &state.sessions["fixture"];
            assert!(session.running());
            assert!(!session.stopping());
            assert!(!session.interrupted());
            assert_eq!(session.stop_error(), Some("abort rejected"));
            assert_eq!(session.runtime_error(), Some("another error"));
        });

        let (accept, second) = oneshot::channel();
        state.update(cx, |state, cx| {
            state.request_stop("fixture", async { second.await.unwrap() }, cx);
        });
        accept.send(Ok(())).unwrap();
        cx.run_until_parked();
        state.update(cx, |state, _| {
            let session = state.sessions.get_mut("fixture").unwrap();
            assert!(session.stopping());
            assert!(!session.interrupted());
            session.settle_stop(true);
            assert!(!session.stopping());
            assert!(session.interrupted());
            assert!(session.stop_error().is_none());
            assert_eq!(session.runtime_error(), Some("another error"));
        });
    }

    #[test]
    fn late_reply_cannot_change_a_settled_run_or_another_attempt() {
        use super::{StopState, StopTarget};

        for aborted in [false, true] {
            let mut stop = StopState::default();
            let old = stop.begin(StopTarget::Run).unwrap();
            stop.settle(aborted);
            let current = stop.begin(StopTarget::Run).unwrap();
            assert_eq!(stop.reply(old, Ok(())), None);
            assert_eq!(stop.reply(old, Err("late failure".into())), None);
            assert!(stop.pending());
            assert!(stop.error().is_none());
            assert_eq!(
                stop.reply(current, Err("current failure".into())),
                Some(false)
            );
            assert_eq!(stop.error(), Some("current failure"));
        }
    }

    #[gpui_kit::test]
    fn first_agent_start_reopens_stop_only_if_the_request_already_returned(
        cx: &mut TestAppContext,
    ) {
        cx.update(gupi_pi_runtime::init);
        cx.update(crate::host::install_headless);
        for ack_before_start in [false, true] {
            for rejected in [false, true] {
                let state = cx.new(|cx| ConversationState::new("unused-pi".into(), cx));
                let (complete, response) = oneshot::channel();
                let mut complete = Some(complete);
                let result = || {
                    if rejected {
                        Err("abort rejected".into())
                    } else {
                        Ok(())
                    }
                };
                state.update(cx, |state, cx| {
                    let mut session = Session::from_rpc_messages(&[]);
                    session.run = super::RunState::Idle;
                    let (result, _) = oneshot::channel();
                    session.submission = Submission::Sending {
                        _task: Task::ready(()),
                        result,
                        sent_to_pi: true,
                    };
                    state.sessions.insert("fixture".into(), session);
                    state.request_stop("fixture", async { response.await.unwrap() }, cx);
                    assert!(state.sessions["fixture"].stopping());
                });
                if ack_before_start {
                    complete.take().unwrap().send(result()).unwrap();
                    cx.run_until_parked();
                }
                let acknowledged_before_start = ack_before_start && !rejected;
                state.update(cx, |state, cx| {
                    let session = state.sessions.get_mut("fixture").unwrap();
                    assert_eq!(session.stopping(), !ack_before_start || !rejected);
                    session.agent_started();
                    assert!(!session.interrupted());
                    assert_eq!(
                        session.stopping(),
                        !ack_before_start,
                        "a stop acknowledged before the run started must become available again",
                    );
                    if session.stopping() {
                        state.request_stop("fixture", async { panic!("duplicate abort") }, cx);
                    }
                });
                if let Some(complete) = complete {
                    complete.send(result()).unwrap();
                    cx.run_until_parked();
                }
                state.update(cx, |state, cx| {
                    let session = state.sessions.get_mut("fixture").unwrap();
                    assert!(!session.interrupted());
                    assert_eq!(session.stopping(), !rejected && !acknowledged_before_start);
                    assert_eq!(session.stop_error(), rejected.then_some("abort rejected"));
                    if acknowledged_before_start {
                        state.request_stop("fixture", async { Ok(()) }, cx);
                        assert!(state.sessions["fixture"].stopping());
                    }
                });
                cx.run_until_parked();
                state.update(cx, |state, _| {
                    let session = state.sessions.get_mut("fixture").unwrap();
                    assert_eq!(session.stopping(), !rejected);
                    assert!(!session.interrupted());
                    session.settle_stop(acknowledged_before_start);
                    assert!(!session.stopping());
                    assert_eq!(session.interrupted(), acknowledged_before_start);
                });
            }
        }
    }

    #[test]
    fn a_prompt_that_never_starts_releases_its_pending_stop() {
        let mut stop = super::StopState::default();
        let generation = stop.begin(super::StopTarget::SubmittedPrompt).unwrap();
        assert_eq!(stop.reply(generation, Ok(())), Some(false));
        stop.prompt_did_not_start();
        assert!(!stop.pending());
        assert_eq!(stop.reply(generation, Ok(())), None);
    }

    #[test]
    fn standalone_operation_can_finish_on_its_abort_reply() {
        let mut stop = super::StopState::default();
        let generation = stop.begin(super::StopTarget::Operation).unwrap();
        assert_eq!(stop.reply(generation, Ok(())), Some(true));
        assert!(!stop.pending());
    }
}
