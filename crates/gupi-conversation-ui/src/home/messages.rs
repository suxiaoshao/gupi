use super::*;
use gpui_kit::component::bubble::Bubble;
use gpui_kit::component::bubble::BubbleContent;
use gpui_kit::component::bubble::BubbleVariant;
use gpui_kit::component::marker::Marker;
use gpui_kit::component::marker::MarkerContent;
use gpui_kit::component::marker::MarkerVariant;
use gpui_kit::component::message::Message;
use gpui_kit::component::message::MessageAlignment;
use gpui_kit::component::message::MessageContent;
use gpui_kit::component::message::MessageFooter;
use gpui_kit::component::message::MessageGroup;
use gpui_kit::component::message::MessageHeader;
use gpui_kit::component::message_scroller::MessageScroller;
use gpui_kit::component::message_scroller::MessageScrollerState;
use gpui_kit::prelude::FluentBuilder as _;
use gupi_conversation::conversation::Session;
use gupi_conversation::history::DisplayMessage;

mod actions;
mod activity;
pub(super) mod changes;
mod composition;
mod details;
pub(super) mod diff;
pub(super) mod edited_files;
mod images;
pub(super) mod landing;
pub(super) mod markdown;
pub(super) mod metadata;
pub(super) mod navigator;
mod nested_calls;
mod plugin;
mod presentation;
pub(super) mod resources;
pub(super) mod row_sync;
mod shell;
mod tool_details;
mod tool_preview;
pub(super) mod tools;
mod viewport;
use crate::components::trace::{TraceIcon, TraceLine, TraceStatus, TraceTitle};
pub(super) use actions::copy_button;
use activity::Activity;
use activity::ActivityBlock;
use activity::RunContent;
use activity::RunOutcome;
use activity::RunSection;
use activity::ToolStatus;
use presentation::Disclosure;
use presentation::TraceHeading;

type RowPositions = Rc<std::cell::RefCell<HashMap<String, usize>>>;

#[derive(Clone, Copy)]
pub(super) struct ReadingColumn {
    pub left: Pixels,
    pub width: Pixels,
    pub list_measure_width: Pixels,
    pub viewport_width: Pixels,
    pub history_cover: Option<Pixels>,
}

fn remeasure_row(
    scroller: &WeakEntity<MessageScrollerState>,
    positions: &RowPositions,
    row: &str,
    cx: &mut App,
) {
    let index = positions.borrow().get(row).copied();
    if let Some(index) = index {
        let _ = scroller.update(cx, |scroller, cx| {
            scroller.remeasure_items(index..index + 1, cx);
        });
    }
}

#[derive(Clone, PartialEq)]
pub(super) struct ChatRow {
    pub id: String,
    pub entries: Vec<String>,
    kind: RowKind,
}
impl ChatRow {
    pub(super) fn user_text(&self) -> Option<String> {
        match &self.kind {
            RowKind::User(message) => Some(message.text()),
            _ => None,
        }
    }
    pub(super) fn started_at(&self) -> Option<i64> {
        match &self.kind {
            RowKind::Run { started_at, .. } => *started_at,
            _ => None,
        }
    }
    pub(super) fn message_ids(&self) -> impl Iterator<Item = &str> {
        let messages = match &self.kind {
            RowKind::Run { messages, .. } => messages.as_slice(),
            RowKind::User(message)
            | RowKind::Compaction(message)
            | RowKind::BranchSummary(message)
            | RowKind::Shell(message) => std::slice::from_ref(message),
        };
        messages.iter().map(|message| message.id.as_str())
    }

    pub(super) fn update_message(&mut self, updated: &DisplayMessage) -> bool {
        let messages = match &mut self.kind {
            RowKind::Run { messages, .. } => messages.as_mut_slice(),
            RowKind::User(message)
            | RowKind::Compaction(message)
            | RowKind::BranchSummary(message)
            | RowKind::Shell(message) => std::slice::from_mut(message),
        };
        let Some(message) = messages.iter_mut().find(|message| message.id == updated.id) else {
            return false;
        };
        message.clone_from(updated);
        true
    }

    /// Search the same user text and eligible assistant units that the row renders.
    pub(super) fn find_sources(&self) -> Vec<super::find::Source> {
        if let RowKind::User(message) = &self.kind {
            let text = message.text();
            if let Some(skill) = resources::skill(&text) {
                let mut sources = vec![super::find::Source {
                    id: format!("skill-text-{}", message.id),
                    row: self.id.clone(),
                    text: skill.body.to_owned(),
                    process: Some(format!("skill-{}", message.id)),
                }];
                if !skill.arguments.trim().is_empty() {
                    sources.push(super::find::Source {
                        id: format!("text-{}", message.id),
                        row: self.id.clone(),
                        text: resources::file_references(skill.arguments),
                        process: None,
                    });
                }
                return sources;
            }
            return if text.trim().is_empty() {
                vec![]
            } else {
                vec![super::find::Source {
                    id: format!("text-{}", message.id),
                    row: self.id.clone(),
                    text: resources::file_references(&text),
                    process: None,
                }]
            };
        }
        if let RowKind::Shell(message) = &self.kind {
            return shell::find_sources(&self.id, message);
        }
        let RowKind::Run {
            messages, active, ..
        } = &self.kind
        else {
            return vec![];
        };
        let content = RunContent::project(messages, &[], *active);
        let mut sources = vec![];
        for section in &content.sections {
            match section {
                RunSection::Process(range) if !content.final_started => {
                    for activity in &content.activities[range.clone()] {
                        if let Activity::Text {
                            id,
                            text,
                            thinking: false,
                            ..
                        } = activity
                        {
                            sources.push(super::find::Source {
                                id: id.clone(),
                                row: self.id.clone(),
                                text: text.clone(),
                                process: Some(content.process_id(&self.id, range)),
                            });
                        }
                    }
                }
                RunSection::Answer => {
                    let message = &messages[content.answer.expect("answer section")];
                    sources.push(super::find::Source {
                        id: format!("text-{}", message.id),
                        row: self.id.clone(),
                        text: content.answer_text.clone(),
                        process: None,
                    });
                }
                _ => {}
            }
        }
        sources
    }

    pub(super) fn reveal_find(&self, open: &mut HashMap<String, bool>) {
        if let RowKind::Shell(message) = &self.kind {
            open.insert(format!("shell-output-{}", message.id), true);
            open.insert(format!("shell-full-{}", message.id), true);
        }
    }

    pub(super) fn active(&self) -> bool {
        matches!(self.kind, RowKind::Run { active: true, .. })
    }

    fn spacing_before(&self, previous: Option<&Self>) -> Rems {
        let Some(previous) = previous else {
            return rems(0.);
        };
        match (&previous.kind, &self.kind) {
            (RowKind::Run { .. } | RowKind::Compaction(_), RowKind::Compaction(_))
            | (RowKind::Compaction(_), RowKind::Run { .. }) => rems(0.75),
            _ => rems(2.),
        }
    }

