//! Conversation ownership and source-bound RPC routing; views never own a Pi process.
mod catalog;
mod command;
mod compaction;
mod content;
mod deletion;
mod diagnostics;
mod execution;
mod export;
mod loading;
mod messages;
mod model_change;
mod navigation;
mod prewarm;
mod queue;
mod reads;
mod reconnect;
mod renaming;
mod shell;
mod temporary;
use crate::draft::{Draft, DraftNode};
use crate::history::DisplayMessage;
use crate::session_catalog;
use crate::session_catalog::Discovery;
use crate::session_catalog::SessionInfo;
use catalog::CatalogState;
use catalog::Message as CatalogMessage;
use catalog::ScanWork;
use catalog::Update as CatalogUpdate;
use command::SessionCommand;
use content::Transcript;
pub use content::{BodyState, LoadStage};
use execution::RunState;
pub use execution::{RetryProgress, ToolExecution};
use gpui_kit::component::input::InputContent;
use gpui_kit::*;
use gpui_operation::Transition;
use gupi_pi_runtime::InstanceId;
use gupi_pi_runtime::PiEvent;
use gupi_resources::paths;
use gupi_resources::persistence;
use loading::CoreRead;
use loading::ModelChange;
use loading::ReadScope;
use loading::ReadState;
use pi_rpc::Client;
use pi_rpc::ConnectionState;
use pi_rpc::LaunchOptions;
use pi_rpc::protocol;
use pi_rpc::protocol::Event;
use pi_rpc::protocol::Model;
use pi_rpc::protocol::Prompt;
use pi_rpc::protocol::StreamingBehavior;
use pi_rpc::protocol::UiMethod;
use pi_rpc::protocol::UiReply;
use reads::ThinkingLevels;
use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::collections::HashSet;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;
use std::time::Instant;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;
pub use temporary::trash_workspace;

#[non_exhaustive]
pub struct PendingUi {
    pub request: protocol::ExtensionRequest,
    pub selection: Option<Entity<gpui_kit::component::questionnaire::QuestionnaireState>>,
    pub text: String,
    pub deadline: Option<Instant>,
}

impl PendingUi {
    pub fn new(
        request: protocol::ExtensionRequest,
        selection: Option<Entity<gpui_kit::component::questionnaire::QuestionnaireState>>,
        text: String,
        deadline: Option<Instant>,
    ) -> Self {
        Self {
            request,
            selection,
            text,
            deadline,
        }
    }
}

fn pending_selection(
    method: &UiMethod,
    cx: &mut App,
) -> Option<Entity<gpui_kit::component::questionnaire::QuestionnaireState>> {
    use gpui_kit::component::questionnaire::QuestionnaireChoiceDefinition;
    use gpui_kit::component::questionnaire::QuestionnaireItemDefinition;
    use gpui_kit::component::questionnaire::QuestionnaireState;
    let UiMethod::Select { title, options, .. } = method else {
        return None;
    };
    let item = QuestionnaireItemDefinition::new("answer", title.clone())
        .with_required(true)
        .with_choices(options.iter().enumerate().map(|(ix, option)| {
            QuestionnaireChoiceDefinition::new(ix.to_string(), option.clone())
        }));
    Some(cx.new(|cx| {
        QuestionnaireState::new(vec![item], cx).expect("unique request option identities")
    }))
}

#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct Widget {
    pub lines: Vec<String>,
    pub below: bool,
}
impl Widget {
    pub fn new(lines: Vec<String>, below: bool) -> Self {
        Self { lines, below }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Activity {
    Idle,
    Loading,
    Running,
    Failed,
    Waiting,
}
#[derive(Clone)]
#[non_exhaustive]
pub struct ToolActivity {
    pub id: String,
    pub name: String,
    pub args: Value,
    /// Direct caller from Pi's parentToolCallId; IDs remain opaque.
    pub parent: Option<String>,
    /// Only present when Pi supplied a duration.
    pub duration_ms: Option<u64>,
    pub execution: ToolExecution,
}
impl ToolActivity {
    pub fn new(id: String, name: String, args: Value, execution: ToolExecution) -> Self {
        Self {
            id,
            name,
            args,
            parent: None,
            duration_ms: None,
            execution,
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum ConnectionPurpose {
    Conversation,
    ModelOptions,
}
#[derive(Default)]
enum Submission {
    #[default]
    Idle,
    Sending {
        _task: Task<()>,
        result: tokio::sync::oneshot::Sender<bool>,
        sent_to_pi: bool,
    },
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionError {
    ReconnectUnconfirmed,
    Runtime(String),
    /// The message owns the error text; retain only its execution status here.
    Response,
}
/// Borrowed query results expose data and status, never the owner's Task handles.
pub struct ReadView<'a, T>(&'a ReadState<T>);
impl<'a, T> ReadView<'a, T> {
    pub fn data(&self) -> Option<&'a T> {
        self.0.data()
    }
    pub fn error(&self) -> Option<&'a str> {
        self.0.error()
    }
    pub fn running(&self) -> bool {
        self.0.running()
    }
    pub fn is_idle(&self) -> bool {
        matches!(self.0, ReadState::Idle)
    }
}
pub struct ReadStatus<'a> {
    running: bool,
    error: Option<&'a str>,
    unconfirmed: bool,
}
impl<'a> ReadStatus<'a> {
    pub fn running(&self) -> bool {
        self.running
    }
    pub fn error(&self) -> Option<&'a str> {
        self.error
    }
    pub fn unconfirmed(&self) -> bool {
        self.unconfirmed
    }
}
pub struct CatalogView<'a>(&'a CatalogState<Task<()>>);
impl<'a> CatalogView<'a> {
    pub fn data(&self) -> Option<&'a session_catalog::Catalog> {
        self.0.data()
    }
    pub fn error(&self) -> Option<&'a str> {
        self.0.error()
    }
    pub fn running(&self) -> bool {
        self.0.running()
    }
    pub fn progress(&self) -> Option<session_catalog::ScanProgress> {
        self.0.progress()
    }
}
pub use session_catalog::ScanProgress;

#[derive(Debug)]
pub enum DraftRejection {
    QuotedCommandUnsupported,
    InvalidQuoteBoundary(Vec<String>),
}

pub struct Session {
    info: SessionInfo,
    internal: bool,
    replenish: bool,
    directory: Option<Task<()>>,
    draft: Draft,
    preparing: bool,
    attachments: Vec<crate::attachments::Attachment>,
    attachment_order: Vec<String>,
    attachments_read: Option<Task<()>>,
    pending_template: Option<gupi_resources::composer_resources::PendingTemplate>,
    instance: Option<InstanceId>,
    connection_purpose: ConnectionPurpose,
    binding: u64,
    /// Last observed Pi snapshot, also retained after disconnect for display.
    /// Connection availability comes from the instance/client, not this cache.
    state: Option<protocol::SessionState>,
    transcript: Transcript,
    live: Vec<DisplayMessage>,
    shell: shell::Shell,
    message_stream: Option<messages::MessageStream>,
    last_message_update: Option<(u64, usize)>,
    run: RunState,
    tools: Vec<Arc<ToolActivity>>,
    models: ReadState<Vec<Model>>,
    commands: ReadState<Vec<protocol::SlashCommand>>,
    thinking_levels: ReadState<ThinkingLevels>,
    stats: ReadState<protocol::SessionStats>,
    fork_messages: ReadState<Vec<protocol::ForkMessage>>,
    model_change: ModelChange,
    pending_ui: VecDeque<PendingUi>,
    unread: bool,
    notices: Vec<crate::notifications::NoticeContent>,
    statuses: BTreeMap<String, String>,
    widgets: BTreeMap<String, Widget>,
    extension_title: Option<String>,
    error: Option<SessionError>,
    compacting: bool,
    retrying: bool,
    retry: Option<execution::RetryProgress>,
    summary_retry: Option<execution::RetryProgress>,
    history_dirty: bool,
    settings_event_revision: u64,
    usage_revision: u64,
    stop: execution::StopState,
    interrupted: bool,
    draft_revision: u64,
    draft_rejection: Option<DraftRejection>,
    content_revision: u64,
    tool_revision: u64,
    message_revision: u64,
    pending_count: usize,
    queued: Option<protocol::ClearedQueue>,
    command: SessionCommand,
    core_read: CoreRead,
    event_revision: u64,
    model_revision: u64,
    read_serial: u64,
    submission: Submission,
    /// Submitted composer text, oldest first; filled from the transcript once.
    input_history: Option<Vec<String>>,
}
const INPUT_HISTORY_LIMIT: usize = 100;
impl Session {
    fn set_editor_text(&mut self, text: &str) -> bool {
        if self.draft.markdown() == text {
            return false;
        }
        let draft = self.draft.with_editor_text(text);
        if self.draft == draft {
            return false;
        }
        self.draft = draft;
        self.draft_changed();
        true
    }

    pub fn draft_rejection(&self) -> Option<&DraftRejection> {
        self.draft_rejection.as_ref()
    }

    fn draft_changed(&mut self) {
        self.draft_revision += 1;
        self.draft_rejection = None;
    }

    /// Produces the actual message sent through the Pi prompt RPC.
    fn message_for_draft(
        &self,
        command_text: &str,
        known_command: bool,
    ) -> Result<String, DraftRejection> {
        if let Some(template) = &self.pending_template {
            let prefix = gupi_resources::composer_resources::template_message(
                &template.name,
                &template.body,
                "",
            );
            if prefix.starts_with('/') {
                if self.draft.quotes().next().is_some() {
                    return Err(DraftRejection::QuotedCommandUnsupported);
                }
                return Ok(gupi_resources::composer_resources::template_message(
                    &template.name,
                    &template.body,
                    command_text,
                ));
            }
            return self
                .draft
                .prompt_text(&prefix)
                .map_err(|invalid| DraftRejection::InvalidQuoteBoundary(invalid.0));
        }
        let dispatch = known_command
            || command_text.starts_with("/skill:")
            || (command_text.starts_with('/') && self.commands.data().is_none());
        if dispatch && self.draft.quotes().next().is_some() {
            return Err(DraftRejection::QuotedCommandUnsupported);
        }
        self.draft
            .prompt_text("")
            .map_err(|invalid| DraftRejection::InvalidQuoteBoundary(invalid.0))
    }

