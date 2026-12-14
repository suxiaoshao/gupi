//! Window-owned readers for recorded summaries and live tool details.
use super::actions::{copy_button, record_copy_button};
use super::activity::Tool;
use super::diff::DiffBlock;
use super::markdown::{embedded_code_style, has_selection};
use super::presentation::code_fence;
use super::presentation::tool_action;
use super::tool_details;
use super::tool_details::Detail;
use super::tool_details::Section;
use super::tools::ToolProjection;
use super::*;
use crate::components::code_block::{
    CodeBlock, CodeBlockActions, CodeBlockHeader, CodeBlockSize, CodeBlockTitle, CodeBlockVariant,
};
use gpui_kit::base::{SelectableText, TextSelection};
use gpui_kit::component::StyledExt;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::text::TextView;
use gpui_kit::component::text::TextViewState;

#[derive(Clone)]
struct Target {
    key: String,
    tool: String,
    preview: Option<String>,
}
struct TextBlock {
    source: String,
    view: Entity<TextViewState>,
    replacement_pending: bool,
    _subscription: Subscription,
}
struct DetailsView {
    tool: Option<Tool>,
    metadata: Vec<Detail>,
    sections: Vec<Section>,
    text: BTreeMap<String, TextBlock>,
    diffs: BTreeMap<String, DiffBlock>,
    tool_revision: Option<(u64, u64, bool)>,
    projection: ToolProjection,
    tool_source: Option<Rc<Tool>>,
    scroll: ScrollHandle,
    follow: bool,
    nested_expanded: bool,
    _subscription: Option<Subscription>,
}

fn code_source(language: &str, text: &str) -> String {
    // Each TextView contains one code block. EOF closes it for rendering;
    // omitting the closing fence keeps cumulative output append-compatible.
    // A longer fence in the payload changes the opener and correctly replaces it.
    format!("{}{language}\n{text}", code_fence(text))
}

impl HomeView {
    pub(super) fn summary_trigger(&self, message: &DisplayMessage, cx: &App) -> impl IntoElement {
        let text = message.text();
        let selector = format!("summary-details-{}", message.id);
        Button::new(format!("summary-details-{}", message.id))
            .debug_selector(move || selector.clone())
            .ghost()
            .small()
            .icon(IconName::FileText)
            .label(t(cx, "conversation-compaction"))
            .tooltip(t(cx, "message-details-open"))
            .on_click(move |_, window, cx| {
                let text = text.clone();
                let copy = text.clone();
                let view = cx.new(|cx| {
                    let mut view = DetailsView::empty();
                    view.sections.push(Section {
                        id: "summary",
                        label: "conversation-compaction",
                        parts: vec![Detail::Code {
                            language: String::new(),
                            text,
                        }],
                    });
                    view.sync_text(window, cx);
                    view
                });
                window.open_dialog(cx, move |dialog, window, cx| {
                    dialog
                        .title(
                            h_flex()
                                .gap_2()
                                .mr_8()
                                .child(t(cx, "conversation-compaction"))
                                .child(copy_button(
                                    format!("summary-copy-all-{}", view.entity_id().as_u64()),
                                    copy.clone(),
                                    t(cx, "message-details-copy-all"),
                                    window,
                                    cx,
                                )),
                        )
                        .width(
                            (window.rem_size() * 48.)
                                .min(window.viewport_size().width - window.rem_size() * 2.),
                        )
                        .on_ok(|_, _, _| false)
                        .content({
                            let view = view.clone();
                            move |content, _, _| content.min_h_0().child(view.clone())
                        })
                });
            })
    }

    pub(super) fn tool_record_button(&self, key: &str, tool: &Tool, cx: &App) -> impl IntoElement {
        ToolRecordButton {
            target: Target {
                key: key.to_owned(),
                tool: tool.id.clone(),
                preview: self.views[key].preview.clone(),
            },
            state: self.state.clone(),
            owner: self.history_list.read(cx).delegate().owner.clone(),
        }
    }
}

