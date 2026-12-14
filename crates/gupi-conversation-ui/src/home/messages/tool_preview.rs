use super::activity::Tool;
use super::presentation::code_fence;
use super::tool_details::{self, Detail, Direction, Excerpt, PreviewSection};
use super::*;
use crate::components::code_block::{
    CodeBlock, CodeBlockActions, CodeBlockContent, CodeBlockCopyButton, CodeBlockHeader,
    CodeBlockSize, CodeBlockTitle, CodeBlockVariant,
};
use fluent_bundle::FluentArgs;
use gpui_kit::component::notification::Notification;
use gpui_kit::component::text::{TextView, TextViewState, TextViewStyle};
use gupi_conversation::tool_presentation::ToolKind;
use gupi_settings::i18n::t_with_args;

impl HomeView {
    pub(super) fn render_tool_preview(
        &self,
        key: &str,
        tool: &Tool,
        title_fits: bool,
        cx: &App,
    ) -> AnyElement {
        let document = tool_details::document(tool);
        let preview = tool_details::preview(tool, &document, title_fits);
        let failed_nested = tool
            .nested
            .calls
            .iter()
            .filter(|call| call.status == ToolStatus::Failed)
            .count();
        let primary = preview.input.filter(|input| input.text.is_some());
        let recovered_title = preview.recovers_title_input;
        let preview_input = primary.filter(|_| !recovered_title);
        let primary_copy = primary
            .filter(|_| recovered_title)
            .and_then(|input| copy_section(key, tool, input, cx));
        let mut needs_record = preview.needs_record || (recovered_title && primary.is_some());
        let mut metadata_omitted = false;
        // The metadata and the primary input share one preview budget.
        let metadata = if preview_input.is_some() {
            needs_record |= !preview.metadata.is_empty();
            None
        } else {
            let pieces = preview
                .metadata
                .iter()
                .filter_map(|part| {
                    let (label, value) = metadata_value(part, cx)?;
                    let excerpt = Excerpt::input(value);
                    metadata_omitted |= excerpt.omitted;
                    Some(format!("{label}{}", excerpt.text))
                })
                .collect::<Vec<_>>();
            (!pieces.is_empty()).then(|| pieces.join(" · "))
        };
        let metadata = metadata.as_deref().map(Excerpt::input);
        metadata_omitted |= metadata.is_some_and(|text| text.omitted);
        needs_record |= metadata_omitted;
        let notices = preview
            .notices
            .iter()
            .filter_map(|part| match part {
                Detail::Notice(label) | Detail::Status(label, None) => Some(t(cx, label)),
                Detail::Status(label, Some(text)) => {
                    let excerpt = Excerpt::input(text);
                    needs_record |= excerpt.omitted;
                    Some(if excerpt.omitted {
                        format!(
                            "{} {} · {}",
                            t(cx, label),
                            excerpt.text.trim_end_matches(['\r', '\n']),
                            t(cx, "tool-preview-first-fragment")
                        )
                    } else {
                        format!("{} {}", t(cx, label), excerpt.text)
                    })
                }
                _ => None,
            })
            .collect::<Vec<_>>();

        let has_summary = metadata.is_some()
            || !notices.is_empty()
            || preview.patch
            || preview.image_count != 0
            || !tool.nested.calls.is_empty()
            || tool.nested.complete == Some(false);
        let command = preview
            .input
            .filter(|input| input.text.is_none())
            .and_then(|input| copy_section(key, tool, input, cx));

        v_flex()
            .w_full()
            .min_w_0()
            .gap_2()
            .when(has_summary, |body| {
                body.child(
                    v_flex()
                        .gap_1()
                        .min_w_0()
                        .text_sm()
                        .whitespace_normal()
                        .when_some(metadata, |summary, text| {
                            let text = text.text.trim_end_matches(['\r', '\n']);
                            summary.child(if metadata_omitted {
                                format!("{text} · {}", t(cx, "tool-preview-first-fragment"))
                            } else {
                                text.to_owned()
                            })
                        })
                        .children(notices)
                        .when(preview.patch, |summary| {
                            summary.child(t(cx, "tool-preview-patch"))
                        })
                        .when(preview.image_count > 0, |summary| {
                            summary.child(count(cx, "tool-preview-images", preview.image_count))
                        })
                        .when(!tool.nested.calls.is_empty(), |summary| {
                            summary.child(count(cx, "tool-preview-nested", tool.nested.calls.len()))
                        })
                        .when(failed_nested > 0, |summary| {
                            summary.child(div().text_color(cx.theme().danger).child(count(
                                cx,
                                "tool-preview-nested-failed",
                                failed_nested,
                            )))
                        })
                        .when(tool.nested.complete == Some(false), |summary| {
                            summary.child(t(cx, "tool-nested-incomplete"))
                        }),
                )
            })
            .when_some(preview_input, |body, input| {
                body.child(render_section(key, tool, input, None, cx))
            })
            .when_some(preview.output, |body, output| {
                body.child(render_section(key, tool, output, command, cx))
            })
            .when(needs_record, |body| {
                body.child(
                    h_flex()
                        .gap_2()
                        .children(primary_copy)
                        .child(self.tool_record_button(key, tool, cx)),
                )
            })
            .into_any_element()
    }
}