    pub fn info(&self) -> &SessionInfo {
        &self.info
    }
    pub fn input_history(&self) -> &[String] {
        self.input_history.as_deref().unwrap_or_default()
    }
    fn record_input(&mut self, text: &str) {
        let history = self.input_history.get_or_insert_with(Vec::new);
        if text.trim().is_empty() || history.last().is_some_and(|last| last == text) {
            return;
        }
        history.push(text.to_owned());
        if history.len() > INPUT_HISTORY_LIMIT {
            history.remove(0);
        }
    }
    // A resumed session recalls the user messages on its current path, as Pi does.
    fn seed_input_history(&mut self) {
        if self.input_history.is_some() {
            return;
        }
        let texts: Vec<_> = self
            .history()
            .messages(self.history().leaf.as_deref())
            .iter()
            .filter(|message| message.role() == "user")
            .map(DisplayMessage::text)
            .collect();
        self.input_history = Some(Vec::new());
        for text in texts {
            self.record_input(&text);
        }
    }
    pub fn draft(&self) -> InputContent {
        self.draft.command_content()
    }
    pub fn document(&self) -> &Draft {
        &self.draft
    }
    pub fn quotes(&self) -> Vec<Arc<crate::quotes::QuoteAttachment>> {
        self.draft.quotes().cloned().collect()
    }
    pub fn attachment_order(&self) -> &[String] {
        &self.attachment_order
    }
    pub fn attachments(&self) -> &Vec<crate::attachments::Attachment> {
        &self.attachments
    }
    pub fn pending_template(&self) -> &Option<gupi_resources::composer_resources::PendingTemplate> {
        &self.pending_template
    }
    pub fn has_instance(&self) -> bool {
        self.instance.is_some()
    }
    pub fn binding(&self) -> u64 {
        self.binding
    }
    pub fn state(&self) -> &Option<protocol::SessionState> {
        &self.state
    }
    pub fn live(&self) -> &Vec<DisplayMessage> {
        &self.live
    }
    pub fn tools(&self) -> &Vec<Arc<ToolActivity>> {
        &self.tools
    }
    pub fn models(&self) -> ReadView<'_, Vec<Model>> {
        ReadView(&self.models)
    }
    pub fn commands(&self) -> ReadView<'_, Vec<protocol::SlashCommand>> {
        ReadView(&self.commands)
    }
    pub fn thinking_levels(&self) -> ReadView<'_, ThinkingLevels> {
        ReadView(&self.thinking_levels)
    }
    pub fn stats(&self) -> ReadView<'_, protocol::SessionStats> {
        ReadView(&self.stats)
    }
    pub fn fork_messages(&self) -> ReadView<'_, Vec<protocol::ForkMessage>> {
        ReadView(&self.fork_messages)
    }
    pub fn model_change(&self) -> ReadStatus<'_> {
        ReadStatus {
            running: self.model_change.running(),
            error: self.model_change.error(),
            unconfirmed: self.model_change.unconfirmed(),
        }
    }
    pub fn pending_ui(&self) -> &VecDeque<PendingUi> {
        &self.pending_ui
    }
    pub fn unread(&self) -> bool {
        self.unread
    }
    pub fn notices(&self) -> &Vec<crate::notifications::NoticeContent> {
        &self.notices
    }
    pub fn statuses(&self) -> &BTreeMap<String, String> {
        &self.statuses
    }
    pub fn widgets(&self) -> &BTreeMap<String, Widget> {
        &self.widgets
    }
    pub fn extension_title(&self) -> &Option<String> {
        &self.extension_title
    }
    pub fn error(&self) -> &Option<SessionError> {
        &self.error
    }
    pub fn compacting(&self) -> bool {
        self.compacting
    }
    pub fn retry(&self) -> &Option<execution::RetryProgress> {
        &self.retry
    }
    pub fn summary_retry(&self) -> &Option<execution::RetryProgress> {
        &self.summary_retry
    }
    pub fn stopping(&self) -> bool {
        self.stop.pending()
    }
    pub fn stop_error(&self) -> Option<&str> {
        self.stop.error()
    }
    fn settle_stop(&mut self, aborted: bool) {
        self.stop.settle(aborted);
        self.interrupted = aborted;
    }
    fn agent_started(&mut self) {
        let initial = !self.running();
        self.stop.agent_started(initial);
        self.message_stream = None;
        self.tools.clear();
        self.tool_revision += 1;
        self.run.start();
        self.error = None;
        self.interrupted = false;
    }
    pub fn interrupted(&self) -> bool {
        self.interrupted
    }
    pub fn content_revision(&self) -> u64 {
        self.content_revision
    }
    /// Invalidates tool projections for history, tool payload or execution changes,
    /// independently of ordinary streamed text/thinking deltas.
    pub fn tool_projection_revision(&self) -> (u64, u64, bool) {
        (
            self.history().revision,
            self.tool_revision,
            self.active_messages().is_some(),
        )
    }
    pub fn pending_count(&self) -> usize {
        self.pending_count
    }
    pub fn queued(&self) -> &Option<protocol::ClearedQueue> {
        &self.queued
    }
    pub fn is_reconnecting(&self) -> bool {
        self.command.reconnecting()
    }
    pub fn is_exporting(&self) -> bool {
        self.command.exporting()
    }
    pub fn is_compacting(&self) -> bool {
        self.compacting || self.command.compacting()
    }
    pub fn is_clearing_queue(&self) -> bool {
        self.command.clearing_queue()
    }
    pub fn is_command_running(&self) -> bool {
        self.command.running()
    }
    pub fn core_read(&self) -> ReadStatus<'_> {
        ReadStatus {
            running: self.core_read.running(),
            error: self.core_read.error(),
            unconfirmed: false,
        }
    }

    pub fn can_read_attachments(&self) -> bool {
        !self.is_reading_attachments()
    }

    pub fn is_reading_attachments(&self) -> bool {
        self.attachments_read.is_some()
    }

    pub fn runtime_error(&self) -> Option<&str> {
        match &self.error {
            Some(SessionError::Runtime(message)) => Some(message),
            Some(SessionError::Response | SessionError::ReconnectUnconfirmed) | None => None,
        }
    }

    pub fn new(info: SessionInfo, draft: String) -> Self {
        let transcript = if info.path.as_os_str().is_empty() {
            Transcript::New
        } else {
            Transcript::Unloaded
        };
        Self {
            info,
            internal: false,
            replenish: false,
            directory: None,
            draft: draft.into(),
            preparing: false,
            attachments: Vec::new(),
            attachment_order: Vec::new(),
            attachments_read: None,
            pending_template: None,
            instance: None,
            connection_purpose: ConnectionPurpose::Conversation,
            binding: 0,
            state: None,
            transcript,
            live: vec![],
            shell: shell::Shell::default(),
            message_stream: None,
            last_message_update: None,
            run: RunState::Idle,
            tools: vec![],
            models: ReadState::Idle,
            commands: ReadState::Idle,
            thinking_levels: ReadState::Idle,
            stats: ReadState::Idle,
            fork_messages: ReadState::Idle,
            model_change: ModelChange::Idle,
            pending_ui: VecDeque::new(),
            unread: false,
            notices: Vec::new(),
            statuses: BTreeMap::new(),
            widgets: BTreeMap::new(),
            extension_title: None,
            error: None,
            compacting: false,
            retrying: false,
            retry: None,
            summary_retry: None,
            history_dirty: false,
            settings_event_revision: 0,
            usage_revision: 0,
            stop: execution::StopState::default(),
            interrupted: false,
            draft_revision: 0,
            draft_rejection: None,
            content_revision: 0,
            tool_revision: 0,
            message_revision: 0,
            pending_count: 0,
            queued: None,
            command: SessionCommand::Idle,
            core_read: CoreRead::Idle,
            event_revision: 0,
            model_revision: 0,
            read_serial: 0,
            submission: Submission::Idle,
            input_history: None,
        }
    }
    fn finish_submission(&mut self, accepted: bool) {
        match std::mem::take(&mut self.submission) {
            Submission::Sending { result, .. } => {
                let _ = result.send(accepted);
            }
            Submission::Idle => {}
        }
    }
    fn accept_submission(
        &mut self,
        revision: Option<u64>,
        used_template: bool,
        attachment_ids: &[String],
        quote_ids: &[String],
    ) -> bool {
        self.finish_submission(true);
        let mut changed = false;
        if used_template {
            self.pending_template = None;
        }
        self.attachments.retain(|a| !attachment_ids.contains(&a.id));
        self.attachment_order
            .retain(|id| self.attachments.iter().any(|a| &a.id == id));
        // Extension editor updates belong to the next submission.
        if revision == Some(self.draft_revision) {
            changed |= !self.draft.is_empty();
            self.draft = Draft::default();
            self.draft_changed();
        } else if !quote_ids.is_empty() {
            let before = self.draft.quotes().count();
            self.draft
                .retain_quotes(|quote| !quote_ids.contains(&quote.id));
            changed |= before != self.draft.quotes().count();
        }
        changed
    }
    fn fail_submission(&mut self, error: String, cx: &mut Context<ConversationState>) {
        if self.submitting() {
            self.finish_submission(false);
            cx.emit(ConversationEvent::Notify {
                message: error.into(),
                error: true,
            });
        }
    }
    fn clear_extension_ui(&mut self) {
        self.pending_ui.clear();
        self.extension_title = None;
        self.statuses.clear();
        self.widgets.clear();
    }
    pub fn active_messages(&self) -> Option<&HashSet<String>> {
        self.run.active_messages()
    }
    pub fn run_started_at(&self) -> Option<i64> {
        self.run.started_at()
    }
    pub fn running(&self) -> bool {
        self.active_messages().is_some()
    }
    pub fn submitting(&self) -> bool {
        !matches!(self.submission, Submission::Idle)
    }
    pub fn can_edit_draft(&self) -> bool {
        !self.preparing
            && !self.submitting()
            && (!self.command.running() || self.command.clearing_queue())
            && self.state.is_some()
            && !matches!(
                self.core_read,
                CoreRead::PreparingDirectory | CoreRead::CheckingFile { .. }
            )
    }
    pub fn busy(&self) -> bool {
        self.preparing
            || self.running()
            || self.compacting
            || self.command.compacting()
            || self.retrying
            || self.stopping()
            || self.pending_count > 0
            || self.submitting()
    }
    pub fn activity(&self) -> Activity {
        if !self.pending_ui.is_empty() {
            Activity::Waiting
        } else if self.error.is_some() || self.state.is_none() && self.core_read.error().is_some() {
            Activity::Failed
        } else if self.busy() || self.shell_running() {
            Activity::Running
        } else if matches!(self.command, SessionCommand::Deleting { .. })
            || matches!(
                self.core_read,
                CoreRead::PreparingDirectory | CoreRead::CheckingFile { .. }
            )
            || self.instance.is_some() && self.state.is_none()
        {
            Activity::Loading
        } else {
            Activity::Idle
        }
    }
    pub fn composer_empty(&self) -> bool {
        self.draft.command_content().text().trim().is_empty()
            && self.draft.quotes().next().is_none()
            && self.attachments.is_empty()
            && self.attachments_read.is_none()
    }
    /// Only a successful final response may be sent back to another application.
    pub fn completed_answer(&self) -> Option<String> {
        if self.busy() || self.interrupted || !self.pending_ui.is_empty() {
            return None;
        }
        self.final_answer_text()
    }
    // The final-state event decides completion. A prompt response may still be
    // awaiting UI processing and must not gate the event's notification.
    fn final_answer_text(&self) -> Option<String> {
        let messages = self.messages(None);
        let last = messages
            .iter()
            .rev()
            .find(|m| matches!(m.role(), "user" | "assistant"))?;
        if last.role() != "assistant" || last.value["stopReason"] != "stop" {
            return None;
        }
        let text = if let Some(start) = last.final_part() {
            last.value["content"]
                .as_array()?
                .iter()
                .skip(start)
                .filter(|part| part["type"] == "text")
                .filter_map(|part| part["text"].as_str())
                .collect::<Vec<_>>()
                .join("\n")
        } else {
            last.text()
        };
        (!text.trim().is_empty()).then_some(text)
    }
    pub fn last_assistant_text(&self) -> Option<String> {
        self.messages(None)
            .into_iter()
            .rev()
            .find(|m| {
                m.role() == "assistant"
                    && !(m.value["stopReason"] == "aborted" && m.text().is_empty())
            })
            .map(|m| m.text())
            .filter(|text| !text.is_empty())
    }
    pub fn messages(&self, preview: Option<&str>) -> Vec<DisplayMessage> {
        #[cfg(feature = "performance")]
        let _span = tracing::debug_span!(target: "gupi::performance", "messages.snapshot", history_entries = self.history().entries.len(), live_messages = self.live.len()).entered();
        let leaf = preview
            .and_then(|id| self.history().preview_leaf(id))
            .or_else(|| self.history().leaf.clone());
        let mut messages = self.history().messages(leaf.as_deref());
        // Live rows belong to the current leaf; previews on its path still show them.
        let current = preview.is_none_or(|id| self.history().on_current_path(id));
        if current {
            #[cfg(feature = "performance")]
            let _span = tracing::debug_span!(target: "gupi::performance", "messages.merge_live", history_messages = messages.len(), live_messages = self.live.len()).entered();
            for message in &self.live {
                let signature = message.signature();
                if let Some(existing) = messages.iter_mut().find(|m| m.signature() == signature) {
                    existing.value = message.value.clone();
                    existing.live_revision = message.live_revision;
                    existing.completed_at = message
                        .completed_at
                        .map(|live_end| existing.completed_at.unwrap_or(live_end));
                    existing.final_answer_part =
                        message.final_answer_part.or(existing.final_answer_part);
                } else {
                    messages.push(message.clone());
                }
            }
        }
        if current {
            messages.extend(self.shell.messages().cloned());
        }
        messages
    }

    pub fn message_update_since(&self, revision: u64) -> Option<&DisplayMessage> {
        // A skipped revision may include a history replacement or structural
        // change. Only one consecutive streaming update can reuse the UI rows.
        let (updated, index) = self.last_message_update?;
        (revision.checked_add(1) == Some(self.content_revision) && updated == self.content_revision)
            .then(|| self.live.get(index))
            .flatten()
    }
}
#[derive(Default, Serialize, Deserialize)]
struct WorkspaceFile {
    #[serde(default)]
    drafts: Vec<DraftFile>,
}
#[derive(Serialize, Deserialize)]
struct DraftFile {
    key: String,
    #[serde(default)]
    session_id: Option<String>,
    cwd: PathBuf,
    path: PathBuf,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    draft: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    quotes: Vec<crate::quotes::QuoteAttachment>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    document: Option<StoredDraft>,
}
#[derive(Serialize, Deserialize)]
#[serde(tag = "version")]
enum StoredDraft {
    #[serde(rename = "1")]
    V1 { content: Draft },
}
struct Snapshot {
    state: protocol::SessionState,
    entries: Option<protocol::Entries>,
}
async fn snapshot(
    client: &Client,
    scope: ReadScope,
) -> Result<Snapshot, (&'static str, pi_rpc::Error)> {
    client
        .ready()
        .await
        .map_err(|error| ("connection_ready", error))?;
    let state = client
        .get_state()
        .await
        .map_err(|error| ("state_read", error))?;
    let entries = if scope >= ReadScope::History {
        Some(
            client
                .get_entries()
                .await
                .map_err(|error| ("history_read", error))?,
        )
    } else {
        None
    };
    Ok(Snapshot { state, entries })
}
/// A batch of invalidations, delivered after the current GPUI update.
#[derive(Default)]
#[non_exhaustive]
pub struct Changes {
    pub catalog: bool,
    pub progress: bool,
    pub selection: bool,
    pub bodies: HashSet<String>,
    /// true means navigation metadata may have changed; false is controls only.
    pub sessions: BTreeMap<String, bool>,
}
impl Changes {
    pub fn affects(&self, key: Option<&String>) -> bool {
        self.selection || key.is_some_and(|key| self.sessions.contains_key(key))
    }
}
fn publish(change: impl FnOnce(&mut Changes) + 'static, cx: &mut Context<ConversationState>) {
    let owner = cx.weak_entity();
    cx.defer(move |cx| {
        let _ = owner.update(cx, |state, cx| {
            let schedule = state.pending_changes.is_none();
            change(state.pending_changes.get_or_insert_with(Changes::default));
            if schedule {
                let owner = cx.weak_entity();
                cx.defer(move |cx| {
                    let _ = owner.update(cx, |state, cx| {
                        if let Some(changes) = state.pending_changes.take() {
                            cx.emit(ConversationEvent::Changed(changes));
                            cx.notify();
                        }
                    });
                });
            }
        });
    });
}
pub fn notify(cx: &mut Context<ConversationState>) {
    publish(|changes| changes.catalog = true, cx);
}
fn notify_session(key: &str, cx: &mut Context<ConversationState>) {
    let key = key.to_owned();
    publish(
        move |changes| {
            changes.sessions.insert(key, true);
        },
        cx,
    );
}
fn notify_controls(key: &str, cx: &mut Context<ConversationState>) {
    let key = key.to_owned();
    publish(
        move |changes| {
            changes.sessions.entry(key).or_insert(false);
        },
        cx,
    );
}
fn notify_body(key: &str, cx: &mut Context<ConversationState>) {
    let key = key.to_owned();
    publish(
        move |changes| {
            changes.bodies.insert(key);
        },
        cx,
    );
}
fn notify_selection(cx: &mut Context<ConversationState>) {
    publish(|changes| changes.selection = true, cx);
}
fn notify_progress(cx: &mut Context<ConversationState>) {
    publish(|changes| changes.progress = true, cx);
}
pub enum ConversationEvent {
    Changed(Changes),
    Attention(crate::notifications::Notice),
    Notify {
        message: crate::feedback::Feedback,
        error: bool,
    },
}
/// Why the saved workspace cannot be used, with the underlying error for disclosure.
pub enum WorkspaceRecovery {
    Corrupt(String),
    Inaccessible(String),
}

