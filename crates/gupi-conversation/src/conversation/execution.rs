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
    pending: Option<StopAttempt>,
    pub(super) error: Option<String>,
}

struct StopAttempt {
    generation: u64,
    waits_for_run: bool,
}

impl StopState {
    pub(super) fn pending(&self) -> bool {
        self.pending.is_some()
    }

    pub(super) fn generation(&self) -> u64 {
        self.generation
    }

    pub(super) fn begin(&mut self, waits_for_run: bool) -> Option<u64> {
        if self.pending() {
            return None;
        }
        self.generation = self.generation.wrapping_add(1);
        self.pending = Some(StopAttempt {
            generation: self.generation,
            waits_for_run,
        });
        self.error = None;
        Some(self.generation)
    }

    pub(super) fn reply(&mut self, generation: u64, result: Result<(), String>) -> Option<bool> {
        let attempt = self
            .pending
            .as_ref()
            .filter(|a| a.generation == generation)?;
        // Even a successful abort response can refer to a run that finished
        // normally just before Pi handled the command.
        if result.is_ok() && attempt.waits_for_run {
            return Some(false);
        }
        self.pending = None;
        self.error = result.err();
        Some(self.error.is_none())
    }

    pub(super) fn settle(&mut self, aborted: bool) {
        self.pending = None;
        if aborted {
            self.error = None;
        }
    }

    pub(super) fn reset(&mut self) {
        self.settle(true);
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
        if let Some(duration) = raw["durationMs"].as_u64() {
            tool.duration_ms = Some(duration);
        }
        let previous = match &tool.execution {
            ToolExecution::Running(value)
            | ToolExecution::Complete(value)
            | ToolExecution::Failed(value) => value,
        };
        let output = raw
            .get("partialResult")
            .or_else(|| raw.get("result"))
            .unwrap_or(previous)
            .clone();
        tool.execution = match kind {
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
    use super::super::{ConversationState, Session, SessionError};
    use gpui_kit::{AppContext, TestAppContext};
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
        use super::StopState;

        for aborted in [false, true] {
            let mut stop = StopState::default();
            let old = stop.begin(true).unwrap();
            stop.settle(aborted);
            let current = stop.begin(true).unwrap();
            assert_eq!(stop.reply(old, Ok(())), None);
            assert_eq!(stop.reply(old, Err("late failure".into())), None);
            assert!(stop.pending());
            assert!(stop.error.is_none());
            assert_eq!(
                stop.reply(current, Err("current failure".into())),
                Some(false)
            );
            assert_eq!(stop.error.as_deref(), Some("current failure"));
        }
    }

    #[test]
    fn standalone_operation_can_finish_on_its_abort_reply() {
        let mut stop = super::StopState::default();
        let generation = stop.begin(false).unwrap();
        assert_eq!(stop.reply(generation, Ok(())), Some(true));
        assert!(!stop.pending());
    }
}