#[derive(IntoElement)]
struct ToolRecordButton {
    target: Target,
    state: Entity<ConversationState>,
    owner: WeakEntity<HomeView>,
}
impl RenderOnce for ToolRecordButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = format!("tool-record-{}-{}", self.target.key, self.target.tool);
        let focus = window
            .use_keyed_state(format!("{id}-focus"), cx, |_, cx| {
                cx.focus_handle().tab_stop(true)
            })
            .read(cx)
            .clone();
        Button::new(id)
            .track_focus(&focus)
            .ghost()
            .small()
            .label(t(cx, "tool-detail-view-record"))
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                let target = &self.target;
                let Ok(Some(fallback)) = self.owner.read_with(cx, |home, _| {
                    (home.shown_key.as_ref() == Some(&target.key)
                        && home
                            .views
                            .get(&target.key)
                            .is_some_and(|view| view.preview == target.preview))
                    .then(|| home.messages_focus.clone())
                }) else {
                    return;
                };
                let Some(tool) = find_tool(self.state.read(cx), target) else {
                    return;
                };
                let title = tool.name.clone();
                let view = cx
                    .new(|cx| DetailsView::for_tool(&self.state, target.clone(), tool, window, cx));
                // Kit buttons do not focus on a mouse press. Give Root the
                // same return target for a mouse click and keyboard activation.
                focus.focus(window, cx);
                let fallback = fallback.downgrade();
                window.open_dialog(cx, move |dialog, window, _| {
                    let fallback = fallback.clone();
                    dialog
                        .title(title.clone())
                        .width(
                            (window.rem_size() * 48.)
                                .min(window.viewport_size().width - window.rem_size() * 2.),
                        )
                        .on_ok(|_, _, _| false)
                        .on_close(move |_, window, _| {
                            let fallback = fallback.clone();
                            window.on_next_frame(move |window, cx| {
                                if !window.has_active_dialog(cx)
                                    && let Some(fallback) = fallback.upgrade()
                                    && !fallback.contains_focused(window, cx)
                                {
                                    fallback.focus(window, cx);
                                }
                            });
                        })
                        .content({
                            let view = view.clone();
                            move |content, _, _| content.min_h_0().child(view.clone())
                        })
                });
            })
    }
}

fn find_tool(state: &ConversationState, target: &Target) -> Option<Tool> {
    let session = state.sessions().get(&target.key)?;
    ToolProjection::default()
        .sync(session, target.preview.as_deref())
        .shared_tool(&target.tool)
        .map(|tool| tool.as_ref().clone())
}