pub struct ConversationState {
    sessions: BTreeMap<String, Session>,
    selected: Option<String>,
    catalog: CatalogState<Task<()>>,
    storage_error: Option<String>,
    workspace_recovery: Option<WorkspaceRecovery>,
    temporary: bool,
    prewarm: prewarm::Prewarm,
    command: PathBuf,
    discovery: Discovery,
    restore_task: Option<Task<()>>,
    workspace_path: Result<PathBuf, String>,
    workspace_loaded: bool,
    scan_serial: u64,
    discovered_projects: BTreeSet<PathBuf>,
    pending_projects: BTreeSet<PathBuf>,
    pending_changes: Option<Changes>,
    save_task: Option<Task<()>>,
    revision: u64,
    serial: u64,
    draining: bool,
    _subscriptions: Vec<Subscription>,
}
impl EventEmitter<ConversationEvent> for ConversationState {}
/// Result of an application shortcut's Pi preparation, applied atomically by the model.
#[non_exhaustive]
pub struct PreparedTemplate {
    pub snapshot: protocol::SessionState,
    pub attachments: Vec<crate::attachments::Attachment>,
    pub template: gupi_resources::composer_resources::PendingTemplate,
    pub name: String,
    pub text: String,
}
impl PreparedTemplate {
    pub fn new(
        snapshot: protocol::SessionState,
        attachments: Vec<crate::attachments::Attachment>,
        template: gupi_resources::composer_resources::PendingTemplate,
        name: String,
        text: String,
    ) -> Self {
        Self {
            snapshot,
            attachments,
            template,
            name,
            text,
        }
    }
}
impl ConversationState {
    pub fn sessions(&self) -> &BTreeMap<String, Session> {
        &self.sessions
    }
    pub fn selected(&self) -> &Option<String> {
        &self.selected
    }
    pub fn catalog(&self) -> CatalogView<'_> {
        CatalogView(&self.catalog)
    }
    pub fn storage_error(&self) -> &Option<String> {
        &self.storage_error
    }
    pub fn workspace_recovery(&self) -> Option<&WorkspaceRecovery> {
        self.workspace_recovery.as_ref()
    }

    pub fn workspace_file(&self) -> Option<&Path> {
        self.workspace_path.as_deref().ok()
    }

    pub fn can_recover_workspace(&self) -> bool {
        matches!(self.workspace_recovery, Some(WorkspaceRecovery::Corrupt(_)))
            && self.restore_task.is_none()
            && !self.draining
    }

    pub fn is_temporary(&self) -> bool {
        self.temporary
    }

    pub fn edit_extension_text(&mut self, key: &str, id: &str, text: String) {
        if let Some(p) = self
            .sessions
            .get_mut(key)
            .and_then(|s| s.pending_ui.front_mut())
            .filter(|p| p.request.id == id)
        {
            p.text = text;
        }
    }
    pub fn begin_preparation(&mut self, key: &str, cx: &mut Context<Self>) -> bool {
        if self.draining {
            return false;
        }
        let Some(session) = self
            .sessions
            .get_mut(key)
            .filter(|s| !s.busy() && !s.command.running())
        else {
            return false;
        };
        session.preparing = true;
        notify_session(key, cx);
        true
    }
    pub fn complete_preparation(
        &mut self,
        key: &str,
        prepared: PreparedTemplate,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.draining {
            return false;
        }
        let Some(session) = self.sessions.get_mut(key).filter(|s| s.preparing) else {
            return false;
        };
        session.state = Some(prepared.snapshot);
        session.preparing = false;
        session.attachment_order = prepared.attachments.iter().map(|a| a.id.clone()).collect();
        session.attachments = prepared.attachments;
        session.pending_template = Some(prepared.template);
        session.info.name = Some(prepared.name);
        self.set_draft(key, prepared.text, cx);
        self.maintain_prewarm(key, cx);
        true
    }
    pub fn finish_preparation(&mut self, key: &str, error: Option<String>, cx: &mut Context<Self>) {
        if let Some(session) = self.sessions.get_mut(key) {
            session.preparing = false;
            if let Some(error) = error {
                session.error = Some(SessionError::Runtime(error));
            }
            notify_session(key, cx);
        }
    }

    pub fn attach_images(&mut self, key: String, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        self.load_attachments(
            key,
            async move { smol::unblock(move || crate::attachments::from_paths(paths)).await },
            cx,
        );
    }

    pub fn attach_image(
        &mut self,
        key: String,
        name: String,
        bytes: Vec<u8>,
        cx: &mut Context<Self>,
    ) {
        self.load_attachments(
            key,
            async move {
                smol::unblock(move || {
                    crate::attachments::Attachment::from_image(name, &bytes).map(|item| vec![item])
                })
                .await
            },
            cx,
        );
    }

    /// Dropping the session cancels its read; a picker completing during shutdown cannot restart it.
    fn load_attachments(
        &mut self,
        key: String,
        future: impl Future<Output = Result<Vec<crate::attachments::Attachment>, String>> + 'static,
        cx: &mut Context<Self>,
    ) {
        if self.draining {
            return;
        }
        let Some(session) = self
            .sessions
            .get_mut(&key)
            .filter(|s| s.can_edit_draft() && !s.is_reading_attachments())
        else {
            return;
        };
        let target = key.clone();
        session.attachments_read = Some(cx.spawn(async move |owner, cx| {
            let result = future.await;
            let _ = owner.update(cx, |state, cx| {
                let Some(session) = state.sessions.get_mut(&target) else {
                    return;
                };
                session.attachments_read = None;
                match result {
                    Ok(items) => {
                        session
                            .attachment_order
                            .extend(items.iter().map(|a| a.id.clone()));
                        session.attachments.extend(items);
                        session.draft_rejection = None;
                    }
                    Err(error) => session.error = Some(SessionError::Runtime(error)),
                }
                notify_session(&target, cx);
            });
        }));
        notify_session(&key, cx);
    }

    pub fn attachment_error(&mut self, key: &str, error: String, cx: &mut Context<Self>) {
        if let Some(session) = self.sessions.get_mut(key).filter(|s| s.can_edit_draft()) {
            session.error = Some(SessionError::Runtime(error));
            notify_session(key, cx);
        }
    }

    pub fn remove_attachment(&mut self, key: &str, id: &str, cx: &mut Context<Self>) {
        if let Some(session) = self.sessions.get_mut(key).filter(|s| s.can_edit_draft()) {
            session.attachments.retain(|a| a.id != id);
            session.draft_rejection = None;
            session.attachment_order.retain(|item| item != id);
            notify_session(key, cx);
        }
    }

    pub fn new(command: PathBuf, cx: &mut Context<Self>) -> Self {
        let workspace_path = paths::config_dir()
            .map(|path| path.join("conversations.toml"))
            .map_err(|error| error.to_string());
        Self::with_workspace_path(command, workspace_path, cx)
    }

    fn with_workspace_path(
        command: PathBuf,
        workspace_path: Result<PathBuf, String>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.global::<crate::host::Host>();
        let owner = cx.entity().downgrade();
        cx.defer(move |cx| {
            if let Some(owner) = owner.upgrade() {
                crate::host::attach(&owner, cx);
            }
        });
        let pi = gupi_pi_runtime::global(cx);
        let subscriptions = vec![
            cx.subscribe(&pi, |this, _, event: &PiEvent, cx| this.on_event(event, cx)),
            cx.subscribe(
                &pi,
                |this, _, event: &gupi_pi_runtime::ConnectionChanged, cx| {
                    this.connection_changed(event.instance(), cx)
                },
            ),
        ];
        let discovery = Discovery::environment().unwrap_or_else(|_| Discovery::fallback());
        Self {
            sessions: BTreeMap::new(),
            selected: None,
            catalog: CatalogState::Idle,
            storage_error: None,
            workspace_recovery: None,
            temporary: false,
            prewarm: prewarm::Prewarm::default(),
            command,
            discovery,
            restore_task: None,
            workspace_path,
            workspace_loaded: false,
            scan_serial: 0,
            discovered_projects: BTreeSet::new(),
            pending_projects: BTreeSet::new(),
            pending_changes: None,
            save_task: None,
            revision: 0,
            serial: 0,
            draining: false,
            _subscriptions: subscriptions,
        }
    }
    pub fn mark_read(&mut self, key: &str, cx: &mut Context<Self>) {
        if let Some(session) = self.sessions.get_mut(key)
            && session.unread
        {
            session.unread = false;
            notify_session(key, cx);
        }
    }
    pub fn clear_notices(&mut self, key: &str, cx: &mut Context<Self>) {
        if let Some(session) = self.sessions.get_mut(key)
            && !session.notices.is_empty()
        {
            session.notices.clear();
            notify_controls(key, cx);
        }
    }
    pub fn set_command(&mut self, command: PathBuf) {
        self.command = command;
    }
    pub fn load(&mut self, cx: &mut Context<Self>) {
        if self.temporary {
            self.new_draft(None, cx);
            return;
        }
        if self.restore_task.is_some() || self.draining {
            return;
        }
        // Restore workspace state and the catalog without creating an implicit
        // foreground session. Opening a project or conversation is explicit.
        let workspace_path = self.workspace_path.clone();
        let task = cx.spawn(async move |owner, cx| {
            let saved = smol::unblock(move || {
                let path = workspace_path.map_err(WorkspaceRecovery::Inaccessible)?;
                read_workspace(&path)
            })
            .await;
            let _ = owner.update(cx, |this, cx| {
                match saved {
                    Ok(saved) => {
                        this.restore_drafts(saved);
                        this.workspace_loaded = true;
                        this.storage_error = None;
                        this.workspace_recovery = None;
                    }
                    Err(problem) => {
                        this.workspace_loaded = false;
                        this.workspace_recovery = Some(problem);
                    }
                }
                this.restore_task = None;
                this.scan(cx);
                notify(cx);
            });
        });
        self.restore_task = Some(task);
        notify(cx);
    }
    pub fn backup_and_reset_workspace(&mut self, cx: &mut Context<Self>) {
        if !self.can_recover_workspace() {
            return;
        }
        let Ok(path) = self.workspace_path.clone() else {
            return;
        };
        let drafts = self.file();
        let revision = self.revision;
        self.restore_task = Some(cx.spawn(async move |owner, cx| {
            let result = smol::unblock(move || backup_and_save_workspace(&path, &drafts)).await;
            let _ = owner.update(cx, |this, cx| {
                this.restore_task = None;
                match result {
                    Ok(backup) => {
                        this.workspace_loaded = true;
                        this.storage_error = None;
                        this.workspace_recovery = None;
                        cx.emit(ConversationEvent::Notify {
                            message: crate::feedback::Feedback::WorkspaceBackedUp(backup),
                            error: false,
                        });
                        if this.revision != revision {
                            this.save_changes(cx);
                        }
                    }
                    Err(error) => {
                        this.workspace_recovery = Some(WorkspaceRecovery::Inaccessible(error));
                    }
                }
                this.discover_pending_projects(cx);
                notify(cx);
            });
        }));
        notify(cx);
    }

    fn restore_drafts(&mut self, saved: WorkspaceFile) {
        for draft in saved.drafts.into_iter().filter(|draft| {
            draft.document.is_some() || !draft.draft.is_empty() || !draft.quotes.is_empty()
        }) {
            self.sessions.entry(draft.key.clone()).or_insert_with(|| {
                let mut session = Session::new(
                    SessionInfo {
                        path: draft.path,
                        id: draft.session_id.unwrap_or(draft.key),
                        cwd: draft.cwd,
                        name: None,
                        first_message: String::new(),
                        activity: String::new(),
                        parent_session: None,
                    },
                    String::new(),
                );
                session.draft = match draft.document {
                    Some(StoredDraft::V1 { content }) => content,
                    None => Draft::from_legacy(&draft.draft, draft.quotes),
                };
                session
            });
        }
    }
    pub fn scanning(&self) -> bool {
        self.restore_task.is_some() || self.catalog.running()
    }
    pub fn scan(&mut self, cx: &mut Context<Self>) {
        if self.catalog.running() {
            self.catalog.transition(CatalogMessage::QueueRefresh);
            return;
        }
        self.scan_scope(None, cx);
    }
    fn discover_project(&mut self, cwd: PathBuf, cx: &mut Context<Self>) {
        if self.discovered_projects.contains(&cwd) {
            return;
        }
        if self.scanning() {
            self.pending_projects.insert(cwd);
        } else {
            self.scan_scope(Some(cwd), cx);
        }
    }
    fn discover_pending_projects(&mut self, cx: &mut Context<Self>) {
        if self.scanning() {
            return;
        }
        while let Some(project) = self.pending_projects.pop_first() {
            if !self.discovered_projects.contains(&project) {
                self.discover_project(project, cx);
                break;
            }
        }
    }
    fn scan_scope(&mut self, project: Option<PathBuf>, cx: &mut Context<Self>) {
        if self.temporary || self.scanning() || self.draining {
            return;
        }
        let before: BTreeMap<_, _> = self
            .sessions
            .iter()
            .map(|(key, s)| (key.clone(), s.info.clone()))
            .collect();
        let options = self.discovery.clone();
        let known = self
            .sessions
            .values()
            .map(|s| s.info.cwd.clone())
            .collect::<Vec<_>>();
        let projects: BTreeSet<_> = project
            .iter()
            .cloned()
            .chain(
                project
                    .is_none()
                    .then_some(known.clone())
                    .into_iter()
                    .flatten(),
            )
            .collect();
        let worker_project = project.clone();
        self.scan_serial += 1;
        let id = self.scan_serial;
        let cancel = Arc::new(AtomicBool::new(false));
        let worker_cancel = cancel.clone();
        let task = cx.spawn(async move |owner, cx| {
            let (sender, receiver) = smol::channel::unbounded();
            let scan = smol::unblock(move || {
                let report = |value| {
                    let _ = sender.try_send(value);
                };
                match worker_project {
                    Some(cwd) => {
                        session_catalog::scan_project(&options, &cwd, &worker_cancel, report)
                    }
                    None => session_catalog::scan(&options, &known, &worker_cancel, report),
                }
                .map_err(|error| error.to_string())
            });
            let receive = async {
                while let Ok(value) = receiver.recv().await {
                    if owner
                        .update(cx, |this, cx| {
                            if this
                                .catalog
                                .transition(CatalogMessage::Progress { id, value })
                                == CatalogUpdate::Changed
                            {
                                notify_progress(cx);
                            }
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            };
            let (mut result, ()) = smol::future::zip(scan, receive).await;
            let _ = owner.update(cx, |this, cx| {
                if let Ok(catalog) = &mut result {
                    for (key, session) in &this.sessions {
                        if before.get(key) != Some(&session.info)
                            && !session.info.path.as_os_str().is_empty()
                            && let Some(info) = catalog
                                .sessions
                                .iter_mut()
                                .find(|info| info.path == session.info.path)
                        {
                            *info = session.info.clone();
                        }
                    }
                }
                if let Ok(catalog) = &mut result
                    && let Some(project) = &project
                    && let Some(previous) = this.catalog.data()
                {
                    catalog.sessions.extend(
                        previous
                            .sessions
                            .iter()
                            .filter(|s| &s.cwd != project)
                            .cloned(),
                    );
                    catalog
                        .directories
                        .extend(previous.directories.iter().cloned());
                }
                let success = result.is_ok();
                if let CatalogUpdate::Finished { rescan } = this
                    .catalog
                    .transition(CatalogMessage::Finish { id, result })
                {
                    if success {
                        this.discovered_projects.extend(projects);
                        if let Some(catalog) = this.catalog.data() {
                            this.discovered_projects
                                .extend(catalog.sessions.iter().map(|s| s.cwd.clone()));
                        }
                        this.apply_catalog(cx);
                    }
                    if rescan {
                        this.scan(cx);
                    } else {
                        this.discover_pending_projects(cx);
                    }
                    notify_progress(cx);
                }
            });
        });
        self.catalog
            .transition(CatalogMessage::Start(ScanWork::new(id, task, cancel)));
        notify_progress(cx);
    }
    fn apply_catalog(&mut self, cx: &mut Context<Self>) {
        let Some(catalog) = self.catalog.data() else {
            return;
        };
        let by_path = catalog
            .sessions
            .iter()
            .map(|info| (info.key(), info))
            .collect::<BTreeMap<_, _>>();
        for session in self.sessions.values_mut() {
            // Locally created conversations keep their draft key after Pi gives
            // them a file path. Match metadata by that path, not by the alias.
            if session.instance.is_none()
                && let Some(info) = by_path.get(&session.info.key())
            {
                if session.info.cwd != info.cwd {
                    session.tool_revision += 1;
                }
                session.info = (*info).clone();
            }
        }
        // Discovery only updates navigation metadata. Opening a session
        // remains an explicit user action, including after a refresh.
        notify(cx);
    }
    pub fn draining(&self) -> bool {
        self.draining
    }
    pub fn current(&self) -> Option<&Session> {
        self.selected.as_ref().and_then(|k| self.sessions.get(k))
    }
    pub fn infos(&self) -> Vec<(String, SessionInfo)> {
        let mut infos: BTreeMap<_, _> = self
            .catalog
            .data()
            .into_iter()
            .flat_map(|catalog| &catalog.sessions)
            .map(|i| (i.key(), i.clone()))
            .collect();
        // The local draft key stays stable even after Pi creates its session file.
        for (key, s) in &self.sessions {
            if s.internal {
                continue;
            }
            if !s.info.path.as_os_str().is_empty() {
                infos.remove(&s.info.key());
            }
            infos.insert(key.clone(), s.info.clone());
        }
        let mut result = infos.into_iter().collect::<Vec<_>>();
        if self.temporary {
            result.sort_by(|(ak, _), (bk, _)| ak.cmp(bk));
        } else {
            result.sort_by(|(ak, a), (bk, b)| b.activity.cmp(&a.activity).then(ak.cmp(bk)));
        }
        result
    }
    /// User-requested new pages reuse an unsent ordinary draft. Template tasks
    /// deliberately keep calling `new_draft` to obtain an independent instance.
    pub fn new_or_reuse(&mut self, cwd: Option<PathBuf>, cx: &mut Context<Self>) {
        if self.draining {
            return;
        }
        let cwd = cwd
            .or_else(|| self.current().map(|s| s.info.cwd.clone()))
            .unwrap_or_else(|| self.discovery.current.clone());
        if !self.temporary {
            self.discover_project(cwd.clone(), cx);
        }
        let reusable = |s: &Session| {
            !s.internal && (self.temporary || s.info.cwd == cwd)
                && !matches!(s.transcript, Transcript::Unloaded)
                && !s.busy()
                && !s.command.running()
                // Temporary in-memory instances cannot recover after exiting.
                && (!self.temporary
                    || (s.error.is_none()
                        && s.core_read.error().is_none()
                        && (s.binding == 0 || s.instance.is_some())))
                && s.pending_template.is_none()
                && s.pending_ui.is_empty()
                && s.info.first_message.is_empty()
                && s.empty_conversation()
        };
        let key = self
            .selected
            .as_ref()
            .filter(|key| self.sessions.get(*key).is_some_and(reusable))
            .cloned()
            .or_else(|| {
                self.sessions
                    .iter()
                    .find(|(_, s)| reusable(s))
                    .map(|(key, _)| key.clone())
            });
        if let Some(key) = key {
            self.open(&key, cx);
        } else {
            self.new_draft(Some(cwd), cx);
        }
    }

    pub fn new_draft(&mut self, cwd: Option<PathBuf>, cx: &mut Context<Self>) {
        if self.draining {
            return;
        }
        if self.temporary {
            let _ = self.new_temporary(false, cx);
            return;
        }
        self.insert_draft(cwd);
        self.connect_selected(cx);
        notify_session(self.selected.as_ref().unwrap(), cx);
        notify_selection(cx);
    }
    fn connect_selected(&mut self, cx: &mut Context<Self>) {
        if let Some(key) = self.selected.clone() {
            self.connect(&key, cx);
        }
    }
    fn insert_draft(&mut self, cwd: Option<PathBuf>) {
        if let Ok(key) = self.create_draft(cwd) {
            self.selected = Some(key);
        }
    }
    fn create_draft(&mut self, cwd: Option<PathBuf>) -> Result<String, String> {
        let cwd = cwd
            .or_else(|| self.current().map(|s| s.info.cwd.clone()))
            .unwrap_or_else(|| self.discovery.current.clone());
        self.serial += 1;
        let key = format!(
            "draft-{}-{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos(),
            self.serial
        );
        let cwd = if self.temporary {
            match paths::temporary_dir() {
                Ok(root) => root.join(&key),
                Err(error) => {
                    self.storage_error = Some(error.to_string());
                    return Err(error.to_string());
                }
            }
        } else {
            cwd
        };
        self.sessions.insert(
            key.clone(),
            Session::new(
                SessionInfo {
                    path: PathBuf::new(),
                    id: key.clone(),
                    cwd,
                    name: None,
                    first_message: String::new(),
                    activity: String::new(),
                    parent_session: None,
                },
                String::new(),
            ),
        );
        Ok(key)
    }
    pub fn open(&mut self, key: &str, cx: &mut Context<Self>) {
        if self.draining {
            return;
        }
        let existing = self
            .sessions
            .iter()
            .find(|(_, s)| !s.info.path.as_os_str().is_empty() && s.info.key() == key)
            .map(|(k, _)| k.clone());
        let key = existing.unwrap_or_else(|| key.to_owned());
        if !self.sessions.contains_key(&key) {
            if let Some(info) = self
                .catalog
                .data()
                .into_iter()
                .flat_map(|catalog| &catalog.sessions)
                .find(|i| i.key() == key)
            {
                self.sessions
                    .insert(key.clone(), Session::new(info.clone(), String::new()));
            } else {
                return;
            }
        }
        self.select_existing(&key, cx);
        self.connect(&key, cx);
    }
    /// Navigate to a retained session without starting or reconnecting Pi.
    pub fn select_existing(&mut self, key: &str, cx: &mut Context<Self>) {
        if self.draining || self.sessions.get(key).is_none_or(|s| s.internal) {
            return;
        }
        if self.selected.as_deref() != Some(key) {
            self.selected = Some(key.to_owned());
            notify_selection(cx);
        }
    }
    pub fn connect(&mut self, key: &str, cx: &mut Context<Self>) {
        self.connect_for(key, ConnectionPurpose::Conversation, cx);
    }
    fn connect_for(&mut self, key: &str, purpose: ConnectionPurpose, cx: &mut Context<Self>) {
        if self.draining {
            return;
        }
        let Some(s) = self.sessions.get_mut(key) else {
            return;
        };
        // An exited in-memory instance cannot resume its lost model context.
        if self.temporary && s.binding > 0 && s.instance.is_none() {
            return;
        }
        // Conversation work can join a connection started for model options.
        // A model read never downgrades a pending conversation open.
        if purpose == ConnectionPurpose::Conversation
            || s.instance.is_none() && !s.core_read.running()
        {
            s.connection_purpose = if s.info.path.as_os_str().is_empty() {
                purpose
            } else {
                ConnectionPurpose::Conversation
            };
        }
        if s.instance.is_some() || s.command.running() || s.core_read.running() {
            return;
        }
        if self.temporary {
            let directory = s.info.cwd.clone();
            let key = key.to_owned();
            let binding = s.binding;
            s.core_read = CoreRead::PreparingDirectory;
            s.directory = Some(cx.spawn(async move |owner, cx| {
                let result = smol::unblock(move || std::fs::create_dir_all(directory)).await;
                let _ = owner.update(cx, |this, cx| {
                    let Some(s) = this.sessions.get_mut(&key).filter(|s| s.binding == binding)
                    else {
                        return;
                    };
                    s.directory = None;
                    if result.is_err() {
                        s.log_failure("directory_prepare", "io");
                    }
                    s.core_read
                        .finish(result.as_ref().err().map(ToString::to_string));
                    if result.is_ok() {
                        this.launch(&key, cx);
                    }
                    notify_session(&key, cx);
                    this.maintain_prewarm(&key, cx);
                });
            }));
        } else if !s.info.path.as_os_str().is_empty() {
            let path = s.info.path.clone();
            let expected_id = s.info.id.clone();
            let expected_cwd = s.info.cwd.clone();
            let key = key.to_owned();
            let binding = s.binding;
            s.error = None;
            s.core_read = CoreRead::CheckingFile { _task: cx.spawn(async move |owner, cx| {
                let result = smol::unblock(move || session_catalog::read_metadata(&path).map_err(|e| e.to_string())).await;
                let _ = owner.update(cx, |this, cx| {
                    let Some(s) = this.sessions.get_mut(&key).filter(|s| s.binding == binding && matches!(s.core_read, CoreRead::CheckingFile { .. })) else { return; };
                    s.core_read.finish(None);
                    match result {
                        Ok(info) if info.cwd == expected_cwd && (info.id == expected_id || expected_id.starts_with("draft-") || expected_id == key) => {
                            s.info = info; this.launch(&key, cx);
                        }
                        Ok(_) => { s.log_failure("session_file_read", "identity_changed"); let error = "Session identity or working directory changed; refresh the session catalog.".to_owned(); s.core_read.finish(Some(error.clone())); s.fail_submission(error, cx); }
                        Err(error) => { s.log_failure("session_file_read", "metadata"); s.core_read.finish(Some(error.clone())); s.fail_submission(error, cx); }
                    }
                    notify_session(&key, cx);
                });
            }) };
        } else {
            self.launch(key, cx);
        }
        notify_session(key, cx);
    }
    fn launch(&mut self, key: &str, cx: &mut Context<Self>) {
        if self.draining {
            return;
        }
        let Some(s) = self.sessions.get_mut(key) else {
            return;
        };
        let mut options = LaunchOptions::new(self.command.clone(), s.info.cwd.clone());
        if self.temporary {
            options.args.push("--no-session".into());
        }
        if !s.info.path.as_os_str().is_empty() {
            options
                .args
                .extend(["--session".into(), s.info.path.as_os_str().to_owned()]);
        }
        match gupi_pi_runtime::global(cx).update(cx, |pi, cx| pi.start(options, cx)) {
            Ok(id) => {
                s.reset_reads();
                s.stop.reset();
                s.instance = Some(id);
                s.binding += 1;
                s.error = None;
                s.state = None;
                s.queued = None;
                s.pending_count = 0;
            }
            Err(error) => {
                s.log_failure("connection_launch", error.category());
                s.error = Some(SessionError::Runtime(error.to_string()));
                s.fail_submission(error.to_string(), cx);
            }
        };
        notify_session(key, cx);
    }
    pub fn client(&self, key: &str, cx: &App) -> Option<Client> {
        let id = self.sessions.get(key)?.instance?;
        gupi_pi_runtime::global(cx)
            .read(cx)
            .client(id)
            .ok()
            .flatten()
    }
    fn connection_changed(&mut self, instance: InstanceId, cx: &mut Context<Self>) {
        let ids = self
            .sessions
            .iter()
            .filter_map(|(k, s)| {
                s.instance
                    .filter(|id| *id == instance)
                    .map(|id| (k.clone(), id))
            })
            .collect::<Vec<_>>();
        for (key, id) in ids {
            let result = gupi_pi_runtime::global(cx).read(cx).client(id);
            if self.sessions[&key].internal
                && (result.is_err()
                    || result.as_ref().is_ok_and(|client| {
                        client.as_ref().is_some_and(|client| {
                            matches!(client.state(), ConnectionState::Closed(_))
                        })
                    }))
            {
                tracing::warn!("Standby Pi connection failed");
                self.discard_standby(cx);
                continue;
            }
            match result {
                Ok(Some(client)) => match client.state() {
                    ConnectionState::Closed(report) => {
                        let s = self.sessions.get_mut(&key).unwrap();
                        s.log_exit(&report);
                        s.error = Some(SessionError::Runtime(
                            report.reason.map(|e| e.to_string()).unwrap_or_else(|| {
                                if report.stderr.is_empty() {
                                    "Pi connection closed".into()
                                } else {
                                    report.stderr.clone()
                                }
                            }),
                        ));
                        s.disconnect_shell();
                        s.instance = None;
                        s.run = RunState::Idle;
                        s.compacting = false;
                        s.retrying = false;
                        s.stop.reset();
                        s.clear_extension_ui();
                        s.reset_reads();
                        s.command.finish();
                        s.pending_count = 0;
                        s.queued = None;
                        s.finish_submission(false);
                        s.binding += 1;
                        cx.emit(ConversationEvent::Attention(crate::notifications::Notice {
                            key: key.clone(),
                            binding: s.binding,
                            kind: crate::notifications::Kind::Failed,
                            message: None,
                        }));
                        gupi_pi_runtime::global(cx)
                            .update(cx, |pi, cx| pi.close(id, cx))
                            .detach();
                    }
                    ConnectionState::Ready(initial)
                        if self.sessions[&key].state.is_none()
                            && matches!(self.sessions[&key].core_read, CoreRead::Idle) =>
                    {
                        if self.sessions[&key].connection_purpose == ConnectionPurpose::ModelOptions
                        {
                            // The handshake already supplies the current model.
                            // No history, statistics, fork list or catalog is needed
                            // merely to configure an untouched new conversation.
                            self.sessions.get_mut(&key).unwrap().state = Some(*initial);
                            self.read_models(&key, cx);
                            self.read_thinking(&key, cx);
                        } else {
                            self.refresh(&key, cx);
                        }
                    }
                    ConnectionState::Starting | ConnectionState::Closing => {
                        notify_controls(&key, cx);
                        continue;
                    }
                    _ => continue,
                },
                Err(error) => {
                    let s = self.sessions.get_mut(&key).unwrap();
                    if !matches!(error, pi_rpc::Error::Closed) {
                        s.log_failure("connection_launch", error.category());
                    }
                    s.error = Some(SessionError::Runtime(error.to_string()));
                    s.disconnect_shell();
                    s.stop.reset();
                    s.finish_submission(false);
                    s.instance = None;
                    s.reset_reads();
                    s.clear_extension_ui();
                    s.command.finish();
                    s.queued = None;
                    s.pending_count = 0;
                    s.binding += 1;
                    cx.emit(ConversationEvent::Attention(crate::notifications::Notice {
                        key: key.clone(),
                        binding: s.binding,
                        kind: crate::notifications::Kind::Failed,
                        message: None,
                    }));
                }
                Ok(None) => continue,
            }
            notify_session(&key, cx);
        }
    }
    pub fn read_visible_history(&mut self, key: &str, cx: &mut Context<Self>) {
        if self
            .sessions
            .get(key)
            .is_some_and(|s| s.history_dirty && matches!(s.core_read, CoreRead::Idle))
        {
            self.read_session(key, ReadScope::History, cx);
        }
    }
    pub fn refresh(&mut self, key: &str, cx: &mut Context<Self>) {
        self.read_session(key, ReadScope::Full, cx);
    }
    fn read_session(&mut self, key: &str, scope: ReadScope, cx: &mut Context<Self>) {
        if self.draining {
            return;
        }
        let Some(client) = self.client(key, cx) else {
            return;
        };
        let s = self.sessions.get_mut(key).unwrap();
        let scope = if s.state.is_none() {
            ReadScope::Full
        } else {
            scope
        };
        if matches!(
            s.command,
            SessionCommand::Forking { .. } | SessionCommand::Navigating { .. }
        ) {
            return;
        }
        if s.model_change.running() {
            s.model_change.queue_core_refresh();
            return;
        }
        if s.core_read.running() {
            s.core_read.queue(scope);
            return;
        }
        let identity = s.state.as_ref().map(|state| state.session_id.clone());
        let binding = s.binding;
        let event_revision = s.event_revision;
        let model_revision = s.model_revision;
        let history_revision = s.history().revision;
        let shell_completed = s.shell.completed_count();
        let task_key = key.to_owned();
        let task = cx.spawn(async move |owner, cx| {
            let key = task_key;
            let result = snapshot(&client, scope).await.and_then(|snapshot| {
                if identity
                    .as_ref()
                    .is_some_and(|id| *id != snapshot.state.session_id)
                {
                    Err((
                        "state_read",
                        pi_rpc::Error::Protocol(
                            "session changed while reading conversation".into(),
                        ),
                    ))
                } else {
                    Ok(snapshot)
                }
            });
            let _ = owner.update(cx, |this, cx| {
                if this.sessions.get(&key).is_none_or(|s| s.binding != binding) {
                    return;
                }
                let s = this.sessions.get_mut(&key).unwrap();
                let stale =
                    s.event_revision != event_revision || s.model_revision != model_revision;
                let mut again = s
                    .core_read
                    .finish(result.as_ref().err().map(|(_, error)| error.to_string()));
                let mut result = result;
                if let Ok(snapshot) = &mut result
                    && snapshot.entries.is_some()
                    && s.shell
                        .defer_history(shell_completed, snapshot.state.is_streaming)
                {
                    // Never combine authoritative shell rows with the temporary
                    // results that this particular read cannot yet replace.
                    snapshot.entries = None;
                    if s.shell.completed_count() > shell_completed {
                        again = Some(again.unwrap_or(ReadScope::History).max(ReadScope::History));
                    }
                }
                match result {
                    Ok(mut snapshot) if stale => {
                        // Deltas invalidate get_state, not the persisted entries returned
                        // by get_entries. Never replace a newer transcript or clear live
                        // output while applying this independent portion of the read.
                        let accept_entries = s.history().revision == history_revision;
                        let idle = !s.running() && !s.compacting && !s.retrying;
                        if accept_entries && let Some(entries) = snapshot.entries.take() {
                            if s.shell
                                .refreshed(shell_completed, snapshot.state.is_streaming)
                            {
                                s.content_revision += 1;
                            }
                            this.apply_history(&key, entries, cx);
                        }
                        // A queued append still needs its read while streaming. Without
                        // another request, the settled event will reconcile runtime state.
                        if let Some(next) = again {
                            this.read_session(&key, if idle { scope.max(next) } else { next }, cx);
                        } else if idle {
                            this.read_session(&key, scope, cx);
                        }
                    }
                    Ok(snapshot) => {
                        if snapshot.entries.is_some()
                            && s.shell
                                .refreshed(shell_completed, snapshot.state.is_streaming)
                        {
                            s.content_revision += 1;
                        }
                        this.apply_snapshot(&key, snapshot, scope, cx);
                        if let Some(next) = again {
                            this.read_session(&key, next, cx);
                        }
                    }
                    Err((stage, error)) => {
                        let s = this.sessions.get_mut(&key).unwrap();
                        if !matches!(error, pi_rpc::Error::Closed) {
                            s.log_failure(stage, error.category());
                        }
                        if s.command.reconnecting() {
                            s.command.finish();
                        }
                    }
                }
                this.maintain_prewarm(&key, cx);
                notify_session(&key, cx);
            });
        });
        self.sessions.get_mut(key).unwrap().core_read = CoreRead::Reading {
            _task: task,
            pending: None,
        };
        notify_session(key, cx);
    }
    /// Accept persisted entries without applying an older runtime snapshot.
    fn apply_history(&mut self, key: &str, entries: protocol::Entries, cx: &mut Context<Self>) {
        let s = self.sessions.get_mut(key).unwrap();
        let previous_revision = s.history().revision;
        s.transcript.replace(entries);
        s.seed_input_history();
        s.history_dirty = false;
        if s.history().revision != previous_revision {
            s.content_revision += 1;
            self.refresh_stats(key, cx);
            self.refresh_fork_messages(key, cx);
        }
    }
    fn apply_snapshot(
        &mut self,
        key: &str,
        snapshot: Snapshot,
        scope: ReadScope,
        cx: &mut Context<Self>,
    ) {
        let s = self.sessions.get_mut(key).unwrap();
        let model_changed = s.model_identity()
            != snapshot
                .state
                .model
                .as_ref()
                .map(|model| (model.provider.clone(), model.id.clone()));
        let old_identity = (s.info.id.clone(), s.info.path.clone());
        s.info.id = snapshot.state.session_id.clone();
        if let Some(path) = &snapshot.state.session_file
            && (!s.info.path.as_os_str().is_empty()
                || snapshot.entries.as_ref().is_some_and(|entries| {
                    entries.entries.iter().any(|e| {
                        e.data
                            .get("message")
                            .is_some_and(|m| m["role"] == "assistant")
                    })
                }))
        {
            s.info.path = PathBuf::from(path);
        }
        if !self.temporary || snapshot.state.session_name.is_some() {
            s.info.name = snapshot.state.session_name.clone();
        }
        let previous_history = s.history().revision;
        let had_live = !s.live.is_empty() || !s.tools.is_empty();
        let was_running = s.running();
        if let Some(entries) = snapshot.entries {
            s.tool_revision += 1;
            s.run.observe_streaming(snapshot.state.is_streaming);
            s.compacting = snapshot.state.is_compacting;
            if !s.running() && !s.compacting {
                s.retrying = false;
                s.retry = None;
                s.summary_retry = None;
            }
            s.transcript.replace(entries);
            s.seed_input_history();
            s.history_dirty = false;
            let saved = s
                .history()
                .messages(s.history().leaf.as_deref())
                .iter()
                .map(DisplayMessage::signature)
                .collect::<std::collections::HashSet<_>>();
            s.live.retain(|m| !saved.contains(&m.signature()));
            if !s.running() {
                s.live.clear();
                s.tools.clear();
            }
            for e in &s.transcript.history().entries {
                if let Some(m) = e.data.get("message") {
                    if m["role"] == "user" && s.info.first_message.is_empty() {
                        s.info.first_message =
                            session_catalog::summary(&session_catalog::text_content(m));
                    }
                    if matches!(m["role"].as_str(), Some("user" | "assistant"))
                        && e.timestamp > s.info.activity
                    {
                        s.info.activity = e.timestamp.clone();
                    }
                }
            }
        }
        s.pending_count = snapshot.state.pending_message_count;
        if s.pending_count == 0
            || s.queued
                .as_ref()
                .is_some_and(|q| q.steering.len() + q.follow_up.len() != s.pending_count)
        {
            s.queued = None;
        }
        s.state = Some(snapshot.state);
        if s.command.reconnecting() {
            s.command.finish();
        }
        if model_changed {
            s.model_revision += 1;
            s.thinking_levels.reset();
        }
        let history_changed = previous_history != s.history().revision;
        if history_changed || had_live && scope >= ReadScope::History || was_running != s.running()
        {
            s.content_revision += 1;
        }
        if !s.draft.is_empty() && old_identity != (s.info.id.clone(), s.info.path.clone()) {
            self.save_changes(cx);
        }
        if scope == ReadScope::Full {
            self.refresh_auxiliary(key, cx);
        } else {
            if history_changed {
                self.refresh_stats(key, cx);
                self.refresh_fork_messages(key, cx);
            }
            if model_changed {
                self.read_thinking(key, cx);
            }
        }
        self.maintain_prewarm(key, cx);
    }
    pub fn set_draft(&mut self, key: &str, text: String, cx: &mut Context<Self>) {
        self.set_draft_content(key, text.into(), cx);
    }
    pub fn add_quote(
        &mut self,
        key: &str,
        quote: crate::quotes::QuoteAttachment,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(session) = self
            .sessions
            .get_mut(key)
            .filter(|s| s.can_edit_draft() && s.pending_ui.is_empty())
        else {
            return false;
        };
        session.draft.push(DraftNode::quote(quote));
        session.draft_changed();
        self.save_changes(cx);
        notify_controls(key, cx);
        true
    }
    /// Save a comment while its owning draft is editable.
    pub fn edit_quote(
        &mut self,
        key: &str,
        id: &str,
        comment: String,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(session) = self
            .sessions
            .get_mut(key)
            .filter(|s| s.can_edit_draft() && s.pending_ui.is_empty())
        else {
            return false;
        };
        let Some(quote) = session.draft.quotes().find(|q| q.id == id) else {
            return false;
        };
        if quote.comment != comment {
            session.draft.set_comment(id, comment, "Comment: ");
            session.draft_changed();
            self.save_changes(cx);
            notify_controls(key, cx);
        }
        true
    }
    pub fn remove_quote(&mut self, key: &str, id: &str, cx: &mut Context<Self>) {
        let Some(session) = self
            .sessions
            .get_mut(key)
            .filter(|s| s.can_edit_draft() && s.pending_ui.is_empty())
        else {
            return;
        };
        let old = session.draft.quotes().count();
        session.draft.retain_quotes(|q| q.id != id);
        if old == session.draft.quotes().count() {
            return;
        }
        session.draft_changed();
        self.save_changes(cx);
        notify_controls(key, cx);
    }
    pub fn set_draft_content(&mut self, key: &str, text: InputContent, cx: &mut Context<Self>) {
        self.set_document(key, text.into(), cx);
    }
    pub fn set_document(&mut self, key: &str, draft: Draft, cx: &mut Context<Self>) {
        if let Some(s) = self.sessions.get_mut(key)
            && !s.submitting()
            && s.draft != draft
        {
            s.draft = draft;
            s.draft_changed();
            self.save_changes(cx);
            notify_controls(key, cx);
        }
    }
    pub fn dismiss_draft_rejection(&mut self, key: &str, cx: &mut Context<Self>) {
        if let Some(session) = self.sessions.get_mut(key)
            && session.draft_rejection.take().is_some()
        {
            notify_controls(key, cx);
        }
    }

    pub fn can_submit(&self, key: &str, cx: &App) -> bool {
        !self.draining
            && self
                .client(key, cx)
                .is_some_and(|client| matches!(client.state(), ConnectionState::Ready(_)))
            && self.sessions.get(key).is_some_and(|s| {
                s.state.is_some()
                    && !s.preparing
                    && s.attachments_read.is_none()
                    && !s.submitting()
                    && s.pending_ui.is_empty()
                    && !s.command.running()
                    && !s.model_change.running()
                    && !s.model_change.unconfirmed()
            })
    }
    pub fn send(&mut self, key: &str, mode: StreamingBehavior, cx: &mut Context<Self>) {
        let Some(s) = self.sessions.get(key) else {
            return;
        };
        let text = s.draft.command_content().text().to_string();
        let revision = s.draft_revision;
        self.submit_text(key, text, Some(revision), mode, cx);
    }
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    pub fn send_draft(
        &mut self,
        key: &str,
        cx: &mut Context<Self>,
    ) -> Option<tokio::sync::oneshot::Receiver<bool>> {
        let s = self.sessions.get(key)?;
        self.submit_text(
            key,
            s.draft.command_content().text().to_string(),
            Some(s.draft_revision),
            StreamingBehavior::Steer,
            cx,
        )
    }
    /// Submit transient command input without storing it in the conversation draft.
    pub fn send_text(
        &mut self,
        key: &str,
        text: String,
        mode: StreamingBehavior,
        cx: &mut Context<Self>,
    ) -> Option<tokio::sync::oneshot::Receiver<bool>> {
        self.submit_text(key, text, None, mode, cx)
    }
    fn submit_text(
        &mut self,
        key: &str,
        text: String,
        revision: Option<u64>,
        mode: StreamingBehavior,
        cx: &mut Context<Self>,
    ) -> Option<tokio::sync::oneshot::Receiver<bool>> {
        let attachments = if revision.is_some() {
            self.sessions.get(key)?.attachments.clone()
        } else {
            Vec::new()
        };
        let quote_ids = if revision.is_some() {
            self.sessions
                .get(key)?
                .draft
                .quotes()
                .map(|quote| quote.id.clone())
                .collect::<Vec<_>>()
        } else {
            Vec::new()
        };
        if (text.trim().is_empty() && attachments.is_empty() && quote_ids.is_empty())
            || !self.can_submit(key, cx)
        {
            return None;
        }
        let client = self.client(key, cx)?;
        let (reply, receiver) = tokio::sync::oneshot::channel();
        let s = self.sessions.get_mut(key)?;
        s.error = None;
        s.stop.clear_error();
        let stop_generation = s.stop.generation();
        let binding = s.binding;
        s.interrupted = false;
        let key = key.to_owned();
        let used_template = revision.is_some() && s.pending_template.is_some();
        let command = s
            .commands
            .data()
            .filter(|_| !used_template)
            .and_then(|commands| gupi_resources::composer_resources::command(&text, commands))
            .cloned();
        let command_content = s.draft.command_content();
        let template_files = command
            .as_ref()
            .filter(|command| {
                command.source == "prompt"
                    && revision.is_some()
                    && command_content.tokens().iter().any(|span| {
                        gupi_resources::composer_resources::file_path(span.token()).is_some()
                    })
            })
            .map(|command| {
                (
                    command
                        .source_info
                        .get("path")
                        .and_then(Value::as_str)
                        .map(PathBuf::from),
                    gupi_resources::composer_resources::file_positions(&command_content),
                )
            });
        let message = if revision.is_some() {
            match s.message_for_draft(&text, command.is_some()) {
                Ok(message) => message,
                Err(rejection) => {
                    s.draft_rejection = Some(rejection);
                    notify_controls(&key, cx);
                    return None;
                }
            }
        } else {
            text
        };
        let mut prompt = Prompt::new(message);
        notify_session(&key, cx);
        let attachment_ids: Vec<_> = attachments.iter().map(|a| a.id.clone()).collect();
        prompt.streaming_behavior = Some(mode);
        let template_unreadable = crate::feedback::Feedback::TemplateUnreadable;
        let template_unused = crate::feedback::Feedback::TemplateUnusedFiles;
        let template_quotes = crate::feedback::Feedback::TemplateUnclosedQuote;
        let task = cx.spawn(async move |owner, cx| {
            if let Some((path, positions)) = template_files {
                let validation = smol::unblock(move || {
                    let positions = positions.ok_or(template_quotes)?;
                    let body = path
                        .and_then(|path| std::fs::read_to_string(path).ok())
                        .ok_or(template_unreadable)?;
                    if gupi_resources::composer_resources::accepts_files(&body, positions) {
                        Ok(())
                    } else {
                        Err(template_unused)
                    }
                })
                .await;
                if let Err(message) = validation {
                    let _ = owner.update(cx, |this, cx| {
                        if let Some(s) = this
                            .sessions
                            .get_mut(&key)
                            .filter(|s| s.binding == binding && s.submitting())
                        {
                            s.finish_submission(false);
                            notify_controls(&key, cx);
                            cx.emit(ConversationEvent::Notify {
                                message,
                                error: true,
                            });
                        }
                    });
                    return;
                }
            }
            let prepared = smol::unblock(move || {
                for attachment in &attachments {
                    if let crate::attachments::Content::Image { image } = &attachment.content {
                        prompt.images.push(image.to_rpc_image()?);
                    }
                }
                Ok::<_, String>(prompt)
            })
            .await;
            // File encoding can finish after the user stops or replaces this session.
            let current = owner
                .update(cx, |this, cx| {
                    let Some(s) = this.sessions.get_mut(&key).filter(|s| {
                        s.binding == binding && matches!(s.submission, Submission::Sending { .. })
                    }) else {
                        return false;
                    };
                    if s.interrupted || s.stop.generation() != stop_generation {
                        s.finish_submission(false);
                        notify_session(&key, cx);
                        return false;
                    }
                    if let Submission::Sending { sent_to_pi, .. } = &mut s.submission {
                        *sent_to_pi = prepared.is_ok();
                    }
                    true
                })
                .unwrap_or(false);
            if !current {
                return;
            }
            let result = match prepared {
                Ok(prompt) => client
                    .prompt(prompt)
                    .await
                    .map_err(|error| ("input_submit", error.category(), error.to_string())),
                Err(error) => Err(("input_prepare", "attachment_encoding", error)),
            };
            let _ = owner.update(cx, |this, cx| {
                let Some(s) = this.sessions.get_mut(&key).filter(|s| {
                    s.binding == binding && matches!(s.submission, Submission::Sending { .. })
                }) else {
                    return;
                };
                let mut draft_changed = false;
                match result {
                    Ok(disposition) => {
                        // Queued and started inputs show up through Pi's queue and run events.
                        if disposition == pi_rpc::protocol::InputDisposition::Handled {
                            s.stop.prompt_did_not_start();
                            cx.emit(ConversationEvent::Notify {
                                message: crate::feedback::Feedback::InputHandled,
                                error: false,
                            });
                        }
                        draft_changed = s.accept_submission(
                            revision,
                            used_template,
                            &attachment_ids,
                            &quote_ids,
                        );
                    }
                    Err((stage, category, error)) => {
                        s.stop.prompt_did_not_start();
                        s.reject_submission(stage, category, error, cx);
                    }
                }
                if draft_changed {
                    this.save_changes(cx);
                }
                notify_session(&key, cx);
                if !this.sessions[&key].running() {
                    this.read_session(&key, ReadScope::History, cx);
                }
            });
        });
        s.submission = Submission::Sending {
            _task: task,
            result: reply,
            sent_to_pi: false,
        };
        if revision.is_some() {
            let text = s.draft.markdown();
            s.record_input(&text);
        }
        Some(receiver)
    }
    pub fn abort(&mut self, key: &str, cx: &mut Context<Self>) {
        if let Some(session) = self.sessions.get_mut(key).filter(|s| s.preparing) {
            crate::host::cancel_preparation(key, cx);
            session.preparing = false;
            session.interrupted = true;
            session.stop.reset();
            notify_session(key, cx);
            return;
        }
        let Some(client) = self.client(key, cx) else {
            return;
        };
        self.request_stop(
            key,
            async move {
                client
                    .abort()
                    .await
                    .map(|_| ())
                    .map_err(|error| error.to_string())
            },
            cx,
        );
    }

    fn request_stop(
        &mut self,
        key: &str,
        request: impl std::future::Future<Output = Result<(), String>> + 'static,
        cx: &mut Context<Self>,
    ) {
        let Some(s) = self.sessions.get_mut(key).filter(|s| s.busy()) else {
            return;
        };
        let binding = s.binding;
        let target = if s.running() {
            execution::StopTarget::Run
        } else if matches!(
            s.submission,
            Submission::Sending {
                sent_to_pi: true,
                ..
            }
        ) {
            execution::StopTarget::SubmittedPrompt
        } else {
            execution::StopTarget::Operation
        };
        let Some(generation) = s.stop.begin(target) else {
            return;
        };
        s.retry = None;
        s.summary_retry = None;
        let key = key.to_owned();
        notify_session(&key, cx);
        cx.spawn(async move |owner, cx| {
            let result = request.await;
            let _ = owner.update(cx, |this, cx| {
                let Some(s) = this.sessions.get_mut(&key).filter(|s| s.binding == binding) else {
                    return;
                };
                let Some(stopped) = s.stop.reply(generation, result) else {
                    return;
                };
                s.interrupted |= stopped;
                this.read_session(&key, ReadScope::History, cx);
                notify_session(&key, cx);
            });
        })
        .detach();
    }
    pub fn close(&mut self, key: &str, cx: &mut Context<Self>) {
        let Some(s) = self
            .sessions
            .get_mut(key)
            .filter(|s| !s.busy() && s.pending_ui.is_empty() && !s.command.running())
        else {
            return;
        };
        if let Some(id) = s.instance.take() {
            s.binding += 1;
            s.reset_reads();
            s.state = None;
            s.clear_extension_ui();
            s.command.finish();
            let closing = gupi_pi_runtime::global(cx).update(cx, |pi, cx| pi.close(id, cx));
            let key = key.to_owned();
            let task = cx.spawn(async move |owner, cx| {
                closing.await;
                let _ = owner.update(cx, |this, cx| {
                    if let Some(s) = this.sessions.get_mut(&key) {
                        s.command.finish();
                    }
                    notify_session(&key, cx);
                });
            });
            s.command = SessionCommand::Closing { _task: task };
        }
        notify_session(key, cx);
    }
    pub fn set_model(&mut self, key: &str, model: Model, cx: &mut Context<Self>) {
        if !self.sessions.get(key).is_some_and(|s| {
            s.pending_ui.is_empty()
                && !s.models.running()
                && s.models.error().is_none()
                && !s.model_change.unconfirmed()
                && s.model_options()
                    .iter()
                    .any(|m| m.provider == model.provider && m.id == model.id)
        }) {
            return;
        }
        self.change_model_setting(
            key,
            Some(protocol::Command::SetModel {
                provider: model.provider,
                model_id: model.id,
            }),
            cx,
        );
    }
    pub fn set_thinking(&mut self, key: &str, level: String, cx: &mut Context<Self>) {
        if !self.sessions.get(key).is_some_and(|s| {
            s.pending_ui.is_empty()
                && !s.thinking_levels.running()
                && s.thinking_levels.error().is_none()
                && !s.model_change.unconfirmed()
                && s.levels().contains(&level)
        }) {
            return;
        }
        self.change_model_setting(key, Some(protocol::Command::SetThinkingLevel { level }), cx);
    }
    pub fn fork(&mut self, key: &str, entry: String, cx: &mut Context<Self>) {
        self.fork_session(key, Some(entry), cx);
    }
    pub fn can_clone(&self, key: &str, cx: &App) -> bool {
        self.can_export(key, cx) && self.sessions[key].history().leaf.is_some()
    }
    pub fn clone_session(&mut self, key: &str, cx: &mut Context<Self>) {
        if self.can_clone(key, cx) {
            self.fork_session(key, None, cx);
        }
    }
    fn fork_session(&mut self, key: &str, entry: Option<String>, cx: &mut Context<Self>) {
        if self.temporary {
            return;
        }
        let Some(client) = self.client(key, cx) else {
            return;
        };
        let s = self.sessions.get_mut(key).unwrap();
        if s.busy()
            || s.command.running()
            || s.model_change.running()
            || s.model_change.unconfirmed()
            || !s.pending_ui.is_empty()
            || entry
                .as_ref()
                .is_some_and(|entry| !s.fork_options().iter().any(|m| &m.entry_id == entry))
        {
            return;
        }
        s.reset_reads();
        s.binding += 1;
        let binding = s.binding;
        let target = key.to_owned();
        let task_key = target.clone();
        let task = cx.spawn(async move |owner, cx| {
            let key = task_key;
            let result = match entry {
                Some(entry) => client.fork(entry).await,
                None => client.clone_session().await,
            };
            let _ = owner.update(cx, |this, cx| {
                let Some(source) = this.sessions.get_mut(&key).filter(|s| s.binding == binding)
                else {
                    return;
                };
                source.command.finish();
                match result {
                    Ok(fork) if !fork.cancelled => {
                        let instance = source.instance.take();
                        let cwd = source.info.cwd.clone();
                        let origin = source.info.path.to_string_lossy().into_owned();
                        let pending_ui = std::mem::take(&mut source.pending_ui);
                        let statuses = std::mem::take(&mut source.statuses);
                        let widgets = std::mem::take(&mut source.widgets);
                        let extension_title = source.extension_title.take();
                        source.state = None;
                        // Pi TUI uses the selected message for fork and an empty
                        // editor for clone. Loading history is independent.
                        this.insert_draft(Some(cwd));
                        let new_key = this.selected.clone().unwrap();
                        let session = this.sessions.get_mut(&new_key).unwrap();
                        session.info.parent_session = Some(origin);
                        session.draft = fork.text.into();
                        session.transcript = Transcript::Unloaded;
                        session.pending_ui = pending_ui;
                        session.statuses = statuses;
                        session.widgets = widgets;
                        session.extension_title = extension_title;
                        session.instance = instance;
                        session.binding = binding + 1;
                        if !session.draft.is_empty() {
                            this.save_changes(cx);
                        }
                        this.refresh(&new_key, cx);
                        notify_session(&new_key, cx);
                        notify_selection(cx);
                    }
                    Ok(_) => {
                        this.refresh(&key, cx);
                    }
                    Err(error) => {
                        source.error = Some(SessionError::Runtime(error.to_string()));
                        this.refresh_auxiliary(&key, cx);
                    }
                }
                notify_session(&key, cx);
            });
        });
        self.sessions.get_mut(&target).unwrap().command = SessionCommand::Forking { _task: task };
        notify_session(&target, cx);
    }
    pub fn reply(&mut self, key: &str, id: &str, reply: UiReply, cx: &mut Context<Self>) {
        let Some(client) = self.client(key, cx) else {
            return;
        };
        let Some(s) = self.sessions.get_mut(key) else {
            return;
        };
        if !s
            .pending_ui
            .front()
            .is_some_and(|p| p.request.id == id && p.deadline.is_none_or(|d| Instant::now() < d))
        {
            return;
        }
        match client.reply(id, reply) {
            Ok(()) => {
                s.pending_ui.pop_front();
            }
            Err(error) => s.error = Some(SessionError::Runtime(error.to_string())),
        };
        notify_session(key, cx);
    }
    fn on_event(&mut self, event: &PiEvent, cx: &mut Context<Self>) {
        #[cfg(feature = "performance")]
        let _span = tracing::debug_span!(target: "gupi::performance", "conversation.apply_event", kind = event.event().raw()["type"].as_str().unwrap_or("unknown")).entered();
        let Some(key) = self
            .sessions
            .iter()
            .find(|(_, s)| s.instance == Some(event.instance()))
            .map(|(k, _)| k.clone())
        else {
            return;
        };
        let s = self.sessions.get_mut(&key).unwrap();
        let previous_activity = s.activity();
        let previous_unread = s.unread;
        let was_stopping = s.stopping();
        let mut notice = None;
        let mut refresh = None;
        let mut content_changed = false;
        let mut history_event = false;
        let mut name_changed = false;
        match event.event() {
            Event::BashExecutionUpdate { id, delta, .. } => {
                if id.as_deref().is_some_and(|id| s.shell.update(id, delta)) {
                    s.content_revision += 1;
                    notify_body(&key, cx);
                }
                return;
            }
            Event::Agent { kind, raw } => {
                match kind.as_str() {
                    "queue_update" => {
                        if let Ok(queue) =
                            serde_json::from_value::<protocol::ClearedQueue>(raw.clone())
                        {
                            s.pending_count = queue.steering.len() + queue.follow_up.len();
                            s.queued = Some(queue);
                        }
                    }
                    "agent_start" => {
                        s.agent_started();
                        content_changed = true;
                    }
                    "agent_end" => return,
                    "agent_settled" => {
                        let was_running = s.running();
                        let aborted = raw["aborted"].as_bool().unwrap_or(s.interrupted);
                        s.settle_stop(aborted);
                        // A turn with visible assistant output can become unread. Waiting,
                        // failure state, and plugin toasts alone never increment the badge.
                        let has_output = s.active_messages().is_some_and(|ids| {
                            s.messages(None).iter().any(|m| {
                                ids.contains(&m.signature())
                                    && m.role() == "assistant"
                                    && m.value["content"].as_array().is_some_and(|parts| {
                                        parts.iter().any(|p| {
                                            p["type"] == "text"
                                                && p["text"]
                                                    .as_str()
                                                    .is_some_and(|t| !t.trim().is_empty())
                                        })
                                    })
                            })
                        });
                        s.unread |= has_output && !s.interrupted;
                        s.message_stream = None;
                        s.run = RunState::Idle;
                        s.retrying = false;
                        s.retry = None;
                        content_changed = true;
                        refresh = Some(ReadScope::History);
                        if was_running && !s.interrupted {
                            if matches!(s.error, Some(SessionError::Response)) {
                                s.log_failure("agent_settled", "model_response");
                            }
                            if has_output && s.final_answer_text().is_some() {
                                notice = Some(crate::notifications::Kind::Completed);
                            } else if s.error.is_some() {
                                notice = Some(crate::notifications::Kind::Failed);
                            }
                        }
                    }
                    "extension_error" => {
                        let message = raw["error"].as_str().unwrap_or_default().to_owned();
                        let message = crate::notifications::NoticeContent {
                            id: None,
                            message,
                            severity: crate::notifications::Severity::Error,
                        };
                        s.notices.push(message.clone());
                        cx.emit(ConversationEvent::Attention(crate::notifications::Notice {
                            key: key.clone(),
                            binding: s.binding,
                            kind: crate::notifications::Kind::Plugin,
                            message: Some(message),
                        }));
                    }
                    "compaction_start" => s.compacting = true,
                    "compaction_end" => {
                        s.compacting = false;
                        s.summary_retry = None;
                        let aborted = raw["aborted"] == true;
                        let stopping_compaction = !s.running()
                            && (s.stop.stopping_operation() || aborted && s.stopping());
                        if stopping_compaction {
                            s.settle_stop(aborted);
                        } else if aborted && s.command.compacting() {
                            s.interrupted = true;
                        }
                        if !s.command.compacting() {
                            refresh = Some(ReadScope::History);
                            if raw["aborted"] != true
                                && raw["willRetry"] != true
                                && let Some(error) =
                                    raw["errorMessage"].as_str().filter(|s| !s.is_empty())
                            {
                                let message = crate::notifications::NoticeContent {
                                    id: None,
                                    message: error.into(),
                                    severity: crate::notifications::Severity::Error,
                                };
                                s.notices.push(message.clone());
                                cx.emit(ConversationEvent::Attention(
                                    crate::notifications::Notice {
                                        key: key.clone(),
                                        binding: s.binding,
                                        kind: crate::notifications::Kind::Failed,
                                        message: Some(message),
                                    },
                                ));
                            }
                        }
                    }
                    "auto_retry_start" => {
                        s.retrying = true;
                        s.retry = execution::RetryProgress::from_event(raw);
                    }
                    "auto_retry_end" => {
                        s.retrying = false;
                        s.retry = None;
                        if raw.get("success") == Some(&Value::Bool(false)) {
                            s.error = raw
                                .get("finalError")
                                .and_then(Value::as_str)
                                .map(|_| SessionError::Response);
                        } else if raw.get("success") == Some(&Value::Bool(true))
                            && matches!(s.error, Some(SessionError::Response))
                        {
                            s.error = None;
                        }
                    }
                    "session_info_changed" => {
                        let name = raw.get("name").and_then(Value::as_str).map(str::to_owned);
                        s.info.name = name.clone();
                        if let Some(state) = &mut s.state {
                            state.session_name = name;
                        }
                        s.history_dirty = true;
                        name_changed = true;
                    }
                    "thinking_level_changed" => {
                        if let Some(level) = raw
                            .get("thinkingLevel")
                            .or_else(|| raw.get("level"))
                            .and_then(Value::as_str)
                        {
                            if let Some(state) = &mut s.state {
                                state.thinking_level = level.to_owned();
                            }
                            s.settings_event_revision += 1;
                            s.history_dirty = true;
                            if !s.model_change.running() {
                                refresh = Some(ReadScope::State);
                            }
                        }
                    }
                    "entry_appended" => {
                        s.usage_revision += 1;
                        s.history_dirty = true;
                        history_event = true;
                        refresh = Some(ReadScope::History);
                    }
                    "summarization_retry_scheduled" => {
                        s.summary_retry = execution::RetryProgress::from_event(raw);
                    }
                    "summarization_retry_attempt_start" => {
                        s.summary_retry = None;
                    }
                    "summarization_retry_finished" => s.summary_retry = None,
                    "message_start" | "message_update" | "message_end" => {
                        if raw["message"]["role"] == "custom" {
                            if kind == "message_end" {
                                s.history_dirty = true;
                                history_event = true;
                                refresh = Some(ReadScope::History);
                            } else {
                                return;
                            }
                        } else {
                            s.retry = None;
                            s.receive_message(kind, raw);
                            if kind == "message_end" {
                                s.usage_revision += 1;
                            }
                            content_changed = true;
                        }
                    }
                    "tool_execution_start" | "tool_execution_update" | "tool_execution_end" => {
                        s.tool_revision += 1;
                        content_changed = true;
                        s.receive_tool(kind, raw);
                    }
                    _ => return,
                }
                if content_changed {
                    s.content_revision += 1;
                }
                // Retry display and unknown events cannot invalidate in-flight data.
                if content_changed
                    || history_event
                    || matches!(
                        kind.as_str(),
                        "queue_update"
                            | "session_info_changed"
                            | "thinking_level_changed"
                            | "compaction_start"
                            | "compaction_end"
                    )
                {
                    s.event_revision += 1;
                }
            }
            Event::ExtensionUi { request, .. } => match &request.method {
                UiMethod::Select { timeout, .. }
                | UiMethod::Confirm { timeout, .. }
                | UiMethod::Input { timeout, .. } => {
                    if s.pending_ui.iter().any(|p| p.request.id == request.id) {
                        return;
                    }
                    notice = Some(crate::notifications::Kind::Waiting(request.id.clone()));
                    let timeout = *timeout;
                    s.pending_ui.push_back(PendingUi {
                        request: request.clone(),
                        selection: pending_selection(&request.method, cx),
                        text: String::new(),
                        deadline: timeout.map(|ms| Instant::now() + Duration::from_millis(ms)),
                    });
                    if let Some(ms) = timeout {
                        let id = request.id.clone();
                        let instance = event.instance();
                        let target = key.clone();
                        cx.spawn(async move |owner, cx| {
                            cx.background_executor()
                                .timer(Duration::from_millis(ms))
                                .await;
                            let _ = owner.update(cx, |this, cx| {
                                if let Some(s) = this
                                    .sessions
                                    .values_mut()
                                    .find(|s| s.instance == Some(instance))
                                {
                                    let len = s.pending_ui.len();
                                    s.pending_ui.retain(|p| p.request.id != id);
                                    if len != s.pending_ui.len() {
                                        notify_session(&target, cx);
                                    }
                                }
                            });
                        })
                        .detach();
                    }
                }
                UiMethod::Editor { prefill, .. } => {
                    if s.pending_ui.iter().any(|p| p.request.id == request.id) {
                        return;
                    }
                    notice = Some(crate::notifications::Kind::Waiting(request.id.clone()));
                    s.pending_ui.push_back(PendingUi {
                        request: request.clone(),
                        selection: pending_selection(&request.method, cx),
                        text: prefill.clone().unwrap_or_default(),
                        deadline: None,
                    });
                }
                UiMethod::SetEditorText { text } => {
                    if !s.set_editor_text(text) {
                        return;
                    }
                }
                UiMethod::SetTitle { title } => {
                    if s.extension_title.as_ref() == Some(title) {
                        return;
                    }
                    s.extension_title = Some(title.clone());
                }
                UiMethod::SetStatus { key, text } => {
                    if s.statuses.get(key) == text.as_ref() {
                        return;
                    }
                    if let Some(text) = text {
                        s.statuses.insert(key.clone(), text.clone());
                    } else {
                        s.statuses.remove(key);
                    }
                }
                UiMethod::SetWidget {
                    key,
                    lines,
                    placement,
                } => {
                    if let Some(lines) = lines {
                        s.widgets.insert(
                            key.clone(),
                            Widget::new(lines.clone(), placement.as_deref() == Some("belowEditor")),
                        );
                    } else {
                        s.widgets.remove(key);
                    }
                }
                UiMethod::Notify {
                    message,
                    notify_type,
                } => {
                    let message = crate::notifications::NoticeContent {
                        id: Some(request.id.clone()),
                        message: message.clone(),
                        severity: crate::notifications::Severity::from_pi(notify_type.as_deref()),
                    };
                    s.notices.push(message.clone());
                    cx.emit(ConversationEvent::Attention(crate::notifications::Notice {
                        key: key.clone(),
                        binding: s.binding,
                        kind: crate::notifications::Kind::Plugin,
                        message: Some(message),
                    }));
                }
                UiMethod::Unknown => return,
            },
        }
        let save_draft = matches!(
            event.event(),
            Event::ExtensionUi {
                request: protocol::ExtensionRequest {
                    method: UiMethod::SetEditorText { .. },
                    ..
                },
                ..
            }
        );
        if let Some(kind) = notice {
            cx.emit(ConversationEvent::Attention(crate::notifications::Notice {
                key: key.clone(),
                binding: s.binding,
                kind,
                message: None,
            }));
        }
        let navigation_changed =
            name_changed || s.activity() != previous_activity || s.unread != previous_unread;
        let stopping_changed = was_stopping != s.stopping();
        if name_changed {
            let info = self.sessions[&key].info.clone();
            if !info.path.as_os_str().is_empty() {
                for (alias, other) in self
                    .sessions
                    .iter_mut()
                    .filter(|(_, s)| s.info.path == info.path)
                {
                    other.info.name = info.name.clone();
                    if let Some(state) = &mut other.state {
                        state.session_name = info.name.clone();
                    }
                    other.history_dirty = true;
                    if alias != &key {
                        notify_session(alias, cx);
                    }
                }
            }
        }
        if let Some(scope) = refresh {
            self.read_session(&key, scope, cx);
        }
        self.maintain_prewarm(&key, cx);
        if save_draft {
            self.save_changes(cx);
        }
        if navigation_changed {
            notify_session(&key, cx);
        } else if content_changed && !stopping_changed {
            notify_body(&key, cx);
        } else {
            notify_controls(&key, cx);
        }
    }
    fn file(&self) -> WorkspaceFile {
        if self.temporary {
            return WorkspaceFile { drafts: vec![] };
        }
        WorkspaceFile {
            drafts: self
                .sessions
                .iter()
                .filter(|(_, s)| !s.draft.is_empty())
                .map(|(key, s)| DraftFile {
                    key: key.clone(),
                    session_id: Some(s.info.id.clone()),
                    cwd: s.info.cwd.clone(),
                    path: s.info.path.clone(),
                    draft: String::new(),
                    quotes: Vec::new(),
                    document: Some(StoredDraft::V1 {
                        content: s.draft.clone(),
                    }),
                })
                .collect(),
        }
    }
    fn save_changes(&mut self, cx: &mut Context<Self>) {
        self.revision += 1;
        if self.temporary || !self.workspace_loaded || self.save_task.is_some() || self.draining {
            return;
        }
        let Ok(path) = self.workspace_path.clone() else {
            return;
        };
        self.save_task = Some(cx.spawn(async move |owner, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(250))
                .await;
            loop {
                let Ok((file, revision)) =
                    owner.read_with(cx, |this, _| (this.file(), this.revision))
                else {
                    return;
                };
                let path = path.clone();
                let result = smol::unblock(move || save_file(&path, &file)).await;
                let finished = owner
                    .update(cx, |this, cx| {
                        let error = result.err();
                        let changed = this.storage_error != error;
                        this.storage_error = error;
                        let done = this.revision == revision;
                        if done {
                            this.save_task = None;
                        }
                        if changed {
                            notify(cx);
                        }
                        done
                    })
                    .unwrap_or(true);
                if finished {
                    break;
                }
            }
        }));
    }
    pub fn flush(&mut self, cx: &mut Context<Self>) -> Task<()> {
        self.set_prewarm(false, cx);
        self.draining = true;
        self.catalog.transition(CatalogMessage::Cancel);
        let mut deletions = Vec::new();
        for s in self.sessions.values_mut() {
            if let Some(directory) = s.directory.take() {
                deletions.push(directory);
            }
            s.reset_reads();
            s.attachments_read = None;
            s.submission = Submission::Idle;
            if matches!(
                s.command,
                SessionCommand::Deleting { .. }
                    | SessionCommand::Reconnecting { .. }
                    | SessionCommand::Closing { .. }
            ) {
                match std::mem::take(&mut s.command) {
                    SessionCommand::Deleting { task }
                    | SessionCommand::Reconnecting { _task: task }
                    | SessionCommand::Closing { _task: task } => deletions.push(task),
                    _ => unreachable!(),
                }
            }
        }
        let restore = self.restore_task.take();
        let prior = self.save_task.take();
        cx.spawn(async move |owner, cx| {
            for deletion in deletions {
                deletion.await;
            }
            if let Some(restore) = restore {
                restore.await;
            }
            if let Some(prior) = prior {
                prior.await;
            }
            let file = owner
                .read_with(cx, |this, _| {
                    let path = this.workspace_path.as_ref().ok()?;
                    this.workspace_loaded.then(|| (path.clone(), this.file()))
                })
                .ok()
                .flatten();
            // A failed or unfinished read must never erase existing drafts.
            if let Some((path, file)) = file
                && let Err(error) = smol::unblock(move || save_file(&path, &file)).await
            {
                tracing::error!(%error, "conversation state save failed");
            }
        })
    }
}
fn read_workspace(path: &Path) -> Result<WorkspaceFile, WorkspaceRecovery> {
    let Some(bytes) = persistence::read(path)
        .map_err(|error| WorkspaceRecovery::Inaccessible(format!("{}: {error}", path.display())))?
    else {
        return Ok(WorkspaceFile::default());
    };
    let parsed = std::str::from_utf8(&bytes)
        .map_err(|error| error.to_string())
        .and_then(|text| toml::from_str(text).map_err(|error| error.to_string()));
    parsed.map_err(|error| {
        // A backup is made beside the workspace. Check that directory before
        // offering Reset, then still handle failures if it changes before the click.
        let parent = path.parent().unwrap_or(Path::new("."));
        match tempfile::tempfile_in(parent) {
            Ok(_) => WorkspaceRecovery::Corrupt(error),
            Err(access_error) => WorkspaceRecovery::Inaccessible(format!(
                "{}: {access_error}\n{error}",
                parent.display()
            )),
        }
    })
}

