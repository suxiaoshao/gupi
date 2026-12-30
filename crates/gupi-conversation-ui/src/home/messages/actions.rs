use super::*;
use crate::components::code_block::CodeBlockCopyButton;
use fluent_bundle::FluentArgs;
use gpui_kit::component::Icon;
use gpui_kit::component::StyledExt;
use gpui_kit::component::hover_card::HoverCard;
use gpui_kit::component::notification::Notification;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::FluentBuilder;
use gupi_settings::i18n::t_with_args;
use std::time::Duration;

pub(super) fn record_copy_button(
    id: impl Into<ElementId>,
    text: String,
    label: String,
    cx: &App,
) -> CodeBlockCopyButton {
    CodeBlockCopyButton::new(id, text)
        .labels(label, t(cx, "conversation-copied"))
        .on_copy_failed(|window, cx| {
            window.push_notification(Notification::error(t(cx, "conversation-copy-failed")), cx);
        })
}

#[derive(IntoElement)]
pub(super) struct MessageActions {
    pub id: String,
    pub message: DisplayMessage,
    pub text: String,
    pub before_copy: Option<Button>,
}
impl RenderOnce for MessageActions {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(format!("copy-state-{}", self.id), cx, |_, _| {
            CopyState { reset: None }
        });
        let group = SharedString::from(format!("message-actions-{}", self.id));
        let user = self.message.role() == "user";
        let response = (!self.text.trim().is_empty())
            .then(|| metadata::response_pair(&self.message))
            .flatten();
        let mut row = h_flex()
            .id(self.id.clone())
            .group(group.clone())
            .when(response.is_none(), |row| row.h_6())
            .when(response.is_some(), |row| row.min_h_6().flex_wrap())
            .min_w_0()
            .items_center()
            .gap_1();
        if user && let Some(timestamp) = metadata::timestamp(&self.message) {
            row = row.child(
                div()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(timestamp),
            );
        }
        row = row.children(self.before_copy).child(CopyAction {
            state,
            id: format!("copy-{}", self.id),
            text: self.text,
            label: None,
        });
        if !user {
            let fields = metadata::usage_fields(&self.message, response, cx);
            if !fields.is_empty() {
                let usage_title = t(cx, "conversation-usage-title");
                let accessible = if response.is_some() {
                    let metadata_count = 2 + usize::from(
                        self.message.value["provider"]
                            .as_str()
                            .is_some_and(|value| !value.is_empty()),
                    );
                    std::iter::once(usage_title.clone())
                        .chain(
                            fields
                                .iter()
                                .take(metadata_count)
                                .map(|(label, value)| format!("{label}: {value}")),
                        )
                        .collect::<Vec<_>>()
                        .join(", ")
                } else {
                    usage_title.clone()
                };
                let rem = window.rem_size();
                let preferred = if response.is_some() { 19. } else { 15. };
                let width =
                    (window.viewport_size().width - rem * 3.).clamp(px(0.), rem * preferred);
                let stack = width < rem * 16.;
                let mut details = v_flex()
                    .id(format!("usage-details-{}", self.id))
                    .test_support()
                    .w(width)
                    .gap_2()
                    .child(div().font_semibold().child(usage_title));
                for (label, value) in fields {
                    details = details.child(
                        h_flex()
                            .min_w_0()
                            .when(stack, |line| line.flex_col().items_start().gap_1())
                            .when(!stack, |line| line.items_start().gap_3().justify_between())
                            .child(
                                div()
                                    .flex_none()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(label),
                            )
                            .child(
                                div()
                                    .min_w_0()
                                    .whitespace_normal()
                                    .when(!stack, |value| value.text_right())
                                    .child(value),
                            ),
                    );
                }
                row = row.child(
                    HoverCard::new(format!("usage-{}", self.id))
                        .anchor(Anchor::BottomLeft)
                        .trigger(
                            div()
                                .id(format!("usage-trigger-{}", self.id))
                                .test_support()
                                .h_5()
                                .w_5()
                                .flex_none()
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded_sm()
                                .role(Role::Image)
                                .aria_label(accessible)
                                .focusable()
                                .tab_stop(true)
                                .hover(|s| s.bg(cx.theme().muted))
                                .child(Icon::new(IconName::ChartNoAxesColumn).size_3()),
                        )
                        .child(details),
                );
            }
            if let Some((_, reported)) = response {
                let mut args = FluentArgs::new();
                args.set("model", reported);
                let label = t_with_args(cx, "conversation-usage-response-indicator", &args);
                row = row.child(
                    div()
                        .id(format!("response-model-{}", self.id))
                        .test_support()
                        .role(Role::Label)
                        .aria_label(label.clone())
                        .min_w_0()
                        .max_w(relative(0.7))
                        .text_xs()
                        .truncate()
                        .text_color(cx.theme().muted_foreground)
                        .child(label.clone())
                        .tooltip(move |window, cx| Tooltip::new(label.clone()).build(window, cx)),
                );
            }
            if let Some(total) = self.message.value["usage"]["totalTokens"].as_u64() {
                let label = if total >= 1000 {
                    format!("{:.1}k", total as f64 / 1000.)
                } else {
                    total.to_string()
                };
                row = row.child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .opacity(0.)
                        .group_hover(group.clone(), |s| s.opacity(1.))
                        .child(label),
                );
            }
            if let Some(timestamp) = metadata::timestamp(&self.message) {
                row = row.child(
                    div()
                        .min_w_0()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .opacity(0.)
                        .group_hover(group, |s| s.opacity(1.))
                        .child(timestamp),
                );
            }
        }
        row
    }
}
struct CopyState {
    reset: Option<Task<()>>,
}
#[derive(IntoElement)]
struct CopyAction {
    state: Entity<CopyState>,
    id: String,
    text: String,
    label: Option<String>,
}

pub(in crate::home) fn copy_button(
    id: String,
    text: String,
    label: String,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let state = window.use_keyed_state(format!("copy-state-{id}"), cx, |_, _| CopyState {
        reset: None,
    });
    CopyAction {
        state,
        id,
        text,
        label: Some(label),
    }
}
impl View for CopyAction {
    fn entity_id(&self) -> Option<EntityId> {
        Some(self.state.entity_id())
    }
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let copied = self.state.read(cx).reset.is_some();
        let label = if !copied && let Some(label) = self.label {
            label
        } else {
            t(
                cx,
                if copied {
                    "conversation-copied"
                } else {
                    "conversation-copy"
                },
            )
        };
        Button::new(self.id)
            .ghost()
            .xsmall()
            .disabled(copied)
            .icon(
                Icon::new(if copied {
                    IconName::Check
                } else {
                    IconName::Copy
                })
                .when(copied, |icon| icon.text_color(cx.theme().success)),
            )
            .tooltip(label.clone())
            .accessibility_label(label)
            .on_click(move |_, window, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(self.text.clone()));
                if cx
                    .read_from_clipboard()
                    .and_then(|item| item.text())
                    .as_deref()
                    != Some(self.text.as_str())
                {
                    window.push_notification(
                        Notification::error(t(cx, "conversation-copy-failed")),
                        cx,
                    );
                    return;
                }
                self.state.update(cx, |state, cx| {
                    state.reset = Some(cx.spawn(async move |state, cx| {
                        cx.background_executor().timer(Duration::from_secs(2)).await;
                        let _ = state.update(cx, |state, cx| {
                            state.reset = None;
                            cx.notify();
                        });
                    }));
                    cx.notify();
                });
            })
    }
}