    pub(super) fn reveal(
        &self,
        entry: &str,
        tools: &tools::ToolIndex,
        open: &mut HashMap<String, bool>,
    ) {
        if !self.entries.iter().any(|id| id == entry)
            && tools.entry_owner(entry) != Some(self.id.as_str())
        {
            return;
        }
        match &self.kind {
            RowKind::Run { messages, .. } => {
                if messages
                    .iter()
                    .any(|m| m.entry.as_deref() == Some(entry) && m.role() == "custom")
                {
                    return;
                }
                let content = RunContent::project_indexed(messages, false, tools);
                let owns_tool_entry = |item: &Activity| matches!(item, Activity::Tool(tool) if tool.entries.iter().any(|id| id == entry));
                let locates_tool = content.activities.iter().any(owns_tool_entry);
                for section in &content.sections {
                    if let RunSection::Process(range) = section {
                        if locates_tool
                            && !content.activities[range.clone()]
                                .iter()
                                .any(owns_tool_entry)
                        {
                            continue;
                        }
                        open.insert(content.process_id(&self.id, range), true);
                        for block in content.blocks_in(range.clone()) {
                            if let ActivityBlock::Group { id, items } = block
                                && items.iter().any(owns_tool_entry)
                            {
                                open.insert(id, true);
                            }
                        }
                    }
                }
            }
            RowKind::User(_)
            | RowKind::Compaction(_)
            | RowKind::BranchSummary(_)
            | RowKind::Shell(_) => {}
        }
    }
}
#[derive(Clone, PartialEq)]
enum RowKind {
    User(DisplayMessage),
    Run {
        messages: Vec<DisplayMessage>,
        active: bool,
        started_at: Option<i64>,
    },
    Compaction(DisplayMessage),
    BranchSummary(DisplayMessage),
    Shell(DisplayMessage),
}
pub(super) struct RevealedEntry {
    pub row: usize,
    pub tool: Option<String>,
}

pub(super) fn reveal_entry<'a>(
    mut rows: impl Iterator<Item = &'a ChatRow> + Clone,
    tools: &tools::ToolIndex,
    entry: &str,
    open: &mut HashMap<String, bool>,
) -> Option<RevealedEntry> {
    let owner = tools.entry_owner(entry);
    let (index, row) = rows.clone().enumerate().find(|(_, row)| {
        owner.map_or_else(
            || row.entries.iter().any(|id| id == entry),
            |id| row.id == id,
        )
    })?;
    row.reveal(entry, tools, open);
    let result = rows.any(|row| {
        matches!(
            &row.kind,
            RowKind::Run { messages, .. } if messages.iter().any(|message| {
                message.entry.as_deref() == Some(entry) && message.role() == "toolResult"
            })
        )
    });
    let mut target = None;
    if result {
        let mut candidates = tools.iter_shared().filter_map(|(owner, tool)| {
            (owner == row.id && tool.entries.iter().any(|id| id == entry)).then_some(tool)
        });
        if let Some(tool) = candidates.next()
            && candidates.next().is_none()
            && tool_details::has_detail(tool, false)
        {
            let id = presentation::tool_preview_id(tool);
            open.insert(id.clone(), true);
            target = Some(id);
        }
    }
    Some(RevealedEntry {
        row: index,
        tool: target,
    })
}

pub(super) fn project(session: &Session, preview: Option<&str>) -> Vec<ChatRow> {
    #[cfg(feature = "performance")]
    let _span = tracing::debug_span!(target: "gupi::performance", "messages.project", preview = preview.is_some()).entered();
    let active = session
        .active_messages()
        .filter(|_| preview.is_none_or(|id| session.history().on_current_path(id)));
    let mut rows = project_rows(session.messages(preview), active);
    for row in &mut rows {
        if let RowKind::Run {
            active: true,
            started_at,
            ..
        } = &mut row.kind
        {
            *started_at = started_at.or(session.run_started_at());
        }
    }
    rows
}
fn project_rows(
    messages: Vec<DisplayMessage>,
    active_messages: Option<&HashSet<String>>,
) -> Vec<ChatRow> {
    let mut rows: Vec<ChatRow> = vec![];
    let mut started_at = None;
    for m in messages {
        let entries = m.entry.iter().cloned().collect();
        if m.role() == "user" {
            started_at = m.value["timestamp"].as_i64();
            rows.push(ChatRow {
                id: m.id.clone(),
                entries,
                kind: RowKind::User(m),
            });
        } else if m.role() == "bashExecution" {
            rows.push(ChatRow {
                id: m.id.clone(),
                entries,
                kind: RowKind::Shell(m),
            });
        } else if matches!(m.role(), "compaction" | "branch_summary") {
            started_at = None;
            // A compaction is a chronological assistant activity, not a container
            // for earlier messages. Keep both adjacent runs' answers intact.
            rows.push(ChatRow {
                id: m.id.clone(),
                entries,
                kind: if m.role() == "compaction" {
                    RowKind::Compaction(m)
                } else {
                    RowKind::BranchSummary(m)
                },
            });
        } else if let Some(ChatRow {
            entries,
            kind: RowKind::Run { messages, .. },
            ..
        }) = rows.last_mut()
        {
            entries.extend(m.entry.clone());
            messages.push(m);
        } else {
            rows.push(ChatRow {
                id: rows
                    .last()
                    .map(|r| format!("run-after-{}", r.id))
                    .unwrap_or_else(|| format!("run-{}", m.id)),
                entries,
                kind: RowKind::Run {
                    started_at: started_at.or_else(|| m.value["timestamp"].as_i64()),
                    messages: vec![m],
                    active: false,
                },
            });
        }
    }
    if let Some(active_messages) = active_messages {
        if rows
            .iter()
            .rev()
            .find(|row| !matches!(row.kind, RowKind::Shell(_)))
            .is_none_or(|row| !matches!(row.kind, RowKind::Run { .. }))
        {
            rows.push(ChatRow {
                id: rows
                    .last()
                    .map(|row| format!("run-after-{}", row.id))
                    .unwrap_or_else(|| "run-pending".into()),
                entries: vec![],
                kind: RowKind::Run {
                    messages: vec![],
                    active: true,
                    started_at,
                },
            });
        }
        for row in &mut rows {
            if let RowKind::Run {
                messages, active, ..
            } = &mut row.kind
            {
                *active = messages.is_empty()
                    || messages
                        .iter()
                        .any(|m| active_messages.contains(&m.signature()));
            }
        }
        // A reconnected streaming session may precede our first delivered event.
        if active_messages.is_empty()
            && let Some(ChatRow {
                kind: RowKind::Run { active, .. },
                ..
            }) = rows
                .iter_mut()
                .rev()
                .find(|row| matches!(row.kind, RowKind::Run { .. }))
        {
            *active = true;
        }
    }
    rows
}