fn backup_and_save_workspace(path: &Path, file: &WorkspaceFile) -> Result<PathBuf, String> {
    let bytes = persistence::read(path)
        .and_then(|bytes| bytes.ok_or_else(|| std::io::Error::from(std::io::ErrorKind::NotFound)))
        .map_err(|error| format!("{}: {error}", path.display()))?;
    let backup = persistence::backup(path, &bytes)
        .map_err(|error| format!("{}: {error}", path.display()))?;
    save_file(path, file).map_err(|error| format!("{}: {error}", backup.display()))?;
    Ok(backup)
}

fn save_file(path: &Path, file: &WorkspaceFile) -> Result<(), String> {
    let bytes = toml::to_string(file).map_err(|e| e.to_string())?;
    persistence::write_atomic(path, bytes.as_bytes()).map_err(|e| e.to_string())
}

#[cfg(feature = "test-support")]
pub mod test_support {
    pub use super::catalog::CatalogState;
    pub use super::loading::{CoreRead, ModelChange, ReadState};
    use super::*;
    pub fn notify_session(key: &str, cx: &mut Context<ConversationState>) {
        super::notify_session(key, cx);
    }
    pub fn notify_controls(key: &str, cx: &mut Context<ConversationState>) {
        super::notify_controls(key, cx);
    }
    pub fn notify_selection(cx: &mut Context<ConversationState>) {
        super::notify_selection(cx);
    }
}

