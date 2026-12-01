//! Per-session presentation state. Saved comments stay in ConversationState.
use super::*;
use gpui_kit::base::{SelectableText, StyledExt as _};
use gpui_kit::component::input::{
    InputGroup, InputGroupAddon, InputGroupAddonAlignment, InputGroupButton, Textarea,
};
use gupi_conversation::quotes::QuoteAttachment;

actions!(gupi_quote, [CancelComment]);
pub(in crate::home) fn init(cx: &mut App) {
    for context in ["GupiQuoteComment", "GupiQuoteComment > Input"] {
        cx.bind_keys([KeyBinding::new("escape", CancelComment, Some(context))]);
    }
}
struct Editing {
    id: String,
    input: Entity<TextareaState>,
    anchor: Bounds<Pixels>,
    bounds: Rc<std::cell::Cell<Option<Bounds<Pixels>>>>,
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
    fn open(
        &mut self,
        id: &str,
        anchor: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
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
            anchor,
            bounds: Rc::default(),
            highlight: self.sources.get(id).cloned().map(highlight::Active::new),
            _subscriptions: subscriptions,
        });
        self.editing
            .as_ref()
            .unwrap()
            .input
            .focus_handle(cx)
            .focus(window, cx);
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
    fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.discard(cx);
        self.composer.focus_handle(cx).focus(window, cx);
        cx.notify();
    }
    pub(in crate::home) fn open_floating(
        &mut self,
        id: &str,
        anchor: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open(id, anchor, window, cx);
    }
    fn comment_input(&self, cx: &Context<Self>) -> AnyElement {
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
        v_flex()
            .id("quote-comment-editor")
            .occlude()
            .key_context("GupiQuoteComment")
            .on_action(cx.listener(|this, _: &CancelComment, window, cx| this.cancel(window, cx)))
            .w_72()
            .max_w_full()
            .min_w_0()
            .flex_none()
            .bg(cx.theme().popover)
            .border_1()
            .border_color(cx.theme().border)
            .rounded_lg()
            .shadow_lg()
            .child(
                v_flex()
                    .px_3()
                    .pt_3()
                    .pb_2()
                    .gap_2()
                    .child(div().text_sm().font_semibold().child(quote.title.clone()))
                    .child(
                        div()
                            .id("quote-snapshot")
                            .text_sm()
                            .max_h(px(240.))
                            .overflow_y_scroll()
                            .child(SelectableText::new(
                                "quote-snapshot-text",
                                quote.selection.text.clone(),
                            )),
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
                                            .secondary()
                                            .outline()
                                            .label(t(cx, "action-cancel"))
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.cancel(window, cx)
                                            })),
                                    )
                                    .child(
                                        InputGroupButton::new("quote-comment-save")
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
    pub(in crate::home) fn floating(&self) -> bool {
        self.editing.is_some()
    }
    pub(in crate::home) fn render_floating(&self, cx: &Context<Self>) -> AnyElement {
        let Some(editing) = &self.editing else {
            return div().into_any_element();
        };
        let anchor = editing.anchor;
        let bounds = editing.bounds.clone();
        let child = self.comment_input(cx);
        let owner = cx.weak_entity();
        let input_id = editing.input.entity_id();
        canvas(
            move |_, window, cx| {
                let reference = anchor;
                let gap = window.rem_size() * 0.5;
                let viewport = window.viewport_size();
                let mut child = div()
                    .max_w((viewport.width - gap * 2.).max(px(0.)))
                    .child(child)
                    .into_any_element();
                let measured = child.layout_as_root(
                    size(AvailableSpace::MaxContent, AvailableSpace::MinContent),
                    window,
                    cx,
                );
                let origin = point(
                    (reference.center().x - measured.width / 2.)
                        .clamp(gap, (viewport.width - gap - measured.width).max(gap)),
                    (reference.top() - gap - measured.height)
                        .clamp(gap, (viewport.height - gap - measured.height).max(gap)),
                );
                bounds.set(Some(Bounds::new(origin, measured)));
                child.prepaint_at(origin, window, cx);
                (Some(child), bounds)
            },
            move |_, (child, bounds), window, cx| {
                let Some(mut child) = child else {
                    return;
                };
                child.paint(window, cx);
                window.on_mouse_event(move |event: &MouseDownEvent, phase, _, cx| {
                    if phase.capture()
                        && !bounds
                            .get()
                            .is_some_and(|bounds| bounds.contains(&event.position))
                    {
                        let _ = owner.update(cx, |this, cx| {
                            if this
                                .editing
                                .as_ref()
                                .is_some_and(|editing| editing.input.entity_id() == input_id)
                            {
                                this.discard(cx);
                            }
                        });
                    }
                });
            },
        )
        .absolute()
        .inset_0()
        .into_any_element()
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