impl DetailsView {
    fn for_tool(
        state: &Entity<ConversationState>,
        target: Target,
        tool: Tool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut view = Self::empty();
        view.tool_revision = state
            .read(cx)
            .sessions()
            .get(&target.key)
            .map(|session| session.tool_projection_revision());
        if let Some(session) = state.read(cx).sessions().get(&target.key) {
            view.tool_source = view
                .projection
                .sync(session, target.preview.as_deref())
                .shared_tool(&target.tool)
                .cloned();
        }
        view.follow = tool.status == ToolStatus::Running;
        view.set_tool(tool, window, cx);
        view._subscription = Some(cx.subscribe_in(
            state,
            window,
            move |this, state, event: &ConversationEvent, window, cx| {
                let ConversationEvent::Changed(changes) = event else {
                    return;
                };
                if !changes.bodies.contains(&target.key)
                    && !changes.sessions.contains_key(&target.key)
                {
                    return;
                }
                let state = state.read(cx);
                let Some(session) = state.sessions().get(&target.key) else {
                    return;
                };
                let revision = Some(session.tool_projection_revision());
                let tool = this
                    .projection
                    .sync(session, target.preview.as_deref())
                    .shared_tool(&target.tool)
                    .cloned();
                if revision == this.tool_revision {
                    return;
                }
                this.tool_revision = revision;
                if let Some(tool) = tool {
                    if this
                        .tool_source
                        .as_ref()
                        .is_some_and(|old| Rc::ptr_eq(old, &tool))
                    {
                        return;
                    }
                    this.tool_source = Some(tool.clone());
                    this.set_tool(tool.as_ref().clone(), window, cx);
                }
            },
        ));
        view
    }
    fn empty() -> Self {
        Self {
            tool: None,
            metadata: vec![],
            sections: vec![],
            text: BTreeMap::new(),
            diffs: BTreeMap::new(),
            tool_revision: None,
            projection: ToolProjection::default(),
            tool_source: None,
            scroll: ScrollHandle::new(),
            follow: false,
            nested_expanded: false,
            _subscription: None,
        }
    }
    fn set_tool(&mut self, tool: Tool, window: &mut Window, cx: &mut Context<Self>) {
        if self.tool.as_ref() == Some(&tool) {
            return;
        }
        let document = tool_details::document(&tool);
        self.metadata = document.metadata;
        self.sections = document.sections;
        self.tool = Some(tool);
        self.sync_text(window, cx);
        cx.notify();
    }
    fn sync_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut keep = HashSet::new();
        let mut keep_diffs = HashSet::new();
        for section in &self.sections {
            // Pi content blocks have ordered positions rather than individual IDs.
            for (index, part) in section.parts.iter().enumerate() {
                let Detail::Code { language, text } = part else {
                    continue;
                };
                let id = format!("{}-{index}", section.id);
                if language == "diff" {
                    keep_diffs.insert(id.clone());
                    if self
                        .diffs
                        .get(&id)
                        .is_none_or(|block| !block.matches_patch(text))
                    {
                        self.diffs.insert(id, DiffBlock::patch(text, cx));
                    }
                    continue;
                }
                keep.insert(id.clone());
                let source = if section.id == "summary" {
                    text.clone()
                } else {
                    code_source(language, text)
                };
                if let Some(block) = self.text.get_mut(&id) {
                    block.replacement_pending = false;
                    if source != block.source {
                        let delta = source.strip_prefix(&block.source);
                        if delta.is_none() && has_selection(block.view.read(cx)) {
                            block.replacement_pending = true;
                            continue;
                        }
                        block.view.update(cx, |view, cx| {
                            if let Some(delta) = delta {
                                view.push_str(delta, cx);
                            } else {
                                view.set_text(&source, cx);
                            }
                        });
                        block.source = source;
                    }
                } else {
                    let view = cx.new(|cx| TextViewState::markdown(&source, cx));
                    let subscription = cx.observe_in(&view, window, |this, changed, window, cx| {
                        if this
                            .text
                            .values()
                            .any(|block| block.replacement_pending && block.view == changed)
                            && !has_selection(changed.read(cx))
                        {
                            this.sync_text(window, cx);
                        }
                        if this.follow && !TextSelection::has_selection(window, cx) {
                            this.scroll.scroll_to_bottom();
                        }
                        cx.notify();
                    });
                    self.text.insert(
                        id,
                        TextBlock {
                            source,
                            view,
                            replacement_pending: false,
                            _subscription: subscription,
                        },
                    );
                }
            }
        }
        self.text.retain(|id, _| keep.contains(id));
        self.diffs.retain(|id, _| keep_diffs.contains(id));
    }
    fn render_nested(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        use fluent_bundle::FluentArgs;
        use gpui_kit::base::TestSupportExt as _;
        use gupi_settings::i18n::t_with_args;
        let nested = &self.tool.as_ref()?.nested;
        if nested.calls.is_empty() && nested.complete != Some(false) {
            return None;
        }
        let start = if self.nested_expanded {
            0
        } else {
            nested.calls.len().saturating_sub(8)
        };
        let mut section = v_flex().min_w_0().flex_none().gap_2().child(
            h_flex()
                .justify_between()
                .gap_2()
                .child(div().font_semibold().child(t(cx, "tool-nested-calls")))
                .when(nested.calls.len() > 8, |header| {
                    header.child(
                        Button::new("nested-calls-toggle")
                            .debug_selector(|| "nested-calls-toggle".into())
                            .ghost()
                            .small()
                            .icon(if self.nested_expanded {
                                IconName::ChevronDown
                            } else {
                                IconName::ChevronRight
                            })
                            .label(t(
                                cx,
                                if self.nested_expanded {
                                    "tool-nested-recent"
                                } else {
                                    "tool-nested-show-all"
                                },
                            ))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.nested_expanded = !this.nested_expanded;
                                cx.notify();
                            })),
                    )
                }),
        );
        if nested.complete == Some(false) {
            section = section.child(
                div()
                    .text_sm()
                    .text_color(cx.theme().muted_foreground)
                    .child(t(cx, "tool-nested-incomplete")),
            );
        }
        let failures = nested
            .calls
            .iter()
            .filter(|call| call.status == ToolStatus::Failed)
            .count();
        if failures > 0 {
            let mut args = FluentArgs::new();
            args.set("count", failures as u64);
            section = section.child(div().text_sm().text_color(cx.theme().danger).child({
                let label = div().id("nested-failed-count").child(t_with_args(
                    cx,
                    "tool-preview-nested-failed",
                    &args,
                ));
                #[cfg(test)]
                let label = label.test_support();
                label
            }));
        }
        for call in &nested.calls[start..] {
            let mut args = FluentArgs::new();
            args.set("name", call.name.clone());
            args.set(
                "state",
                match call.status {
                    ToolStatus::Running => "running",
                    ToolStatus::Complete => "complete",
                    ToolStatus::Failed => "failed",
                    ToolStatus::Unfinished => "unfinished",
                },
            );
            let selector = format!("nested-call-{}", call.id);
            let mut row = v_flex()
                .id(SharedString::from(selector.clone()))
                .test_support()
                .debug_selector(move || selector.clone())
                .min_w_0()
                .flex_none()
                .gap_1()
                .text_sm()
                .child(
                    h_flex()
                        .gap_2()
                        .flex_wrap()
                        .child(
                            div()
                                .when(call.status == ToolStatus::Failed, |label| {
                                    label.text_color(cx.theme().danger)
                                })
                                .child(t_with_args(cx, "conversation-tool-action-other", &args)),
                        )
                        .when_some(call.duration_ms, |header, duration| {
                            let mut args = FluentArgs::new();
                            args.set("milliseconds", duration.to_string());
                            header.child(
                                div()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(t_with_args(cx, "tool-nested-duration", &args)),
                            )
                        }),
                );
            if let Some(args) = &call.args {
                row = row.child(SelectableText::new(
                    SharedString::from(format!("nested-args-{}", call.id)),
                    serde_json::to_string_pretty(args).unwrap_or_default(),
                ));
            } else if call.arguments_omitted {
                row = row.child(
                    div()
                        .text_color(cx.theme().muted_foreground)
                        .child(t(cx, "tool-nested-arguments-omitted")),
                );
            }
            if let Some(error) = &call.error {
                row = row.child(
                    div()
                        .text_color(cx.theme().danger)
                        .child(SelectableText::new(
                            SharedString::from(format!("nested-error-{}", call.id)),
                            error.clone(),
                        )),
                );
            }
            section = section.child(row);
        }
        Some(section.into_any_element())
    }
    fn update_follow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.follow = self.tool.is_some()
            && (self.scroll.max_offset().y + self.scroll.offset().y).abs() <= px(1.)
            && !TextSelection::has_selection(window, cx);
    }
}
impl Render for DetailsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut body = v_flex().min_w_0().gap_4();
        if let Some(tool) = &self.tool {
            body = body.child(
                div()
                    .text_sm()
                    .text_color(if tool.status == ToolStatus::Failed {
                        cx.theme().danger
                    } else {
                        cx.theme().muted_foreground
                    })
                    .child(tool_action(tool, cx)),
            );
        }
        for detail in &self.metadata {
            let (field, text) = match detail {
                Detail::Path(value) => ("path", value.clone()),
                Detail::Query(value) => ("query", value.clone()),
                Detail::Field(label, value) => (*label, format!("{} {value}", t(cx, label))),
                _ => unreachable!(),
            };
            body = body.child(div().min_w_0().text_sm().whitespace_normal().child(
                SelectableText::new(SharedString::from(format!("detail-metadata-{field}")), text),
            ));
        }
        if let Some(nested) = self.render_nested(cx) {
            body = body.child(nested);
        }
        for section in &self.sections {
            let mut content = v_flex().min_w_0().flex_none().gap_2();
            for (index, part) in section.parts.iter().enumerate() {
                content = match part {
                    Detail::Code { language, .. } if language == "diff" => {
                        content.child(self.diffs[&format!("{}-{index}", section.id)].render())
                    }
                    Detail::Code { .. } => content.child(
                        TextView::new(&self.text[&format!("{}-{index}", section.id)].view)
                            .image_source(|uri| gupi_resources::links::markdown_image(uri, None))
                            .when(section.id != "summary", |view| {
                                view.style(embedded_code_style(true))
                                    .code_block_actions(|_, _, _| div())
                            })
                            .selectable(true),
                    ),
                    Detail::Image(source) => content.child(super::images::ToolImage {
                        id: format!("detail-image-{}-{index}", section.id),
                        source: source.clone(),
                    }),
                    Detail::Notice(label) => content.child(
                        div()
                            .text_sm()
                            .text_color(cx.theme().muted_foreground)
                            .child(t(cx, label)),
                    ),
                    Detail::Status(label, value) => {
                        content.child(div().text_sm().child(match value {
                            Some(value) => format!("{} {value}", t(cx, label)),
                            None => t(cx, label),
                        }))
                    }
                    _ => unreachable!(),
                };
            }
            if section.id == "summary" {
                body = body.child(content);
                continue;
            }
            let id = format!("detail-{}-{}", cx.entity_id().as_u64(), section.id);
            let copy = section.copy_text();
            let mut header =
                CodeBlockHeader::new().child(CodeBlockTitle::new(t(cx, section.label)));
            if !copy.is_empty() {
                let label = match section.label {
                    "tool-detail-command" => "tool-detail-copy-command",
                    "tool-detail-output"
                        if section
                            .parts
                            .iter()
                            .all(|part| matches!(part, Detail::Code { .. })) =>
                    {
                        "tool-detail-copy-output"
                    }
                    _ => "tool-detail-copy-section",
                };
                header = header.child(CodeBlockActions::new().child(record_copy_button(
                    format!("detail-{}-copy-{}", cx.entity_id().as_u64(), section.id),
                    copy,
                    t(cx, label),
                    cx,
                )));
            }
            let has_diagnostic = section.id == "output"
                && self
                    .tool
                    .as_ref()
                    .is_some_and(|tool| tool.status == ToolStatus::Failed);
            body = body.child(
                CodeBlock::new(id)
                    .size(CodeBlockSize::Sm)
                    .variant(if has_diagnostic {
                        CodeBlockVariant::Destructive
                    } else {
                        CodeBlockVariant::Default
                    })
                    .child(header)
                    .custom_child(content.px_3()),
            );
        }
        body.id("message-details-body")
            .debug_selector(|| "message-details-body".into())
            .max_h((window.rem_size() * 32.).min(window.viewport_size().height * 0.65))
            .relative()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .vertical_scrollbar(&self.scroll)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, _| this.follow = false),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|_, _, window, cx| {
                    cx.defer_in(window, |this, window, cx| this.update_follow(window, cx))
                }),
            )
            .on_scroll(cx.listener(|_, _, window, cx| {
                cx.defer_in(window, |this, window, cx| this.update_follow(window, cx))
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::DetailsView;
    use super::Target;
    use super::code_source;
    use super::find_tool;
    use gpui_kit::AppContext;
    use gpui_kit::TestAppContext;
    use gpui_kit::component::Root;
    use gupi_conversation::conversation::Changes;
    use gupi_conversation::conversation::ConversationEvent;
    use gupi_conversation::conversation::ConversationState;
    use gupi_conversation::conversation::Session;
    use gupi_conversation::conversation::ToolActivity;
    use gupi_conversation::conversation::ToolExecution;
    use serde_json::json;

    #[gpui_kit::test]
    fn cumulative_code_output_appends_and_keeps_literal_fences(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let mut source = code_source("text", "first");
        let view = cx.new(|cx| super::TextViewState::markdown(&source, cx));
        cx.run_until_parked();
        for payload in [
            "first\nsecond",
            "first\nsecond\n",
            "first\nsecond\n```rust\nlet a = 1;\n```",
        ] {
            let next = code_source("text", payload);
            if !payload.contains('`') {
                assert!(next.starts_with(&source), "ordinary output must append");
            } else {
                assert!(
                    !next.starts_with(&source),
                    "a longer delimiter needs replacement"
                );
            }
            view.update(cx, |view, cx| {
                if let Some(delta) = next.strip_prefix(&source) {
                    view.push_str(delta, cx);
                } else {
                    view.set_text(&next, cx);
                }
            });
            source = next;
            cx.run_until_parked();
            view.update(cx, |view, cx| {
                view.select_all(cx);
                // Markdown's rendered code selection terminates the last line.
                let expected = if payload.ends_with('\n') {
                    payload.to_owned()
                } else {
                    format!("{payload}\n")
                };
                assert_eq!(view.selected_text(), expected);
                view.clear_selection(cx);
            });
        }
        assert!(!code_source("rust", "first").starts_with(&code_source("text", "first")));
        assert!(!code_source("text", "replacement").starts_with(&source));
    }

    fn session(output: &str) -> Session {
        let mut session = Session::from_rpc_messages(&[
            json!({"type":"message_end", "message":{"role":"user", "timestamp":1, "content":"test"}}),
            json!({"type":"message_end", "message":{"role":"assistant", "timestamp":2, "stopReason":"toolUse", "content":[{"type":"toolCall", "id":"call", "name":"bash", "arguments":{"command":"printf hello"}}]}}),
        ]);
        session
            .tools_for_test()
            .push(std::sync::Arc::new(ToolActivity::new(
                "call".into(),
                "bash".into(),
                json!({"command":"printf hello"}),
                ToolExecution::Running(json!({"content":[{"type":"text", "text":output}]})),
            )));
        session
    }
    fn target() -> Target {
        Target {
            key: "source".into(),
            tool: "tool-call".into(),
            preview: None,
        }
    }
    #[gpui_kit::test]
    fn nested_parent_details_default_to_eight_and_expand_recorded_calls(cx: &mut TestAppContext) {
        use gpui_kit::test::TestWindowExt as _;
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::host::install_headless(cx);
            gupi_settings::i18n::apply(Default::default(), cx);
            gupi_pi_runtime::init(cx);
        });
        let state = cx.new(|cx| ConversationState::new("unused-pi".into(), cx));
        state.update(cx, |state, _| {
            let mut session = session("first");
            session.receive_message_for_test(
                "message_end",
                &json!({"message":{
                    "role":"toolResult", "toolCallId":"call", "toolName":"bash", "timestamp":3,
                    "isError":false, "content":"parent result", "nestedCalls":{
                        "complete":false, "calls":(0..10).map(|index|json!({
                            "id":format!("recorded-{index}"),"name":format!("nested_{index}"),
                            "status":if index == 0 { "error" } else { "ok" },
                            "argumentsBytes":9000
                        })).collect::<Vec<_>>()
                    }
                }}),
            );
            state.sessions_for_test().insert("source".into(), session);
        });
        let mut reader = None;
        let (_, visual) = cx.add_window_view(|window, cx| {
            let tool = find_tool(state.read(cx), &target()).unwrap();
            let view = cx.new(|cx| DetailsView::for_tool(&state, target(), tool, window, cx));
            reader = Some(view.clone());
            Root::new(view, window, cx)
        });
        let reader = reader.unwrap();
        visual.run_until_parked();
        visual.update(|window, cx| {
            window.render_frame(cx);
            assert!(window.try_find("nested-call-recorded-0").is_none());
            assert!(window.try_find("nested-call-recorded-1").is_none());
            assert!(window.try_find("nested-failed-count").is_some());
            for index in 2..10 {
                assert!(
                    window
                        .try_find(format!("nested-call-recorded-{index}"))
                        .is_some()
                );
            }
            window.click("nested-calls-toggle", cx);
        });
        visual.run_until_parked();
        visual.update(|window, cx| {
            window.render_frame(cx);
            assert!(window.try_find("nested-call-recorded-0").is_some());
            assert!(reader.read(cx).nested_expanded);
            window.click("nested-calls-toggle", cx);
        });
        visual.run_until_parked();
        visual.update(|window, cx| {
            window.render_frame(cx);
            assert!(window.try_find("nested-call-recorded-0").is_none());
            assert!(!reader.read(cx).nested_expanded);
        });
    }

    #[gpui_kit::test]
    fn record_dialog_copies_mixed_text_and_restores_reading_focus(cx: &mut TestAppContext) {
        use gpui_kit::component::WindowExt as _;
        use gpui_kit::test::TestWindowExt as _;
        use gpui_kit::{ElementId, px, size};
        use std::cell::RefCell;
        use std::rc::Rc;
        use std::time::Duration;

        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::host::install_headless(cx);
            app_theme::init(cx);
            gupi_settings::theme::init(cx);
            gupi_settings::i18n::apply(Default::default(), cx);
            gpui_tokio::init(cx);
            gupi_pi_runtime::init(cx);
            cx.set_global(gupi_settings::layout::LayoutState::default());
        });
        let state = cx.new(|cx| ConversationState::temporary("unused".into(), cx));
        state.update(cx, |state, _| {
            let mut session = session("first");
            session.receive_message_for_test(
                "message_end",
                &json!({"message":{
                    "role":"toolResult", "toolCallId":"call", "toolName":"bash", "timestamp":3,
                    "isError":true, "details":{"linesTruncated":true},
                    "content":[
                        {"type":"text", "text":"first  "},
                        {"type":"image", "mimeType":"image/png", "data":"invalid for this fixture"},
                        {"type":"text", "text":"  second\n"}
                    ]
                }}),
            );
            state.sessions_for_test().insert("source".into(), session);
            *state.selected_for_test() = Some("source".into());
        });
        let current_reader = Rc::new(RefCell::new(None));
        let _observer = cx.update(|cx| {
            let current_reader = current_reader.clone();
            cx.observe_new::<DetailsView>(move |_, _, cx| {
                current_reader.borrow_mut().replace(cx.entity().downgrade());
            })
        });
        let mut home = None;
        let (_, visual) = cx.add_window_view(|window, cx| {
            let view = cx.new(|cx| super::HomeView::with_state(state, window, cx));
            home = Some(view.clone());
            Root::new(view, window, cx)
        });
        let home = home.unwrap();
        visual.simulate_resize(size(px(900.), px(800.)));
        visual.run_until_parked();
        let trigger = (ElementId::from("source-tool-preview-tool-call"), "trigger");
        let record_button = "tool-record-source-tool-call";
        visual.update(|window, cx| {
            window.render_frame(cx);
            window.click(trigger, cx);
        });
        visual.run_until_parked();
        visual.executor().advance_clock(Duration::from_millis(300));
        visual.update(|window, cx| {
            window.render_frame(cx);
            assert!(current_reader.borrow().is_none());
            window.click(record_button, cx);
        });
        visual.run_until_parked();
        visual.executor().advance_clock(Duration::from_millis(300));
        visual.update(|window, cx| {
            window.render_frame(cx);
            let reader = current_reader.borrow().as_ref().unwrap().upgrade().unwrap();
            let output = &reader.read(cx).sections[1];
            assert!(matches!(
                output.parts.as_slice(),
                [
                    super::Detail::Notice(_),
                    super::Detail::Code { .. },
                    super::Detail::Image(_),
                    super::Detail::Code { .. },
                    super::Detail::Status(..),
                ]
            ));
            window.click(
                format!("detail-{}-copy-output", reader.entity_id().as_u64()),
                cx,
            );
            assert_eq!(
                cx.read_from_clipboard()
                    .and_then(|item| item.text())
                    .as_deref(),
                Some("first  \n  second\n"),
            );
        });
        visual.simulate_keystrokes("escape");
        visual.run_until_parked();
        visual.executor().advance_clock(Duration::from_millis(300));
        visual.update(|window, cx| {
            window.render_frame(cx);
            assert!(!window.has_active_dialog(cx));
            assert_eq!(window.find(record_button).focused(), Some(true));
            window.click(record_button, cx);
        });
        visual.run_until_parked();
        home.update(visual, |home, cx| {
            let row = home.views["source"]
                .tools
                .owner("tool-call")
                .unwrap()
                .to_owned();
            home.set_process_open("source", &row, "tool-preview-tool-call", false, false, cx);
        });
        visual.run_until_parked();
        visual.executor().advance_clock(Duration::from_millis(300));
        visual.update(|window, cx| window.render_frame(cx));
        visual.simulate_keystrokes("escape");
        visual.run_until_parked();
        visual.executor().advance_clock(Duration::from_millis(300));
        visual.update(|window, cx| {
            window.render_frame(cx);
            assert!(home.read(cx).messages_focus.is_focused(window));
        });
    }

    #[gpui_kit::test]
    fn tool_reader_updates_only_its_source_and_survives_message_identity_changes(
        cx: &mut TestAppContext,
    ) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::host::install_headless(cx);
            gupi_settings::i18n::apply(Default::default(), cx);
            gupi_pi_runtime::init(cx);
        });
        let state = cx.new(|cx| ConversationState::new("unused-pi".into(), cx));
        state.update(cx, |state, _| {
            state
                .sessions_for_test()
                .insert("source".into(), session("first"));
        });
        let mut reader = None;
        let (_, visual) = cx.add_window_view(|window, cx| {
            let tool = find_tool(state.read(cx), &target()).unwrap();
            let view = cx.new(|cx| DetailsView::for_tool(&state, target(), tool, window, cx));
            reader = Some(view.clone());
            Root::new(view, window, cx)
        });
        let reader = reader.unwrap();
        visual.run_until_parked();
        let text = visual.update(|_, cx| reader.read(cx).text["output-0"].view.clone());
        state.update(visual, |state, cx| {
            let mut next = session("first\nsecond");
            // Reconciliation can replace live message IDs with persisted entry IDs.
            for message in next.live_for_test() {
                message.id = format!("entry-{}", message.id);
            }
            state.sessions_for_test().insert("source".into(), next);
            cx.emit(ConversationEvent::Changed({
                let mut record = Changes::default();
                record.bodies = ["other".into()].into();
                record
            }));
        });
        visual.run_until_parked();
        visual.update(|_, cx| assert_eq!(reader.read(cx).sections[1].copy_text(), "first"));
        state.update(visual, |_, cx| {
            cx.emit(ConversationEvent::Changed({
                let mut record = Changes::default();
                record.bodies = ["source".into()].into();
                record
            }))
        });
        visual.run_until_parked();
        visual.update(|_, cx| {
            let reader = reader.read(cx);
            assert_eq!(reader.sections[1].copy_text(), "first\nsecond");
            assert_eq!(reader.text["output-0"].view, text);
            assert!(!state.read(cx).sessions()["source"].has_instance());
        });
        visual.update(|window, cx| {
            window.draw(cx).clear(cx);
            text.update(cx, |text, cx| text.select_all(cx));
            reader.update(cx, |reader, cx| {
                reader.update_follow(window, cx);
                assert!(!reader.follow, "selecting output must pause following");
            });
        });
        state.update(visual, |state, cx| {
            let session = state.sessions_for_test().get_mut("source").unwrap();
            let replacement = session.tools_for_test();
            replacement[0] = std::sync::Arc::new(ToolActivity::new(
                "call".into(),
                "bash".into(),
                json!({"command":"printf hello"}),
                ToolExecution::Running(json!({"content":[{"type":"text","text":"replacement"}]})),
            ));
            let mut changes = Changes::default();
            changes.bodies = ["source".into()].into();
            cx.emit(ConversationEvent::Changed(changes));
        });
        visual.run_until_parked();
        visual.update(|_, cx| {
            // Selection and whole-section copy deliberately refer to different
            // snapshots until the reader clears the selection.
            assert_eq!(text.read(cx).selected_text(), "first\nsecond\n");
            assert_eq!(reader.read(cx).sections[1].copy_text(), "replacement");
            text.update(cx, |text, cx| text.clear_selection(cx));
        });
        visual.run_until_parked();
        visual.update(|_, cx| {
            assert_eq!(reader.read(cx).text["output-0"].view, text);
            assert!(
                text.read(cx)
                    .rendered_text()
                    .as_str()
                    .starts_with("replacement")
            );
        });
        let weak = reader.downgrade();
        visual.update(|window, _| window.remove_window());
        drop(reader);
        visual.run_until_parked();
        assert!(weak.upgrade().is_none());
    }
}