fn metadata_value<'a>(part: &'a Detail, cx: &App) -> Option<(String, &'a str)> {
    match part {
        Detail::Path(value) | Detail::Query(value) => Some((String::new(), value)),
        Detail::Field(label, value) => Some((format!("{} ", t(cx, label)), value)),
        _ => None,
    }
}

pub(super) fn count(cx: &App, label: &str, n: usize) -> String {
    let mut args = FluentArgs::new();
    args.set("count", n as u64);
    t_with_args(cx, label, &args)
}

fn omission_label(excerpt: Excerpt<'_>, cx: &App) -> String {
    if excerpt.whole_lines {
        let mut args = FluentArgs::new();
        args.set("shown", excerpt.text.split_inclusive('\n').count() as u64);
        args.set("total", excerpt.total_lines as u64);
        t_with_args(
            cx,
            match excerpt.direction {
                Direction::Start => "tool-preview-first-lines",
                Direction::End => "tool-preview-last-lines",
            },
            &args,
        )
    } else {
        t(
            cx,
            match excerpt.direction {
                Direction::Start => "tool-preview-first-fragment",
                Direction::End => "tool-preview-last-fragment",
            },
        )
    }
}

fn copy_section(
    key: &str,
    tool: &Tool,
    preview: PreviewSection<'_>,
    cx: &App,
) -> Option<CodeBlockCopyButton> {
    let copy_key = match (preview.section.id, tool.kind()) {
        ("input", ToolKind::Shell) => "tool-detail-copy-command",
        ("output", ToolKind::Shell)
            if preview.text.is_some_and(|text| !text.omitted)
                && preview
                    .section
                    .parts
                    .iter()
                    .filter(|part| matches!(part, Detail::Code { .. }))
                    .count()
                    == 1 =>
        {
            "tool-detail-copy-output"
        }
        _ => "tool-detail-copy-section",
    };
    let text = preview.section.copy_text();
    (!text.trim().is_empty()).then(|| {
        CodeBlockCopyButton::new(
            format!("tool-preview-{key}-{}-{}-copy", tool.id, preview.section.id),
            text,
        )
        .labels(t(cx, copy_key), t(cx, "conversation-copied"))
        .on_copy_failed(|window, cx| {
            window.push_notification(Notification::error(t(cx, "conversation-copy-failed")), cx);
        })
    })
}

