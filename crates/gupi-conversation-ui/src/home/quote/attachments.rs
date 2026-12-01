//! Per-session presentation state. Saved comments stay in ConversationState.
use super::*;
use gpui_kit::base::{SelectableText, StyledExt as _};
use gpui_kit::component::input::{
    InputGroup, InputGroupAddon, InputGroupAddonAlignment, InputGroupButton, Textarea,
};
use gpui_kit::component::{Icon, popover::Popover};
use gupi_conversation::quotes::{FileKind, Origin, QuoteAttachment};

pub(in crate::home) fn rule(cx: &App) -> Hsla {
    cx.theme().muted_foreground.opacity(0.4)
}

fn source_icon(quote: &QuoteAttachment) -> IconName {
    match &quote.selection.origin {
        Origin::Message { .. } | Origin::Restored { language: None } => {
            IconName::MessageSquareQuote
        }
        Origin::File { kind, .. } if *kind != FileKind::Source => IconName::GitCompare,
        _ => IconName::FileText,
    }
}

actions!(gupi_quote, [CancelComment]);
pub(in crate::home) fn init(cx: &mut App) {
    for context in ["GupiQuoteComment", "GupiQuoteComment > Input"] {
        cx.bind_keys([KeyBinding::new("escape", CancelComment, Some(context))]);
    }
}
struct Editing {
    id: String,
    input: Entity<TextareaState>,
    highlight: Option<highlight::Active>,
    _subscriptions: Vec<Subscription>,
}
pub(in crate::home) struct Attachments {
    state: Entity<ConversationState>,
    key: String,
    binding: Option<u64>,
    composer: Entity<Editor>,
    editing: Option<Editing>,
    sources: HashMap<String, highlight::Source>,
    _subscription: Subscription,
}
impl Attachments {
    pub(in crate::home) fn new(
        state: Entity<ConversationState>,
        key: String,
        composer: Entity<Editor>,
        cx: &mut Context<Self>,
    ) -> Self {
        let binding = state
            .read(cx)
            .sessions()
            .get(&key)
            .map(|session| session.binding());
        let subscription = cx.observe(&state, |this, _, cx| {
            let binding = this
                .state
                .read(cx)
                .sessions()
                .get(&this.key)
                .map(|session| session.binding());
            if this.binding != binding {
                this.binding = binding;
                this.sources
                    .retain(|_, source| !matches!(source, highlight::Source::Diff(_)));
                if let Some(editing) = &mut this.editing
                    && !this.sources.contains_key(&editing.id)
                    && let Some(mut highlight) = editing.highlight.take()
                {
                    highlight.clear(cx);
                }
            }
            if this
                .editing
                .as_ref()
                .is_some_and(|editing| !this.quotes(cx).any(|q| q.id == editing.id))
            {
                this.discard(cx);
            }
            let ids: std::collections::HashSet<_> =
                this.quotes(cx).map(|quote| quote.id.clone()).collect();
            this.sources.retain(|id, _| ids.contains(id));
            cx.notify();
        });
        Self {
            state,
            key,
            binding,
            composer,
            editing: None,
            sources: HashMap::new(),
            _subscription: subscription,
        }
    }
    pub(in crate::home) fn remember_source(&mut self, id: String, source: highlight::Source) {
        self.sources.insert(id, source);
    }
    pub(in crate::home) fn paint_source(
        &mut self,
        visible: impl Fn(&highlight::Source) -> bool,
        cx: &mut App,
    ) {
        self.sources.retain(|_, source| source.valid(cx));
        if let Some(editing) = &mut self.editing {
            if !self.sources.contains_key(&editing.id) {
                if let Some(mut highlight) = editing.highlight.take() {
                    highlight.clear(cx);
                }
            } else if let Some(highlight) = &mut editing.highlight {
                highlight.paint(self.sources.get(&editing.id).is_some_and(visible), cx);
            }
        }
    }
    fn quotes<'a>(&self, cx: &'a App) -> impl Iterator<Item = &'a std::sync::Arc<QuoteAttachment>> {
        self.state
            .read(cx)
            .sessions()
            .get(&self.key)
            .into_iter()
            .flat_map(|s| s.document().quotes())
    }

    fn editable(&self, cx: &App) -> bool {
        self.state.read(cx).selected().as_ref() == Some(&self.key)
            && self.composer.read(cx).editable(cx)
    }
    pub(in crate::home) fn open(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        if !self.editable(cx) {
            return;
        }
        if let Some(editing) = self.editing.as_ref().filter(|edit| edit.id == id) {
            editing.input.focus_handle(cx).focus(window, cx);
            return;
        }
        let Some(quote) = self.quotes(cx).find(|q| q.id == id).cloned() else {
            return;
        };
        self.discard(cx);
        let input = cx.new(|cx| {
            let mut input = TextareaState::new(window, cx)
                .auto_grow(1, 4)
                .submit_on_enter(true)
                .placeholder(t(cx, "quote-comment-placeholder"));
            input.set_value(quote.comment.clone(), window, cx);
            let end = quote.comment.len();
            input.set_selected_range(end..end, cx);
            input
        });
        let subscriptions = vec![
            cx.observe(&input, |_, _, cx| cx.notify()),
            cx.subscribe_in(&input, window, |this, _, event, window, cx| {
                if matches!(event, InputEvent::PressEnter { shift: false, .. }) {
                    this.save(window, cx);
                }
            }),
        ];
        self.editing = Some(Editing {
            id: id.to_owned(),
            input,
            highlight: self.sources.get(id).cloned().map(highlight::Active::new),
            _subscriptions: subscriptions,
        });
        let focus = self.editing.as_ref().unwrap().input.focus_handle(cx);
        window.on_next_frame(move |window, cx| focus.focus(window, cx));
        cx.notify();
    }
    /// End an editing session without modifying the saved attachment.
    fn discard(&mut self, cx: &mut Context<Self>) {
        if let Some(mut editing) = self.editing.take() {
            if let Some(highlight) = &mut editing.highlight {
                highlight.clear(cx);
            }
            cx.notify();
        }
    }
    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(editing) = &self.editing else {
            return;
        };
        if !self.editable(cx) {
            return;
        }
        let comment = editing.input.read(cx).value().to_string();
        let id = editing.id.clone();
        if self
            .composer
            .update(cx, |editor, cx| editor.edit_quote(&id, comment, window, cx))
        {
            self.discard(cx);
            self.composer.focus_handle(cx).focus(window, cx);
        }
    }
    fn cancel(&mut self, trigger: &FocusHandle, window: &mut Window, cx: &mut Context<Self>) {
        trigger.focus(window, cx);
        self.discard(cx);
    }

    pub(in crate::home) fn card(
        &self,
        quote: &QuoteAttachment,
        selected: bool,
        invalid: bool,
        writable: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = quote.id.clone();
        let editing = self.editing.as_ref().filter(|edit| edit.id == id);
        let open = editing.is_some();
        let selected = selected && !open;
        let focus = window
            .use_keyed_state(
                SharedString::from(format!("quote-focus-{id}")),
                cx,
                |_, cx| cx.focus_handle(),
            )
            .read(cx)
            .clone();
        let theme = cx.theme();
        let color = if invalid {
            theme.danger
        } else if selected {
            theme.selection.alpha(1.)
        } else {
            rule(cx)
        };
        let lines = quote.selection.text.lines().count().max(1);
        let count = |key, lines| {
            let mut args = FluentArgs::new();
            args.set("lines", lines as i64);
            t_with_args(cx, key, &args)
        };
        let comment = quote.comment.lines().next().unwrap_or_default().to_owned();
        let icon = source_icon(quote);
        let code = !matches!(
            quote.selection.origin,
            Origin::Message { .. } | Origin::Restored { language: None }
        );
        let button = Button::new(SharedString::from(format!("quote-card-{id}")))
            .ghost()
            .tab_stop(writable)
            .track_focus(&focus)
            .disabled(!writable)
            .w_full()
            .min_w_0()
            .h_auto()
            .p_0()
            .accessibility_label(quote.title.clone())
            .tooltip(quote.title.clone())
            .when(selected, |button| button.bg(theme.selection))
            .when(open && !selected, |button| button.bg(theme.muted))
            .child(
                v_flex()
                    .w_full()
                    .min_w_0()
                    .gap_0p5()
                    .border_l(px(2.))
                    .border_color(color)
                    .pl(rems(0.675))
                    .pr_2()
                    .text_xs()
                    .text_color(theme.foreground)
                    .child(
                        h_flex()
                            .min_w_0()
                            .gap_1()
                            .line_height(rems(1.))
                            .when(invalid, |title| {
                                title.child(
                                    Icon::new(IconName::CircleAlert)
                                        .size_3()
                                        .flex_none()
                                        .text_color(theme.danger),
                                )
                            })
                            .child(
                                Icon::new(icon)
                                    .size_3()
                                    .flex_none()
                                    .text_color(theme.muted_foreground),
                            )
                            .child(
                                div()
                                    .min_w_0()
                                    .flex_1()
                                    .truncate()
                                    .font_medium()
                                    .child(quote.short_title.clone()),
                            )
                            .child(
                                div()
                                    .flex_none()
                                    .text_color(theme.muted_foreground)
                                    .child(count("quote-line-count", lines)),
                            ),
                    )
                    .child(
                        v_flex()
                            .min_w_0()
                            .line_height(rems(1.125))
                            .when(code, |text| {
                                text.font_family(theme.mono_font_family.clone())
                            })
                            .children(quote.selection.text.lines().take(3).map(|line| {
                                div().min_w_0().truncate().child(if line.is_empty() {
                                    " ".into()
                                } else {
                                    line.to_owned()
                                })
                            })),
                    )
                    .when(lines > 3, |card| {
                        card.child(
                            div()
                                .text_color(theme.muted_foreground)
                                .child(count("quote-more-lines", lines - 3)),
                        )
                    })
                    .when(!quote.comment.is_empty(), |card| {
                        card.child(
                            h_flex()
                                .min_w_0()
                                .child(
                                    div()
                                        .flex_none()
                                        .whitespace_nowrap()
                                        .text_color(theme.muted_foreground)
                                        .child(quote.comment_label.clone()),
                                )
                                .child(div().min_w_0().truncate().child(comment)),
                        )
                    }),
            );
        if !writable {
            return button.into_any_element();
        }
        let owner = cx.weak_entity();
        let target = id.clone();
        Popover::new(SharedString::from(format!("quote-comment-popover-{id}")))
            .anchor(Anchor::BottomLeft)
            .offset(window.rem_size() * 0.25)
            .w(rems(28.))
            .max_w((window.viewport_size().width - window.rem_size()).max(px(0.)))
            .trigger_style(StyleRefinement::default().w_full())
            .open(open)
            .when_some(editing, |popover, editing| {
                popover.track_focus(&editing.input.focus_handle(cx))
            })
            .trigger(button)
            .on_open_change(cx.listener(move |this, open, window, cx| {
                if *open {
                    this.open(&target, window, cx);
                } else if this
                    .editing
                    .as_ref()
                    .is_some_and(|editing| editing.id == target)
                {
                    this.discard(cx);
                }
            }))
            .content(move |_, _, cx| {
                owner
                    .update(cx, |cards, cx| cards.comment_input(&focus, icon, code, cx))
                    .unwrap_or_else(|_| div().into_any_element())
            })
            .into_any_element()
    }

    fn comment_input(
        &self,
        trigger: &FocusHandle,
        icon: IconName,
        code: bool,
        cx: &Context<Self>,
    ) -> AnyElement {
        let Some(editing) = &self.editing else {
            return div().into_any_element();
        };
        let Some((index, quote)) = self
            .quotes(cx)
            .enumerate()
            .find(|(_, quote)| quote.id == editing.id)
        else {
            return div().into_any_element();
        };
        let mut args = FluentArgs::new();
        args.set("number", (index + 1) as i64);
        args.set("source", quote.short_title.clone());
        let delete_label = t_with_args(cx, "quote-delete-number", &args);
        let id = editing.id.clone();
        let escape = trigger.clone();
        let cancel = trigger.clone();
        v_flex()
            .id("quote-comment-editor")
            .occlude()
            .key_context("GupiQuoteComment")
            .capture_action(cx.listener(move |this, _: &CancelComment, window, cx| {
                this.cancel(&escape, window, cx);
                cx.stop_propagation();
            }))
            .min_w_0()
            .gap_2()
            .child(
                h_flex()
                    .gap_2()
                    .items_start()
                    .child(Icon::new(icon).size_4().flex_none())
                    .child(
                        div()
                            .min_w_0()
                            .text_sm()
                            .font_medium()
                            .child(quote.title.clone()),
                    ),
            )
            .child(
                div()
                    .id("quote-snapshot")
                    .text_xs()
                    .line_height(rems(1.125))
                    .when(code, |text| {
                        text.font_family(cx.theme().mono_font_family.clone())
                            .overflow_x_scroll()
                    })
                    .rounded_md()
                    .bg(cx.theme().muted)
                    .p_2()
                    .max_h(rems(15.))
                    .overflow_y_scroll()
                    .child(
                        SelectableText::new("quote-snapshot-text", quote.selection.text.clone())
                            .when(code, |text| {
                                text.text_style(TextStyleRefinement {
                                    white_space: Some(WhiteSpace::Nowrap),
                                    ..Default::default()
                                })
                            }),
                    ),
            )
            .child(
                InputGroup::new("quote-comment-group")
                    .bg(cx.theme().popover)
                    .input(
                        Textarea::new(&editing.input)
                            .aria_label(t(cx, "quote-comment-placeholder"))
                            .small(),
                    )
                    .addon(
                        InputGroupAddon::new("quote-comment-footer")
                            .align(InputGroupAddonAlignment::BlockEnd)
                            .child(
                                InputGroupButton::new("quote-comment-delete")
                                    .xsmall()
                                    .icon(IconName::Trash)
                                    .disabled(!self.editable(cx))
                                    .accessibility_label(delete_label.clone())
                                    .tooltip(delete_label)
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.remove(&id, window, cx)
                                    })),
                            )
                            .child(
                                h_flex()
                                    .flex_1()
                                    .justify_end()
                                    .gap_2()
                                    .child(
                                        InputGroupButton::new("quote-comment-cancel")
                                            .xsmall()
                                            .outline()
                                            .border_color(cx.theme().input)
                                            .label(t(cx, "action-cancel"))
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                this.cancel(&cancel, window, cx)
                                            })),
                                    )
                                    .child(
                                        InputGroupButton::new("quote-comment-save")
                                            .xsmall()
                                            .primary()
                                            .label(t(cx, "action-save"))
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.save(window, cx)
                                            })),
                                    ),
                            ),
                    ),
            )
            .into_any_element()
    }
    pub(in crate::home) fn is_editing(&self) -> bool {
        self.editing.is_some()
    }
    fn remove(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.editable(cx) {
            self.discard(cx);
            self.composer.update(cx, |editor, cx| {
                editor.remove_quote(id, window, cx);
                editor.focus(window, cx);
            });
        }
    }
}