#[cfg(feature = "test-support")]
impl Session {
    pub fn mark_attachment_read_for_test(&mut self) {
        self.attachments_read = Some(Task::ready(()));
    }
    pub fn receive_message_for_test(&mut self, kind: &str, raw: &Value) {
        self.receive_message(kind, raw);
    }
    pub fn receive_tool_for_test(&mut self, kind: &str, raw: &Value) {
        self.receive_tool(kind, raw);
        self.tool_revision += 1;
        self.content_revision += 1;
    }
    pub fn reset_reads_for_test(&mut self) {
        self.reset_reads();
    }
    pub fn mark_transcript_message_for_test(&mut self) {
        self.transcript.receive_message();
    }
    pub fn replace_entries_for_test(&mut self, entries: protocol::Entries) {
        self.transcript.replace(entries);
        self.seed_input_history();
    }
}

#[cfg(feature = "test-support")]
impl Session {
    pub fn set_internal_for_test(&mut self, internal: bool) {
        self.internal = internal;
    }
    pub fn info_for_test(&mut self) -> &mut SessionInfo {
        &mut self.info
    }
    pub fn draft_for_test(&mut self) -> &mut Draft {
        &mut self.draft
    }
    pub fn attachments_for_test(&mut self) -> &mut Vec<crate::attachments::Attachment> {
        &mut self.attachments
    }
    pub fn binding_for_test(&mut self) -> &mut u64 {
        &mut self.binding
    }
    pub fn state_for_test(&mut self) -> &mut Option<protocol::SessionState> {
        &mut self.state
    }
    pub fn live_for_test(&mut self) -> &mut Vec<DisplayMessage> {
        self.tool_revision += 1;
        &mut self.live
    }
    pub fn tools_for_test(&mut self) -> &mut Vec<Arc<ToolActivity>> {
        self.tool_revision += 1;
        &mut self.tools
    }
    pub fn pending_ui_for_test(&mut self) -> &mut VecDeque<PendingUi> {
        &mut self.pending_ui
    }
    pub fn unread_for_test(&mut self) -> &mut bool {
        &mut self.unread
    }
    pub fn error_for_test(&mut self) -> &mut Option<SessionError> {
        &mut self.error
    }
    pub fn content_revision_for_test(&mut self) -> &mut u64 {
        &mut self.content_revision
    }
    pub fn pending_count_for_test(&mut self) -> &mut usize {
        &mut self.pending_count
    }
    pub fn core_read_for_test(&mut self) -> &mut CoreRead {
        &mut self.core_read
    }
}
#[cfg(feature = "test-support")]
impl ConversationState {
    pub fn sessions_for_test(&mut self) -> &mut BTreeMap<String, Session> {
        &mut self.sessions
    }
    pub fn selected_for_test(&mut self) -> &mut Option<String> {
        &mut self.selected
    }
    pub fn catalog_for_test(&mut self) -> &mut CatalogState<Task<()>> {
        &mut self.catalog
    }
}