/// Steering can leave several chronological fragments active. Only the newest
/// one owns the run-level status; earlier fragments still retain their content.
fn current_run_id<'a>(rows: impl DoubleEndedIterator<Item = &'a ChatRow>) -> Option<&'a str> {
    rows.rev().find_map(|row| {
        matches!(row.kind, RowKind::Run { active: true, .. }).then_some(row.id.as_str())
    })
}
impl HomeView {
    fn text_view(
        &self,
        key: &str,
        row: &str,
        id: String,
        text: String,
        cx: &App,
    ) -> markdown::Markdown {
        markdown::Markdown::new(
            format!("{key}-{id}"),
            text,
            self.views[key].scroller.downgrade(),
            self.views[key].markdown.clone(),
        )
        .row(row.to_owned(), self.views[key].row_positions.clone())
        .resources(self.resource_context(key, cx))
    }
    fn step_user_message(&mut self, next: bool, window: &mut Window, cx: &mut Context<Self>) {
        // Only the reading region / rail binds these actions, never the composer or source.
        if window.has_active_dialog(cx) || self.has_image_preview(cx) {
            return;
        }
        if let Some(view) = self.shown_key.as_ref().and_then(|key| self.views.get(key)) {
            let navigator = view.navigator.clone();
            window.defer(cx, move |window, cx| {
                navigator.update(cx, |navigator, cx| navigator.step(next, window, cx))
            });
        }
    }
    pub(super) fn render_messages(
        &self,
        max_width: Pixels,
        column: Option<ReadingColumn>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        #[cfg(feature = "performance")]
        let _span = tracing::debug_span!(target: "gupi::performance", "messages.render").entered();
        let section = |content: AnyElement| match column {
            Some(column) => v_flex()
                .ml(column.left)
                .w(column.width)
                .flex_1()
                .min_h_0()
                .child(content)
                .into_any_element(),
            None => content,
        };
        let notice = |content: AnyElement| match column {
            Some(column) => div()
                .ml(column.left)
                .w(column.width)
                .child(content)
                .into_any_element(),
            None => content,
        };
        let Some(key) = self.shown_key.clone() else {
            return section(self.render_welcome(None, cx));
        };
        let Some(view) = self.views.get(&key) else {
            return div().flex_1().into_any_element();
        };
        let owner = cx.entity().downgrade();
        let rows = view.rows.clone();
        let mut body = v_flex().flex_1().min_h_0().w_full();
        // Restored selection arrives before the asynchronous catalog scan has
        // materialized its session. A history-list notification can render here.
        let Some(session) = self.state.read(cx).sessions().get(&key) else {
            return body.into_any_element();
        };
        use gupi_conversation::conversation::BodyState;
        match session.body_state() {
            BodyState::New => {
                return body
                    .child(section(self.render_welcome(Some(session), cx)))
                    .into_any_element();
            }
            BodyState::Loading(stage) => {
                return body
                    .child(section(
                        content::skeleton(stage, max_width, cx).into_any_element(),
                    ))
                    .into_any_element();
            }
            BodyState::Failed(error) => {
                return body
                    .child(section(
                        self.render_content_error(
                            "retry-messages",
                            "conversation-load-failed",
                            error,
                            cx,
                        )
                        .into_any_element(),
                    ))
                    .into_any_element();
            }
            BodyState::Ready
                if session.empty_conversation() && session.info().path.as_os_str().is_empty() =>
            {
                return body
                    .child(section(self.render_welcome(Some(session), cx)))
                    .into_any_element();
            }
            BodyState::Ready => {}
            BodyState::Refreshing(stage) => {
                body = body.child(notice(content::refreshing(stage, cx).into_any_element()));
            }
            BodyState::RefreshFailed(error) => {
                body = body.child(notice(
                    self.render_content_error(
                        "retry-messages",
                        "conversation-refresh-failed",
                        error,
                        cx,
                    )
                    .into_any_element(),
                ));
            }
        }
        let ring = cx.theme().ring;
        let mut body = body
            .id("conversation-messages")
            .debug_selector(|| "conversation-messages".into())
            .key_context("GupiMessages")
            .track_focus(&self.messages_focus)
            .on_action(
                cx.listener(|this, _: &navigator::PreviousUser, window, cx| {
                    this.step_user_message(false, window, cx)
                }),
            )
            .on_action(cx.listener(|this, _: &navigator::NextUser, window, cx| {
                this.step_user_message(true, window, cx)
            }))
            .focus_visible(move |style| {
                style.shadow(vec![BoxShadow {
                    color: ring,
                    offset: point(px(0.), px(0.)),
                    blur_radius: px(0.),
                    spread_radius: px(2.),
                    inset: true,
                }])
            });
        if view
            .preview
            .as_deref()
            .is_some_and(|id| !session.history().on_current_path(id))
        {
            let target = view
                .preview
                .as_deref()
                .and_then(|id| session.history().preview_leaf(id));
            let can_continue = session.can_navigate() && target.is_some();
            let continue_key = key.clone();
            body = body.child(notice(
                h_flex()
                    .px_4()
                    .py_2()
                    .gap_2()
                    .bg(cx.theme().muted)
                    .child(div().flex_1().child(t(cx, "conversation-preview")))
                    .child(
                        Button::new("continue-preview")
                            .small()
                            .label(t(cx, "conversation-continue"))
                            .disabled(!can_continue)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                if let Some(target) = &target {
                                    this.continue_from(&continue_key, target.clone(), window, cx);
                                }
                            })),
                    )
                    .child(
                        Button::new("return-current")
                            .small()
                            .label(t(cx, "conversation-return-current"))
                            .on_click(
                                cx.listener(|this, _, window, cx| this.return_current(window, cx)),
                            ),
                    )
                    .into_any_element(),
            ));
        }
        if rows.is_empty() {
            body = body.child(section(
                v_flex()
                    .flex_1()
                    .justify_center()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .text_sm()
                            .text_color(cx.theme().muted_foreground)
                            .child(t(cx, "conversation-empty-history")),
                    )
                    .into_any_element(),
            ));
        } else {
            let rem = window.rem_size();
            let mut list_style = StyleRefinement::default().pt_2().pb_4();
            if let Some(column) = column {
                // GPUI lays out visible rows on every draw. Keep the list's
                // measuring constraint stable during motion so the estimates
                // for offscreen rows are discarded only when the width settles.
                list_style = list_style.w(window.viewport_size().width + column.list_measure_width);
            }
            let viewport = view.changes.viewport.clone();
            let frame = self.message_frame.clone();
            let measurement = view.navigator.read(cx).frame.clone();
            let begin_measurement = measurement.clone();
            let row_measurement = measurement.clone();
            let landing = view
                .history_landing
                .current(view.preview.as_deref())
                .cloned();
            let begin_landing = landing.clone();
            let row_landing = landing.clone();
            let landing_overlay = landing.map(|request| {
                request.layer(
                    measurement.clone(),
                    column.and_then(|column| column.history_cover),
                    view.scroller.clone(),
                )
            });
            let navigator = view.navigator.clone();
            let revision = navigator.read(cx).revision();
            let scroller = view.scroller.clone();
            let temporary = self.state.read(cx).is_temporary();
            body = body.child(
                div()
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .relative()
                    .child(
                        canvas(
                            move |_, _, _| {
                                frame.set(frame.get().saturating_add(1));
                                if let Some(request) = &begin_landing {
                                    request.begin_frame();
                                }
                                let mut frame = begin_measurement.borrow_mut();
                                frame.rows.clear();
                                frame.serial += 1;
                            },
                            |_, _, _, _| {},
                        )
                        .absolute(),
                    )
                    .child(
                        MessageScroller::new(
                            format!("messages-{key}"),
                            view.scroller.clone(),
                            move |index, _window, cx| {
                                let Some(row) = rows.get(index) else {
                                    return div().into_any_element();
                                };
                                owner
                                    .read_with(cx, |this, cx| {
                                        let content = this.render_row(&key, row, owner.clone(), cx);
                                        #[cfg(feature = "performance")]
                                        let content = crate::performance::measure(
                                            "message_row",
                                            false,
                                            content,
                                        );
                                        let measured = row_measurement.clone();
                                        let landing = row_landing
                                            .as_ref()
                                            .filter(|request| request.matches(&row.id, None))
                                            .cloned();
                                        let gutter = rem * panes::geometry::BODY_GUTTER_REM;
                                        let content = div()
                                            .w_full()
                                            .max_w(max_width)
                                            .child(content)
                                            .when_some(column, |content, column| {
                                                content.w((column.width - gutter * 2.).max(px(0.)))
                                            });
                                        div()
                                            .w_full()
                                            .flex()
                                            .justify_center()
                                            .when_some(column, |row, column| {
                                                row.justify_start().pl(column.left)
                                            })
                                            .pt(row.spacing_before(
                                                index
                                                    .checked_sub(1)
                                                    .and_then(|i| rows.get(i))
                                                    .map(Rc::as_ref),
                                            ))
                                            .child(content)
                                            .on_children_prepainted(move |bounds, window, _| {
                                                if let Some(bounds) = bounds.first() {
                                                    if let Some(request) = &landing {
                                                        request.measure(*bounds, None, window);
                                                    }
                                                    measured
                                                        .borrow_mut()
                                                        .rows
                                                        .push((index, *bounds));
                                                }
                                            })
                                            .into_any_element()
                                    })
                                    .unwrap_or_else(|_| div().into_any_element())
                            },
                        )
                        // Gupi owns spacing between row kinds; the scroller's default
                        // bottom padding would separate compaction from its run.
                        .with_row_style(StyleRefinement::default().px_5().pb_0())
                        // Keep the breathing room on the last row so it scrolls away with it.
                        .with_list_style(list_style)
                        .with_bottom_fade(cx.theme().background)
                        .with_jump_button_label(t(cx, "conversation-bottom"))
                        .when_some(column, |scroller, column| {
                            scroller.with_jump_button_style(
                                StyleRefinement::default().relative().left(
                                    column.left + (column.width - column.viewport_width) / 2.,
                                ),
                            )
                        })
                        .size_full(),
                    )
                    .children(landing_overlay)
                    .when(temporary, |body| body.child(navigator.clone()))
                    .on_children_prepainted(move |bounds, window, cx| {
                        if let Some(bounds) = bounds.get(1) {
                            // List padding belongs to the boundary rows;
                            // autoscroll compares against the full list viewport.
                            let track = *bounds;
                            measurement.borrow_mut().track = Some(track);
                            let bounds = column.map_or(track, |column| {
                                Bounds::new(
                                    point(track.left() + column.left, track.top()),
                                    size(column.width, track.size.height),
                                )
                            });
                            viewport.set(Some(bounds));
                            let rows = measurement.borrow().rows.clone();
                            let host = if temporary {
                                bounds
                            } else {
                                measurement.borrow().host.unwrap_or(track)
                            };
                            let serial = measurement.borrow().serial;
                            let guard = measurement.clone();
                            let column = rows.first().map_or(bounds.left(), |(_, row)| row.left());
                            let navigator = navigator.clone();
                            let top = scroller.read(cx).logical_scroll_top();
                            window.defer(cx, move |window, cx| {
                                if guard.borrow().serial != serial {
                                    return;
                                }
                                navigator.update(cx, |navigator, cx| {
                                    navigator.measure(
                                        navigator::ViewportFrame {
                                            revision,
                                            viewport: bounds,
                                            host,
                                            painted: rows,
                                            column,
                                            top,
                                        },
                                        window,
                                        cx,
                                    )
                                })
                            });
                        }
                    }),
            );
        }
        body.into_any_element()
    }
    fn toggle_process(
        &mut self,
        key: &str,
        row: &str,
        id: &str,
        current: bool,
        cx: &mut Context<Self>,
    ) {
        self.set_process_open(key, row, id, current, !current, cx);
    }

    fn set_process_open(
        &mut self,
        key: &str,
        row: &str,
        id: &str,
        default: bool,
        open: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(view) = self.views.get_mut(key) else {
            return;
        };
        if view.process_open.get(id).copied().unwrap_or(default) == open {
            return;
        }
        let Some(index) = view.row_positions.borrow().get(row).copied() else {
            return;
        };
        view.process_open.insert(id.to_owned(), open);
        view.scroller.update(cx, |scroller, cx| {
            scroller.remeasure_items(index..index + 1, cx);
        });
        cx.notify();
    }
    fn render_row(
        &self,
        key: &str,
        row: &ChatRow,
        owner: WeakEntity<HomeView>,
        cx: &App,
    ) -> AnyElement {
        #[cfg(feature = "performance")]
        let _span = tracing::debug_span!(target: "gupi::performance", "messages.render_row", active = row.active()).entered();
        match &row.kind {
            RowKind::User(m) => {
                let state = self.state.clone();
                let target = key.to_owned();
                let entry = m.entry.clone();
                let can_fork = self.state.read(cx).sessions().get(key).is_some_and(|s| {
                    !self.state.read(cx).is_temporary()
                        && !s.settings_busy()
                        && !s.model_change().unconfirmed()
                        && entry
                            .as_ref()
                            .is_some_and(|id| s.fork_options().iter().any(|m| &m.entry_id == id))
                });
                let text = m.text();
                let view = &self.views[key];
                let images: Vec<_> = m
                    .value
                    .get("content")
                    .and_then(|v| v.as_array())
                    .into_iter()
                    .flatten()
                    .enumerate()
                    .filter(|(_, block)| block["type"].as_str() == Some("image"))
                    .map(|(index, _)| images::MessageImage {
                        preview_host: self.image_preview.clone(),
                        id: format!("user-image-{key}-{}-{index}", m.id),
                        row: images::ImageRow::new(&row.id, view),
                        source: images::ImageSource::from_message(m, index),
                    })
                    .collect();
                let skill = resources::skill(&text);
                let body = resources::file_references(
                    skill
                        .as_ref()
                        .map_or(text.as_str(), |skill| skill.arguments),
                );
                let content = MessageContent::new()
                    .when(!images.is_empty(), |content| {
                        content.child(
                            h_flex()
                                .id(format!("user-images-{key}-{}", m.id))
                                .test_support()
                                .max_w_full()
                                .flex_wrap()
                                .justify_end()
                                .gap_2()
                                .children(images),
                        )
                    })
                    .when_some(skill, |content, skill| {
                        let path = PathBuf::from(skill.path);
                        let resource = self.resource_context(key, cx);
                        content.child(
                            v_flex()
                                .max_w_full()
                                .min_w_0()
                                .items_end()
                                .gap_1()
                                .child(
                                    h_flex().gap_1().child(
                                        Button::new(format!("skill-open-{}", m.id))
                                            .ghost()
                                            .small()
                                            .icon(IconName::BookOpen)
                                            .label(skill.name.to_owned())
                                            .tooltip(skill.path.to_owned())
                                            .on_click(move |event, window, cx| {
                                                if let Some(resource) = &resource {
                                                    resource.open(
                                                        path.clone(),
                                                        matches!(event, ClickEvent::Keyboard(_)),
                                                        window,
                                                        cx,
                                                    );
                                                }
                                            }),
                                    ),
                                )
                                .child(
                                    self.fold(
                                        (key, &row.id),
                                        &format!("skill-{}", m.id),
                                        Disclosure::resource(t(cx, "resource-skill-content")),
                                        false,
                                        self.text_view(
                                            key,
                                            &row.id,
                                            format!("skill-text-{}", m.id),
                                            skill.body.to_owned(),
                                            cx,
                                        )
                                        .into_any_element(),
                                        cx,
                                    ),
                                ),
                        )
                    })
                    .when(!body.trim().is_empty(), |content| {
                        content.bubble(
                            Bubble::new().with_variant(BubbleVariant::Muted).content(
                                BubbleContent::new().child(
                                    div()
                                        .id(format!("user-text-{key}-{}", m.id))
                                        .test_support()
                                        .child(
                                            self.text_view(
                                                key,
                                                &row.id,
                                                format!("text-{}", m.id),
                                                body,
                                                cx,
                                            )
                                            .quote(
                                                owner.clone(),
                                                key,
                                                "user",
                                            ),
                                        ),
                                ),
                            ),
                        )
                    });
                let label = t(cx, "conversation-fork");
                div()
                    .id(row.id.clone())
                    .child(
                        Message::new()
                            .alignment(MessageAlignment::End)
                            .content(content)
                            .footer(
                                MessageFooter::new().child(actions::MessageActions {
                                    id: format!("{key}-{}", m.id),
                                    message: m.clone(),
                                    text: m.text(),
                                    before_copy: Some(
                                        Button::new(format!("fork-{key}-{}", m.id))
                                            .ghost()
                                            .xsmall()
                                            .icon(IconName::GitBranch)
                                            .disabled(!can_fork)
                                            .tooltip(label.clone())
                                            .accessibility_label(label)
                                            .on_click(move |_, _, cx| {
                                                if let Some(entry) = entry.clone() {
                                                    state.update(cx, |s, cx| {
                                                        s.fork(&target, entry, cx)
                                                    });
                                                }
                                            }),
                                    ),
                                }),
                            ),
                    )
                    .into_any_element()
            }
            RowKind::Shell(message) => self.render_shell(key, row, message, cx),
            RowKind::Compaction(m) => Message::new()
                .content(MessageContent::new().child(self.summary_trigger(m, cx)))
                .into_any_element(),
            RowKind::BranchSummary(m) => Message::new()
                .header(
                    MessageHeader::new()
                        .content_inset(false)
                        .child(t(cx, "conversation-branch-summary")),
                )
                .content(MessageContent::new().child(self.text_view(
                    key,
                    &row.id,
                    format!("text-{}", m.id),
                    m.text(),
                    cx,
                )))
                .into_any_element(),
            RowKind::Run {
                messages,
                active,
                started_at,
            } => {
                let content =
                    RunContent::project_indexed(messages, *active, &self.views[key].tools);
                let current = current_run_id(self.views[key].rows.iter().map(Rc::as_ref))
                    == Some(row.id.as_str());
                let mut result = MessageGroup::new().w_full();
                if !content.has_process()
                    && *active
                    && current
                    && !content.interrupted
                    && !content.final_started
                    && content.answer_text.is_empty()
                {
                    result = result.child(
                        Marker::new()
                            .with_variant(MarkerVariant::Border)
                            .content(MarkerContent::new().child(self.views[key].clock.clone())),
                    );
                }
                for section in &content.sections {
                    match section {
                        RunSection::Error(index) => {
                            result = result.child(
                                div().text_sm().text_color(cx.theme().danger).child(
                                    messages[*index].value["errorMessage"]
                                        .as_str()
                                        .unwrap_or_default()
                                        .to_owned(),
                                ),
                            );
                        }
                        RunSection::Stopped => {
                            result = result.child(
                                div()
                                    .text_sm()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(t(cx, "conversation-interrupted")),
                            );
                        }
                        RunSection::Custom(index) => {
                            result = result.child(self.render_plugin(
                                key,
                                &row.id,
                                &messages[*index],
                                cx,
                            ));
                        }
                        RunSection::Process(range) if content.has_process() => {
                            let first = range.start == 0;
                            let title = if first && (!*active || current) {
                                metadata::process_title(messages, *active, *started_at, cx)
                            } else {
                                t(cx, "conversation-process")
                            };
                            let outcome = activity::run_outcome(messages);
                            let locked = (*active && !content.final_started)
                                || content.interrupted
                                || outcome != RunOutcome::Complete;
                            let failed_steps = content.activities[range.clone()].iter().filter(|item| {
                                matches!(item, Activity::Tool(tool) if presentation::tool_failed(tool))
                            }).count();
                            let clock = *active && current && first;
                            let line = TraceLine::new()
                                .status(
                                    (!*active && outcome == RunOutcome::Failed)
                                        .then_some(TraceStatus::Error),
                                )
                                .when(failed_steps > 0, |line| {
                                    line.child(TraceIcon::new().child(
                                        gpui_kit::component::Icon::new(IconName::CircleAlert),
                                    ))
                                })
                                .map(|line| {
                                    if clock {
                                        line.child(self.views[key].clock.clone())
                                    } else {
                                        line.title(TraceTitle::new(title.clone()))
                                    }
                                });
                            let mut heading = TraceHeading::run(title, line, locked);
                            if failed_steps > 0 {
                                heading = heading.note(tool_preview::count(
                                    cx,
                                    "tool-preview-failed-steps",
                                    failed_steps,
                                ));
                            }
                            let blocks = content.blocks_in(range.clone());
                            let open = &self.views[key].process_open;
                            let keep_visible = !open.is_empty()
                                && blocks
                                    .iter()
                                    .any(|block| presentation::block_open(open, block));
                            let process = self.trace_fold(
                                (key, &row.id),
                                &content.process_id(&row.id, range),
                                heading,
                                *active
                                    || content.interrupted
                                    || content.answer.is_none()
                                    || keep_visible,
                                || {
                                    let last = blocks.len().saturating_sub(1);
                                    MessageGroup::new()
                                        .w_full()
                                        .children(blocks.into_iter().enumerate().map(
                                            |(i, block)| {
                                                self.render_block(
                                                    key,
                                                    &row.id,
                                                    block,
                                                    *active
                                                        && !content.final_started
                                                        && range.end == content.activities.len()
                                                        && i == last,
                                                    cx,
                                                )
                                            },
                                        ))
                                        .into_any_element()
                                },
                                cx,
                            );
                            #[cfg(feature = "performance")]
                            let process = crate::performance::measure(
                                "run_trace",
                                *active && !content.final_started,
                                process,
                            );
                            result = result.child(process);
                        }
                        RunSection::Process(_) => {}
                        RunSection::Answer => {
                            let m =
                                &messages[content.answer.expect("answer section has a message")];
                            result = result.child(
                                Message::new()
                                    .content(
                                        MessageContent::new().child(
                                            self.text_view(
                                                key,
                                                &row.id,
                                                format!("text-{}", m.id),
                                                content.answer_text.clone(),
                                                cx,
                                            )
                                            .quote(owner.clone(), key, "assistant")
                                            .stream_fade(),
                                        ),
                                    )
                                    .footer(MessageFooter::new().content_inset(false).child(
                                        actions::MessageActions {
                                            id: format!("{key}-{}", m.id),
                                            message: m.clone(),
                                            text: content.answer_text.clone(),
                                            before_copy: None,
                                        },
                                    )),
                            );
                        }
                    }
                }
                let files = self.views[key].edited_files.files(&row.id);
                if !files.is_empty() {
                    result = result.child(self.edited_files_card(key, &row.id, owner, cx));
                }
                result.into_any_element()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn shell_rows_keep_real_ids_and_do_not_create_a_second_agent_run() {
        let assistant = gupi_conversation::history::DisplayMessage::new(
            "assistant".into(),
            serde_json::json!({"role":"assistant","timestamp":1,"content":"working"}),
        );
        let active = std::collections::HashSet::from([assistant.signature()]);
        let shell = gupi_conversation::history::DisplayMessage::new(
            "entry-shell".into(),
            serde_json::json!({"role":"bashExecution","command":"printf repeat","output":"done"}),
        );
        let mut repeated = shell.clone();
        repeated.id = "entry-shell-2".into();
        let rows = super::project_rows(vec![assistant, shell, repeated], Some(&active));
        assert_eq!(rows.len(), 3);
        assert!(rows[0].active());
        assert_eq!(rows[1].id, "entry-shell");
        assert!(matches!(rows[1].kind, super::RowKind::Shell(_)));
        assert_eq!(rows.iter().filter(|row| row.active()).count(), 1);
    }

    use super::ChatRow;
    use super::RowKind;
    use super::RunContent;
    use super::current_run_id;
    use super::project_rows;
    use gupi_conversation::history::DisplayMessage;
    use std::collections::HashMap;
    use std::collections::HashSet;
    #[test]
    fn installed_pi_recording_updates_the_projection_during_each_message() {
        use super::Activity;
        use super::project;
        use gupi_conversation::conversation::Session;
        let events: Vec<serde_json::Value> =
            include_str!("../../../../tests/fixtures/rpc-message-stream.jsonl")
                .lines()
                .map(|line| serde_json::from_str(line).unwrap())
                .collect();
        let mut thinking_updates = 0;
        let mut text_updates = 0;
        let mut call_starts = 0;
        for (index, event) in events.iter().enumerate() {
            if event["type"] != "message_update" {
                continue;
            }
            assert!(event.get("message").is_none());
            let session = Session::from_rpc_messages(&events[..=index]);
            let previous = Session::from_rpc_messages(&events[..index]);
            let mut incremental = project(&previous, None);
            let updated = session
                .message_update_since(previous.content_revision())
                .expect("consecutive stream update");
            assert!(
                incremental
                    .iter_mut()
                    .any(|row| row.update_message(updated))
            );
            assert!(
                session
                    .message_update_since(session.content_revision())
                    .is_none()
            );
            if previous.content_revision() > 0 {
                assert!(
                    session
                        .message_update_since(previous.content_revision() - 1)
                        .is_none()
                );
            }
            let RowKind::Run {
                messages, active, ..
            } = &incremental.last().unwrap().kind
            else {
                panic!("missing run")
            };
            assert!(messages.last().unwrap().completed_at.is_none());
            let content = RunContent::project(
                messages,
                &session
                    .tools()
                    .iter()
                    .map(|tool| tool.as_ref().clone())
                    .collect::<Vec<_>>(),
                *active,
            );
            let delta = &event["assistantMessageEvent"];
            match delta["type"].as_str() {
                Some("thinking_delta") => {
                    thinking_updates += 1;
                    assert!(
                        matches!(content.activities.last(), Some(Activity::Text { text, running: true, .. })
                        if text.ends_with(delta["delta"].as_str().unwrap()))
                    );
                }
                Some("text_delta") => {
                    text_updates += 1;
                    assert!(
                        content
                            .answer_text
                            .ends_with(delta["delta"].as_str().unwrap())
                    );
                }
                Some("toolcall_start") => {
                    call_starts += 1;
                    assert!(
                        matches!(content.activities.last(), Some(Activity::Tool(tool))
                        if tool.name == delta["toolName"].as_str().unwrap())
                    );
                }
                _ => {}
            }
        }
        assert_eq!((thinking_updates, text_updates, call_starts), (18, 6, 2));
        let session = Session::from_rpc_messages(&events);
        assert_eq!(
            session
                .messages(None)
                .iter()
                .filter(|m| m.role() == "assistant")
                .count(),
            3
        );
        assert!(session.interrupted());
    }

    #[test]
    fn rpc_deltas_reach_visible_rows_before_message_end() {
        use super::Activity;
        use super::ActivityBlock;
        use super::ToolStatus;
        use super::project;
        use gupi_conversation::conversation::Session;
        use serde_json::json;

        let mut wire = vec![
            json!({"type":"message_start", "message":{"role":"user", "timestamp":1, "content":[{"type":"text", "text":"检查文件"}]}}),
            json!({"type":"message_start", "message":{"role":"assistant", "timestamp":2, "stopReason":"pending", "content":[]}}),
            json!({"type":"message_update", "assistantMessageEvent":{"type":"thinking_start", "contentIndex":0}}),
        ];
        let project_run = |wire: &[serde_json::Value]| {
            let session = Session::from_rpc_messages(wire);
            let rows = project(&session, None);
            let RowKind::Run {
                messages, active, ..
            } = &rows.last().unwrap().kind
            else {
                panic!("missing run")
            };
            assert!(*active);
            RunContent::project(
                messages,
                &session
                    .tools()
                    .iter()
                    .map(|tool| tool.as_ref().clone())
                    .collect::<Vec<_>>(),
                *active,
            )
        };
        assert!(
            matches!(project_run(&wire).activities.last(), Some(Activity::Text {
            text, thinking: true, running: true, ..
        }) if text.is_empty())
        );

        wire.extend([
            json!({"type":"message_update", "assistantMessageEvent":{"type":"thinking_delta", "contentIndex":0, "delta":"先检查"}}),
            json!({"type":"message_update", "assistantMessageEvent":{"type":"thinking_delta", "contentIndex":0, "delta":"目录"}}),
        ]);
        assert!(
            matches!(project_run(&wire).activities.last(), Some(Activity::Text {
            text, thinking: true, running: true, ..
        }) if text == "先检查目录")
        );

        wire.extend([
            json!({"type":"message_update", "assistantMessageEvent":{"type":"thinking_end", "contentIndex":0, "content":"先检查目录。"}}),
            json!({"type":"message_update", "assistantMessageEvent":{"type":"text_start", "contentIndex":1}}),
            json!({"type":"message_update", "usage":{"output":8}, "assistantMessageEvent":{"type":"text_delta", "contentIndex":1, "delta":"我来读取"}}),
        ]);
        let content = project_run(&wire);
        assert_eq!(content.answer_text, "我来读取");
        assert!(!content.final_started);
        assert!(
            matches!(&content.activities[0], Activity::Text { text, running: false, .. } if text == "先检查目录。")
        );
        assert_eq!(
            Session::from_rpc_messages(&wire).live()[1].value["usage"]["output"],
            8
        );

        wire.extend([
            json!({"type":"message_update", "assistantMessageEvent":{"type":"text_end", "contentIndex":1, "content":"我来读取技能"}}),
            json!({"type":"message_update", "assistantMessageEvent":{"type":"toolcall_start", "contentIndex":2, "id":"read-1", "toolName":"read"}}),
            json!({"type":"message_update", "assistantMessageEvent":{"type":"toolcall_delta", "contentIndex":2, "delta":"{\"path\":\"skills/"}}),
        ]);
        assert!(
            matches!(project_run(&wire).activities.last(), Some(Activity::Tool(tool)) if tool.name == "read" && tool.status == ToolStatus::Running)
        );
        wire.push(json!({"type":"message_update", "assistantMessageEvent":{
            "type":"toolcall_delta", "contentIndex":2, "delta":"review/SKILL.md\"}"
        }}));
        assert!(
            matches!(project_run(&wire).activities.last(), Some(Activity::Tool(tool))
            if tool.summary() == Some("review"))
        );
        wire.push(json!({"type":"message_update", "assistantMessageEvent":{
            "type":"toolcall_end", "contentIndex":2,
            "toolCall":{"type":"toolCall", "id":"read-1", "name":"read", "arguments":{"path":"skills/final/SKILL.md"}}
        }}));
        let content = project_run(&wire);
        assert!(content.answer.is_none());
        assert!(
            matches!(content.blocks_in(0..content.activities.len())[1], ActivityBlock::Message(Activity::Text { text, .. }) if text == "我来读取技能")
        );
        assert!(
            matches!(content.activities.last(), Some(Activity::Tool(tool)) if tool.summary() == Some("final"))
        );
        assert!(wire.iter().all(|e| e["type"] != "message_end"));
    }
    fn message(id: &str, role: &str) -> DisplayMessage {
        {
            let mut record = DisplayMessage::new(
                id.into(),
                serde_json::json! ({ "role" : role , "content" : id , "timestamp" : id }),
            );
            record.entry = Some(id.into());
            record.final_answer_part = None;
            record.completed_at = None;
            record
        }
    }
    #[test]
    fn find_includes_users_and_selects_eligible_assistant_prose_in_the_current_projection() {
        let mut process = message("process", "assistant");
        process.value_mut()["content"] = serde_json::json!([
            {"type":"thinking","thinking":"private thought"},
            {"type":"text","text":"first explanation"},
            {"type":"toolCall","id":"call","name":"read","arguments":{}}
        ]);
        process.value_mut()["stopReason"] = "toolUse".into();
        let mut answer = message("answer", "assistant");
        answer.value_mut()["content"] =
            serde_json::json!([{"type":"text","text":"pending answer"}]);
        answer.value_mut()["stopReason"] = "pending".into();
        let rows_for = |answer: DisplayMessage| {
            project_rows(
                vec![
                    message("user", "user"),
                    process.clone(),
                    message("plugin", "custom"),
                    answer,
                ],
                None,
            )
        };
        let rows = rows_for(answer.clone());
        assert_eq!(rows[0].find_sources()[0].text, "user");
        let sources = rows[1].find_sources();
        assert_eq!(
            sources.iter().map(|s| s.text.as_str()).collect::<Vec<_>>(),
            ["first explanation", "pending answer"]
        );
        assert!(sources[0].process.is_some());
        assert!(sources[1].process.is_none());
        answer.value_mut()["stopReason"] = "stop".into();
        let rows = rows_for(answer.clone());
        assert_eq!(
            rows.iter()
                .flat_map(ChatRow::find_sources)
                .map(|source| source.text)
                .collect::<Vec<_>>(),
            ["user", "pending answer"]
        );
        assert_eq!(rows[1].find_sources().len(), 1);
        assert_eq!(rows[1].find_sources()[0].text, "pending answer");
        answer.value_mut()["stopReason"] = "aborted".into();
        assert_eq!(rows_for(answer)[1].find_sources().len(), 2);
        let other_branch = project_rows(
            vec![
                message("other-user", "user"),
                message("branch-answer", "assistant"),
            ],
            None,
        );
        assert_eq!(other_branch[1].find_sources()[0].text, "branch-answer");
    }
    #[test]
    fn find_user_messages_share_the_rendered_text_identity_and_exclude_images() {
        let mut user = message("mixed", "user");
        user.value_mut()["content"] = serde_json::json!([
            {"type":"text", "text":"用户 **问题**"},
            {"type":"image", "mimeType":"image/png", "data":"image-only-needle"},
            {"type":"text", "text":"后续文字"}
        ]);
        let rows = project_rows(vec![user.clone()], None);
        let sources = rows[0].find_sources();
        assert_eq!(sources.len(), 1);
        assert_eq!(sources[0].id, "text-mixed");
        assert_eq!(sources[0].row, rows[0].id);
        assert_eq!(sources[0].text, user.text());
        assert!(!sources[0].text.contains("image-only-needle"));
        assert!(sources[0].process.is_none());

        user.value_mut()["content"] = serde_json::json!([
            {"type":"image", "mimeType":"image/png", "data":"image-only-needle"},
            {"type":"text", "text":" \n "}
        ]);
        assert!(project_rows(vec![user], None)[0].find_sources().is_empty());
    }
    #[test]
    fn locating_custom_keeps_process_closed_and_other_entries_open_all_segments() {
        let rows = project_rows(
            vec![
                message("u", "user"),
                message("a", "assistant"),
                message("plugin", "custom"),
                message("b", "assistant"),
                message("answer", "assistant"),
            ],
            None,
        );
        assert_eq!(rows.len(), 2, "plugin messages do not split a logical run");
        let mut open = HashMap::new();
        rows[1].reveal(
            "plugin",
            &super::tools::ToolIndex::project(rows.iter(), &[]),
            &mut open,
        );
        assert!(open.is_empty());
        rows[1].reveal(
            "b",
            &super::tools::ToolIndex::project(rows.iter(), &[]),
            &mut open,
        );
        assert_eq!(open.get("run-after-u"), Some(&true));
        assert_eq!(open.get("run-after-u-process-b"), Some(&true));
    }
    #[test]
    fn locating_tool_opens_the_group_after_a_plugin_message() {
        let tool = |id: &str| {
            let mut m = message(id, "assistant");
            m.value_mut()["content"] = serde_json::json!([
                {"type":"toolCall","id":id,"name":"read","arguments":{"path":id}}
            ]);
            m
        };
        let rows = project_rows(
            vec![
                message("u", "user"),
                tool("a"),
                message("plugin", "custom"),
                tool("b"),
                tool("c"),
                message("answer", "assistant"),
            ],
            None,
        );
        let mut open = HashMap::new();
        rows[1].reveal(
            "c",
            &super::tools::ToolIndex::project(rows.iter(), &[]),
            &mut open,
        );
        assert_eq!(open.get("run-after-u-process-tool-b"), Some(&true));
        assert_eq!(open.get("group-tool-b"), Some(&true));
        assert!(!open.contains_key("run-after-u"));
        assert!(!open.contains_key("group-tool-a"));
    }
    #[test]
    fn locating_cross_run_results_reveals_the_call_owner_and_group() {
        for boundary in ["user", "compaction"] {
            let mut call = message("call", "assistant");
            call.value_mut()["content"] = serde_json::json!([{"type":"toolCall","id":"one","name":"read","arguments":{"path":"a.rs"}}]);
            let mut result = message("result", "toolResult");
            result.value_mut()["toolCallId"] = "one".into();
            result.value_mut()["toolName"] = "read".into();
            result.value_mut()["content"] =
                serde_json::json!([{"type":"text","text":"recorded file contents"}]);
            let rows = project_rows(
                vec![
                    message("u", "user"),
                    call,
                    message("boundary", boundary),
                    result,
                ],
                None,
            );
            let tools = super::tools::ToolIndex::project(rows.iter(), &[]);
            let owner = rows
                .iter()
                .position(|row| row.entries.iter().any(|id| id == "call"))
                .unwrap();
            let result_row = rows
                .iter()
                .position(|row| row.entries.iter().any(|id| id == "result"))
                .unwrap();
            assert_ne!(owner, result_row);
            let mut open = HashMap::new();
            let assistant = super::reveal_entry(rows.iter(), &tools, "call", &mut open).unwrap();
            assert_eq!(assistant.row, owner);
            assert!(assistant.tool.is_none());
            assert!(!open.contains_key("tool-preview-tool-one"));
            open.clear();
            assert_eq!(
                super::reveal_entry(rows.iter(), &tools, "result", &mut open)
                    .map(|target| target.row),
                Some(owner)
            );
            assert_eq!(open.get(&rows[owner].id), Some(&true));
            assert_eq!(open.get("group-tool-one"), Some(&true));
            assert_eq!(open.get("tool-preview-tool-one"), Some(&true));
            assert!(!open.contains_key(&rows[result_row].id));
            // Non-tool history nodes still locate their chronological row.
            assert_eq!(
                super::reveal_entry(rows.iter(), &tools, "boundary", &mut open)
                    .map(|target| target.row),
                Some(2)
            );
        }
    }

    #[test]
    fn steering_does_not_collapse_an_earlier_part_of_the_active_run() {
        let first = message("a", "assistant");
        let second = message("b", "assistant");
        let active = HashSet::from([first.signature(), second.signature()]);
        let rows = project_rows(
            vec![
                message("u", "user"),
                first,
                message("steer", "user"),
                second,
            ],
            Some(&active),
        );
        assert!(matches!(rows[1].kind, RowKind::Run { active: true, .. }));
        assert!(matches!(rows[3].kind, RowKind::Run { active: true, .. }));
        assert_eq!(current_run_id(rows.iter()), Some(rows[3].id.as_str()));
        let settled = project_rows(vec![message("u", "user"), message("a", "assistant")], None);
        assert_eq!(current_run_id(settled.iter()), None);
    }
    #[test]
    fn compactions_preserve_chronological_messages_and_adjacent_answers() {
        let rows = project_rows(
            vec![
                message("u", "user"),
                message("a", "assistant"),
                message("c", "compaction"),
                message("after", "assistant"),
                message("c2", "compaction"),
                message("next", "user"),
            ],
            None,
        );
        assert_eq!(
            rows.iter()
                .flat_map(|row| row.entries.iter().map(String::as_str))
                .collect::<Vec<_>>(),
            ["u", "a", "c", "after", "c2", "next"]
        );
        assert_eq!(rows.len(), 6);
        assert!(matches!(rows[0].kind, RowKind::User(_)));
        assert!(matches!(rows[2].kind, RowKind::Compaction(_)));
        assert!(matches!(rows[4].kind, RowKind::Compaction(_)));
        for index in [1, 3] {
            let RowKind::Run { messages, .. } = &rows[index].kind else {
                panic!("assistant message must remain visible")
            };
            assert_eq!(RunContent::project(messages, &[], false).answer, Some(0));
        }
    }
    #[test]
    fn locating_a_compaction_keeps_its_detail_closed() {
        let rows = project_rows(
            vec![
                message("u", "user"),
                message("a", "assistant"),
                message("c", "compaction"),
            ],
            None,
        );
        let mut open = HashMap::new();
        for row in &rows {
            row.reveal(
                "c",
                &super::tools::ToolIndex::project(rows.iter(), &[]),
                &mut open,
            );
        }
        assert!(open.is_empty());
        open.clear();
        for row in &rows {
            row.reveal(
                "u",
                &super::tools::ToolIndex::project(rows.iter(), &[]),
                &mut open,
            );
        }
        assert!(open.is_empty());
    }
    #[test]
    fn first_message_has_a_stable_working_row_before_assistant_output() {
        let mut user = message("user", "user");
        user.value_mut()["timestamp"] = serde_json::json!(1000);
        let before = project_rows(vec![user.clone()], Some(&HashSet::new()));
        assert_eq!(before.len(), 2);
        assert_eq!(current_run_id(before.iter()), Some(before[1].id.as_str()));
        assert!(
            matches!(&before[1].kind, RowKind::Run { active: true, messages, started_at: Some(1000) } if messages.is_empty())
        );
        let reply = message("reply", "assistant");
        let after = project_rows(
            vec![user, reply.clone()],
            Some(&HashSet::from([reply.signature()])),
        );
        assert_eq!(before[1].id, after[1].id);
        assert!(matches!(
            after[1].kind,
            RowKind::Run {
                active: true,
                started_at: Some(1000),
                ..
            }
        ));
    }
}