fn render_section(
    key: &str,
    tool: &Tool,
    preview: PreviewSection<'_>,
    extra_copy: Option<CodeBlockCopyButton>,
    cx: &App,
) -> impl IntoElement {
    let section = preview.section;
    let id = format!("tool-preview-{key}-{}-{}", tool.id, section.id);
    let label = t(cx, section.label);
    let copy = copy_section(key, tool, preview, cx);
    let Some(text) = preview.text else {
        return div().into_any_element();
    };
    let language = section
        .parts
        .iter()
        .find_map(|part| match part {
            Detail::Code { language, text } if !text.trim().is_empty() => Some(language.as_str()),
            _ => None,
        })
        .unwrap_or_default();
    let failed = section.id == "output" && tool.status == ToolStatus::Failed;
    let block = CodeBlock::new(id.clone())
        .size(CodeBlockSize::Sm)
        .variant(if failed {
            CodeBlockVariant::Destructive
        } else {
            CodeBlockVariant::Default
        })
        .child(
            CodeBlockHeader::new()
                .child(CodeBlockTitle::new(label.clone()))
                .when(copy.is_some() || extra_copy.is_some(), |header| {
                    header.child(CodeBlockActions::new().children(extra_copy).children(copy))
                }),
        );
    v_flex()
        .w_full()
        .min_w_0()
        .gap_1()
        .child(PreviewCode {
            id,
            label,
            language: language.to_owned(),
            text: text.text.to_owned(),
            block,
            streaming: section.id == "output" && tool.status == ToolStatus::Running,
        })
        .when(text.omitted, |body| {
            body.child(
                div()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(omission_label(text, cx)),
            )
        })
        .into_any_element()
}

#[derive(IntoElement)]
struct PreviewCode {
    id: String,
    label: String,
    language: String,
    text: String,
    block: CodeBlock,
    streaming: bool,
}

impl RenderOnce for PreviewCode {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let streaming = window.use_keyed_state(
            (ElementId::from(self.id.clone()), "streaming"),
            cx,
            |_, _| self.streaming,
        );
        if self.streaming && !*streaming.read(cx) {
            streaming.update(cx, |value, _| *value = true);
        }
        if *streaming.read(cx) {
            self.block.custom_child(PreviewText {
                id: self.id,
                source: format!("{}{}\n{}", code_fence(&self.text), self.language, self.text),
            })
        } else {
            self.block.child(
                CodeBlockContent::text(self.text)
                    .id(format!("{}-body", self.id))
                    .wrap(true)
                    .aria_label(self.label),
            )
        }
    }
}

struct TextSnapshot {
    source: String,
    view: Entity<TextViewState>,
}

#[derive(IntoElement)]
struct PreviewText {
    id: String,
    source: String,
}

impl RenderOnce for PreviewText {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let snapshot = window.use_keyed_state((ElementId::from(self.id), "text"), cx, |_, cx| {
            let view = cx.new(|cx| TextViewState::markdown(&self.source, cx));
            cx.observe(&view, |_, _, cx| cx.notify()).detach();
            TextSnapshot {
                source: self.source.clone(),
                view,
            }
        });
        let view = snapshot.update(cx, |snapshot, cx| {
            if self.source != snapshot.source {
                let current = snapshot.view.read(cx);
                let appended = self.source.strip_prefix(&snapshot.source);
                let can_update = !current.is_selecting()
                    && (appended.is_some() || current.selected_text().is_empty());
                if can_update {
                    snapshot.view.update(cx, |view, cx| match appended {
                        Some(tail) => view.push_str(tail, cx),
                        None => view.set_text(&self.source, cx),
                    });
                    snapshot.source = self.source;
                }
            }
            snapshot.view.clone()
        });
        // Keep the block at natural height. The activity group owns vertical scrolling.
        let mut style = StyleRefinement::default()
            .bg(cx.theme().transparent)
            .border_0()
            .p_0()
            .whitespace_normal();
        style.overflow.x = Some(Overflow::Visible);
        style.overflow.y = Some(Overflow::Visible);
        div().w_full().min_w_0().px_3().pt_1().pb_3().child(
            TextView::new(&view)
                .style(TextViewStyle::default().code_block(style))
                .w_full()
                .min_w_0()
                .selectable(true),
        )
    }
}

#[cfg(test)]
mod tests;