#[cfg(any(test, feature = "test-support"))]
impl ConversationState {
    pub fn with_workspace_file_for_test(path: PathBuf, cx: &mut Context<Self>) -> Self {
        let directory = path
            .parent()
            .expect("workspace fixture directory")
            .to_owned();
        let mut state = Self::with_workspace_path("unused-pi".into(), Ok(path), cx);
        state.discovery.home = directory.clone();
        state.discovery.agent = directory.join("agent");
        state.discovery.current = directory;
        state.discovery.session_override = None;
        state
    }
}

#[cfg(test)]
mod tests {

    use super::ConversationState;
    use super::Session;
    use super::WorkspaceFile;
    use super::catalog::CatalogState;
    use crate::draft::{Draft, DraftNode};
    use crate::session_catalog::Catalog;
    use gpui_kit as gpui;
    use gpui_kit::AppContext;
    use gpui_kit::TestAppContext;
    use std::path::PathBuf;

    #[gpui::test]
    async fn corrupt_workspace_can_be_backed_up_and_drafts_survive(cx: &mut TestAppContext) {
        cx.executor().allow_parking();
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("conversations.toml");
        let corrupt = b"[[drafts";
        std::fs::write(&path, corrupt).unwrap();
        cx.update(gpui_tokio::init);
        cx.update(gupi_pi_runtime::init);
        cx.update(crate::host::install_headless);
        let new_owner = |cx: &mut gpui_kit::Context<ConversationState>| {
            ConversationState::with_workspace_file_for_test(path.clone(), cx)
        };
        let owner = cx.new(new_owner);
        let restored = owner.update(cx, |state, cx| {
            state.load(cx);
            state.restore_task.take().unwrap()
        });
        restored.await;
        assert!(owner.read_with(cx, |state, _| state.can_recover_workspace()));
        assert_eq!(std::fs::read(&path).unwrap(), corrupt);
        let key = owner.update(cx, |state, cx| {
            state.new_draft(Some(directory.path().to_owned()), cx);
            let key = state.selected().clone().unwrap();
            state.set_draft(&key, "keep this draft".into(), cx);
            state.backup_and_reset_workspace(cx);
            assert!(!state.can_recover_workspace());
            key
        });
        let recovered = owner.update(cx, |state, _| state.restore_task.take().unwrap());
        recovered.await;
        assert!(owner.read_with(cx, |state, _| state.storage_error().is_none()));
        let backup = std::fs::read_dir(directory.path())
            .unwrap()
            .map(|file| file.unwrap().path())
            .find(|file| {
                let name = file.file_name().unwrap().to_string_lossy();
                name.starts_with("conversations-backup-") && name.ends_with(".toml")
            })
            .expect("original workspace backup");
        assert_eq!(std::fs::read(&backup).unwrap(), corrupt);
        let saved: WorkspaceFile =
            toml::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let Some(super::StoredDraft::V1 { content }) = &saved.drafts[0].document else {
            panic!("pending draft was lost during recovery");
        };
        assert_eq!(content.editing_text(), "keep this draft");

        let flushed = owner.update(cx, |state, cx| {
            state.set_draft(&key, "can still save new edits".into(), cx);
            state.flush(cx)
        });
        flushed.await;
        let reloaded = cx.new(new_owner);
        let restored = reloaded.update(cx, |state, cx| {
            state.load(cx);
            state.restore_task.take().unwrap()
        });
        restored.await;
        assert_eq!(
            reloaded.read_with(cx, |state, _| state.sessions()[&key]
                .draft()
                .text()
                .to_string()),
            "can still save new edits"
        );
    }

    #[test]
    fn input_history_restores_current_path_and_bounds_submitted_text() {
        let mut session = super::Session::from_rpc_messages(&[]);
        session.transcript.replace(serde_json::from_value(serde_json::json!({
            "entries": [
                {"type":"message","id":"a","parentId":null,"timestamp":"2026-10-25T00:00:00Z","message":{"role":"user","content":" first "}},
                {"type":"message","id":"b","parentId":"a","timestamp":"2026-10-25T00:00:00Z","message":{"role":"assistant","content":"answer"}},
                {"type":"message","id":"c","parentId":"b","timestamp":"2026-10-25T00:00:00Z","message":{"role":"user","content":" second "}},
                {"type":"message","id":"other","parentId":"a","timestamp":"2026-10-25T00:00:00Z","message":{"role":"user","content":"other branch"}}
            ], "leafId":"c"
        })).unwrap());
        session.seed_input_history();
        assert_eq!(session.input_history(), [" first ", " second "]);
        session.record_input(" second ");
        session.record_input("   ");
        assert_eq!(session.input_history(), [" first ", " second "]);
        session.record_input("second");
        assert_eq!(session.input_history(), [" first ", " second ", "second"]);
        for index in 0..101 {
            session.record_input(&format!(" input {index} "));
        }
        assert_eq!(session.input_history().len(), 100);
        assert_eq!(session.input_history().first().unwrap(), " input 1 ");
        assert_eq!(session.input_history().last().unwrap(), " input 100 ");
        session.seed_input_history();
        assert_eq!(session.input_history().last().unwrap(), " input 100 ");
    }

    #[test]
    fn accepted_input_preserves_event_owned_run_and_newer_draft() {
        for running in [false, true] {
            for newer in [false, true] {
                let mut session = super::Session::from_rpc_messages(&[]);
                session.draft = if newer { "next draft" } else { "submitted" }.into();
                session.draft_revision = if newer { 5 } else { 4 };
                session.run = super::RunState::Idle;
                if running {
                    session.run.start();
                }
                session.accept_submission(Some(4), false, &[], &[]);
                assert_eq!(session.running(), running);
                assert_eq!(
                    session.draft.command_content().text(),
                    if newer { "next draft" } else { "" }
                );
            }
        }
    }

    #[gpui::test]
    fn attachment_reads_follow_the_session_and_cancel_on_removal(cx: &mut TestAppContext) {
        cx.update(gupi_pi_runtime::init);
        cx.update(crate::host::install_headless);
        let owner = cx.new(|cx| ConversationState::temporary("unused-pi".into(), cx));
        let (sender, receiver) = smol::channel::bounded(1);
        owner.update(cx, |state, cx| {
            for key in ["a", "b"] {
                let mut session = super::Session::from_rpc_messages(&[]);
                session.state = Some(
                    serde_json::from_value(serde_json::json!({
                        "sessionId": key, "isStreaming": false, "isCompacting": false
                    }))
                    .unwrap(),
                );
                state.sessions.insert(key.into(), session);
            }
            state.selected = Some("a".into());
            state.load_attachments(
                "a".into(),
                async move { receiver.recv().await.unwrap() },
                cx,
            );
            assert!(state.sessions["a"].is_reading_attachments());
            state.load_attachments(
                "a".into(),
                async { panic!("duplicate read must not run") },
                cx,
            );
            state.selected = Some("b".into());
        });
        sender
            .try_send(Ok(vec![crate::attachments::Attachment::file(
                "first.png".into(),
                4,
            )]))
            .unwrap();
        cx.run_until_parked();
        owner.update(cx, |state, cx| {
            assert_eq!(state.sessions["a"].attachments.len(), 1);
            assert!(state.sessions["b"].attachments.is_empty());
            assert!(!state.sessions["a"].is_reading_attachments());
            state.remove_attachment("a", "missing", cx);
            let id = state.sessions["a"].attachments[0].id.clone();
            state.remove_attachment("a", &id, cx);
            assert!(state.sessions["a"].attachments.is_empty());
        });
        let (sender, receiver) =
            smol::channel::bounded::<Result<Vec<crate::attachments::Attachment>, String>>(1);
        owner.update(cx, |state, cx| {
            state.load_attachments(
                "a".into(),
                async move { receiver.recv().await.unwrap() },
                cx,
            );
            state.sessions.remove("a");
            state
                .sessions
                .insert("a".into(), super::Session::from_rpc_messages(&[]));
        });
        cx.run_until_parked();
        assert!(sender.try_send(Err("late read".into())).is_err());
        owner.read_with(cx, |state, _| assert!(state.sessions["a"].error.is_none()));
        owner.update(cx, |state, cx| {
            state.draining = true;
            state.load_attachments(
                "b".into(),
                async { panic!("shutdown must reject new reads") },
                cx,
            );
            assert!(!state.sessions["b"].is_reading_attachments());
        });
    }

    #[gpui::test]
    fn shortcut_preparation_can_start_before_pi_snapshot_and_cannot_finish_after_cancel(
        cx: &mut TestAppContext,
    ) {
        cx.update(gupi_pi_runtime::init);
        cx.update(crate::host::install_headless);
        let owner = cx.new(|cx| ConversationState::temporary("unused-pi".into(), cx));
        owner.update(cx, |state, cx| {
            let mut session = super::Session::from_rpc_messages(&[]);
            session.run = super::RunState::default();
            state.sessions.insert("a".into(), session);
            assert!(state.begin_preparation("a", cx));
            assert!(!state.begin_preparation("a", cx));
            state.finish_preparation("a", None, cx);
            let prepared = super::PreparedTemplate::new(
                serde_json::from_value(
                    serde_json::json!({"sessionId":"a","isStreaming":false,"isCompacting":false}),
                )
                .unwrap(),
                vec![],
                gupi_resources::composer_resources::PendingTemplate::new(
                    "name".into(),
                    "body".into(),
                ),
                "title".into(),
                "late text".into(),
            );
            assert!(!state.complete_preparation("a", prepared, cx));
            assert!(
                state.sessions["a"]
                    .draft
                    .command_content()
                    .text()
                    .is_empty()
            );
        });
    }

    #[test]
    fn copy_last_answer_uses_execution_branch_and_skips_empty_aborted_output() {
        let mut session = super::Session::new(
            super::SessionInfo {
                path: PathBuf::new(),
                id: "copy".into(),
                cwd: PathBuf::new(),
                name: None,
                first_message: String::new(),
                activity: String::new(),
                parent_session: None,
            },
            String::new(),
        );
        assert_eq!(session.last_assistant_text(), None);
        session.transcript.replace(serde_json::from_value(serde_json::json!({
            "leafId":"aborted", "entries":[
                {"id":"user", "timestamp":"1", "type":"message", "message":{"role":"user", "content":"question"}},
                {"id":"answer", "timestamp":"2", "parentId":"user", "type":"message", "message":{"role":"assistant", "content":[{"type":"text", "text":"current answer"}]}},
                {"id":"aborted", "timestamp":"3", "parentId":"answer", "type":"message", "message":{"role":"assistant", "stopReason":"aborted", "content":[]}},
                {"id":"other", "timestamp":"4", "parentId":"user", "type":"message", "message":{"role":"assistant", "content":"other branch"}}
            ]
        })).unwrap());
        assert_eq!(
            session.last_assistant_text().as_deref(),
            Some("current answer")
        );
        // Previewing another branch must not retarget the command's source.
        assert!(
            session
                .messages(Some("other"))
                .iter()
                .any(|m| m.text() == "other branch")
        );
        assert_eq!(
            session.last_assistant_text().as_deref(),
            Some("current answer")
        );
    }

    #[test]
    fn resending_unedited_editor_text_sends_identical_pi_bytes() {
        let original = concat!(
            "  前文\r\n\r\n",
            "> **File — Content at selection: source.rs, lines 1–2**\r\n",
            ">\r\n",
            "> ~~~~rust\r\n",
            "> value();  \r\n",
            "> ~~~~\r\n",
            ">\r\n",
            "> **Comment:**  Keep these bytes.  \r\n",
            "\r\n\r\n",
            "尾文 \t\r\n",
        );
        let mut session = Session::from_rpc_messages(&[]);
        assert!(session.set_editor_text(original));
        let quote = session
            .document()
            .quotes()
            .next()
            .expect("B1 became an editable card");
        assert_eq!(quote.selection.text, "value();  ");
        let command_text = session.draft().text().to_string();
        let prompt = session.message_for_draft(&command_text, false).unwrap();
        assert_eq!(prompt.as_bytes(), original.as_bytes());
    }

    #[test]
    fn pi_prompt_rejects_a_quote_inside_an_open_fence() {
        use crate::quotes::{Origin, QuoteAttachment, Selection};
        let mut session = Session::from_rpc_messages(&[]);
        session.draft = Draft::from("```markdown\nexample");
        session.draft.push(DraftNode::quote(QuoteAttachment::new(
            Selection::new(
                Origin::Message {
                    role: "assistant".into(),
                },
                "captured text".into(),
            ),
            "Assistant — Content at selection:".into(),
            "Assistant reply".into(),
            "Comment: ".into(),
        )));
        let before = session.document().clone();
        assert!(matches!(
            session.message_for_draft(session.draft().text(), false),
            Err(super::DraftRejection::InvalidQuoteBoundary(_))
        ));
        assert_eq!(session.document(), &before);
    }

    #[gpui::test]
    fn quote_only_drafts_restore_snapshots_comments_and_deletion(cx: &mut TestAppContext) {
        use crate::quotes::{Origin, QuoteAttachment, Selection};
        cx.update(gupi_pi_runtime::init);
        cx.update(crate::host::install_headless);
        let state = cx.new(|cx| ConversationState::new("unused-pi".into(), cx));
        let quote = QuoteAttachment::new(
            Selection {
                origin: Origin::Message {
                    role: "assistant".into(),
                },
                text: "captured answer".into(),
            },
            "Assistant — Content at selection:".into(),
            "Assistant reply".into(),
            "评论：".into(),
        );
        let id = quote.id.clone();
        state.update(cx, |state, cx| {
            state.insert_draft(None);
            let key = state.selected.clone().unwrap();
            let ready = serde_json::from_value(serde_json::json!({"sessionId":"quote", "isStreaming":false, "isCompacting":false})).unwrap();
            state.sessions.get_mut(&key).unwrap().state = Some(ready);
            assert!(state.add_quote(&key, quote.clone(), cx));
            state.edit_quote(&key, &id, "why?".into(), cx);
            assert!(!state.sessions[&key].composer_empty());
            let saved = toml::to_string(&state.file()).unwrap();
            state.sessions.clear();
            state.restore_drafts(toml::from_str(&saved).unwrap());
            let restored = state.sessions[&key].draft.quotes().next().unwrap();
            assert_eq!(restored.id, id);
            assert_eq!(restored.selection, quote.selection);
            assert_eq!(restored.comment, "why?");
            let sent = state.sessions[&key].message_for_draft("", false).unwrap();
            assert!(sent.contains("> captured answer"));
            let mut recalled = Session::from_rpc_messages(&[]);
            recalled.set_editor_text(&sent);
            let recalled_quote = recalled.document().quotes().next().expect("localized B1 quote");
            assert_eq!(recalled_quote.comment, "why?");
            assert_eq!(recalled.message_for_draft("", false).unwrap().as_bytes(), sent.as_bytes());
            state.sessions.get_mut(&key).unwrap().state = Some(serde_json::from_value(serde_json::json!({"sessionId":"quote", "isStreaming":false, "isCompacting":false})).unwrap());
            state.remove_quote(&key, &id, cx);
            assert!(state.file().drafts.is_empty());
            assert!(state.add_quote(&key, quote, cx));
            state.temporary = true;
            assert!(state.file().drafts.is_empty());
        });
    }

    #[gpui::test]
    fn restoring_workspace_ignores_legacy_selection_and_empty_drafts(cx: &mut TestAppContext) {
        cx.update(gupi_pi_runtime::init);
        cx.update(crate::host::install_headless);
        let state = cx.new(|cx| ConversationState::new(PathBuf::from("unused-pi"), cx));
        state.update(cx, |state, _| {
            let old: WorkspaceFile = toml::from_str(
                r#"
selected = "old-session"
[[drafts]]
key = "old-session"
cwd = "/old-project"
path = "/old-project/session.jsonl"
draft = "keep this draft"
[[drafts]]
key = "old-empty-page"
cwd = "/old-project"
path = ""
draft = ""
"#,
            )
            .unwrap();
            state.restore_drafts(old);
            assert!(state.selected.is_none());
            assert!(state.current().is_none());
            assert_eq!(
                state.sessions["old-session"]
                    .draft
                    .command_content()
                    .text()
                    .as_ref(),
                "keep this draft"
            );
            assert!(!state.sessions.contains_key("old-empty-page"));
            assert!(
                state
                    .sessions
                    .values()
                    .all(|session| session.instance.is_none())
            );
            let saved = toml::to_string(&state.file()).unwrap();
            assert!(!saved.contains("selected ="));
            assert_eq!(state.file().drafts.len(), 1);
        });
    }

    #[gpui::test]
    fn refreshing_catalog_never_opens_a_session_or_changes_selection(cx: &mut TestAppContext) {
        cx.update(gupi_pi_runtime::init);
        cx.update(crate::host::install_headless);
        let state = cx.new(|cx| ConversationState::new(PathBuf::from("unused-pi"), cx));
        state.update(cx, |state, cx| {
            state.insert_draft(None);
            let foreground = state.selected.clone();
            state.catalog = CatalogState::Ready(Catalog::default());
            state.apply_catalog(cx);
            assert_eq!(state.selected, foreground);
            assert_eq!(state.infos().len(), 1);
            assert!(state.catalog.data().is_some());
            state.restore_drafts(
                toml::from_str(
                    r#"
[[drafts]]
key = "history"
cwd = "/old-project"
path = "/old-project/session.jsonl"
draft = "saved input"
"#,
                )
                .unwrap(),
            );
            state.selected = Some("history".into());
            let mut info = state.sessions["history"].info.clone();
            info.name = Some("Restored title".into());
            state.catalog = CatalogState::Ready(Catalog {
                sessions: vec![info],
                ..Default::default()
            });
            state.apply_catalog(cx);
            assert_eq!(state.sessions["history"].info.title(), "Restored title");
            assert_eq!(
                state.sessions["history"]
                    .draft
                    .command_content()
                    .text()
                    .as_ref(),
                "saved input"
            );
            assert_eq!(state.infos().len(), 2);
            assert_eq!(state.selected.as_deref(), Some("history"));
            assert!(state.sessions["history"].instance.is_none());
            assert!(!state.sessions["history"].command.running());
        });
    }
}
