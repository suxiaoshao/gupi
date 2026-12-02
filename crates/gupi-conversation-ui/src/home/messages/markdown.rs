//! Adapt Pi text snapshots to the component's incremental Markdown parser.
use crate::home::{HomeView, quote};
use gpui_kit::App;
use gpui_kit::AppContext;
use gpui_kit::Context;
use gpui_kit::Entity;
use gpui_kit::EventEmitter;
use gpui_kit::InteractiveElement as _;
use gpui_kit::IntoElement;
use gpui_kit::ParentElement as _;
use gpui_kit::RenderOnce;
use gpui_kit::Subscription;
use gpui_kit::WeakEntity;
use gpui_kit::Window;
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::message_scroller::MessageScrollerState;
use gpui_kit::component::text::TextView;
use gpui_kit::component::text::TextViewState;
use gpui_kit::component::text::{RangeHighlight, RenderedText};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{StyleRefinement, Styled};
use std::cell::Cell;
use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;
use std::time::Instant;

pub(in crate::home) type RowPositions = Rc<RefCell<HashMap<String, usize>>>;
type RowTarget = Option<(String, RowPositions)>;

/// Weak lookup shares the mounted Markdown entity with find, without retaining a
/// second transcript. Mounted elements and an open find bar own the entities.
#[derive(Clone, Default)]
pub(in crate::home) struct Registry(Rc<RefCell<HashMap<String, WeakEntity<MarkdownState>>>>);
impl Registry {
    pub(in crate::home) fn quote_selection(
        &self,
        window: &Window,
        cx: &App,
    ) -> Option<(quote::Selection, Option<quote::highlight::Source>)> {
        self.0
            .borrow()
            .values()
            .filter_map(WeakEntity::upgrade)
            .find_map(|state| {
                let entity = state.clone();
                let state = state.read(cx);
                let role = state.quote_role.as_ref()?;
                let view = state.view.read(cx);
                if !view.focus_handle().contains_focused(window, cx) {
                    return None;
                }
                let text = view.selected_text();
                (!text.is_empty()).then(|| {
                    (
                        quote::Selection::new(quote::Origin::Message { role: role.clone() }, text),
                        state.quote_source(entity.downgrade(), cx),
                    )
                })
            })
    }

    pub fn get(
        &self,
        id: &str,
        text: String,
        scroller: WeakEntity<MessageScrollerState>,
        cx: &mut App,
    ) -> Entity<MarkdownState> {
        if let Some(state) = self.0.borrow().get(id).and_then(WeakEntity::upgrade) {
            state.update(cx, |state, cx| state.sync(text, cx));
            return state;
        }
        let state = cx.new(|cx| MarkdownState::new(text, scroller, cx));
        let mut entries = self.0.borrow_mut();
        entries.retain(|_, state| state.is_upgradable());
        entries.insert(id.to_owned(), state.downgrade());
        state
    }
}
pub(in crate::home) struct Parsed;
struct Reveal {
    epoch: Rc<Cell<u64>>,
    generation: u64,
    snapshot: RenderedText,
    range: Range<usize>,
    requested: Instant,
}

/// No extra layout surface: this renders the managed TextView directly.
#[derive(IntoElement)]
pub(super) struct Markdown {
    id: String,
    text: String,
    scroller: WeakEntity<MessageScrollerState>,
    row: RowTarget,
    stream_fade: bool,
    registry: Registry,
    resource: Option<super::super::resource::Context>,
    quote: Option<(WeakEntity<HomeView>, String, String)>,
}

impl Markdown {
    pub fn new(
        id: String,
        text: String,
        scroller: WeakEntity<MessageScrollerState>,
        registry: Registry,
    ) -> Self {
        Self {
            id,
            text,
            scroller,
            row: None,
            stream_fade: false,
            registry,
            quote: None,
            resource: None,
        }
    }

    pub(super) fn resources(mut self, context: Option<super::super::resource::Context>) -> Self {
        self.resource = context;
        self
    }
    pub(in crate::home) fn quote(
        mut self,
        owner: WeakEntity<HomeView>,
        key: &str,
        role: &str,
    ) -> Self {
        self.quote = Some((owner, key.to_owned(), role.to_owned()));
        self
    }
    pub fn row(mut self, id: String, positions: RowPositions) -> Self {
        self.row = Some((id, positions));
        self
    }
    pub fn stream_fade(mut self) -> Self {
        self.stream_fade = true;
        self
    }
}

pub(in crate::home) struct MarkdownState {
    /// Last submitted snapshot, which may be ahead of the asynchronous parser.
    text: String,
    quote_role: Option<String>,
    revision: u64,
    quote_highlight: Option<(u64, RenderedText, Range<usize>)>,
    find_highlights: Option<(RenderedText, Vec<RangeHighlight>)>,
    painted: Option<(RenderedText, Vec<RangeHighlight>)>,
    pub view: Entity<TextViewState>,
    _subscription: Subscription,
    row: Rc<RefCell<RowTarget>>,
    pending: Option<Reveal>,
}

impl EventEmitter<Parsed> for MarkdownState {}

impl MarkdownState {
    fn new(
        text: String,
        scroller: WeakEntity<MessageScrollerState>,
        cx: &mut Context<Self>,
    ) -> Self {
        let view = cx.new(|cx| TextViewState::markdown(&text, cx));
        let row: Rc<RefCell<RowTarget>> = Rc::default();
        let target = row.clone();
        let mut snapshot = view.read(cx).rendered_text();
        let subscription = cx.observe(&view, move |this: &mut Self, view, cx| {
            let current = view.read(cx).rendered_text();
            if current == snapshot {
                return; // Highlight/reveal notifications do not change row geometry.
            }
            #[cfg(feature = "performance")]
            tracing::debug!(target: "gupi::performance", cause = "markdown_parsed", "ui.remeasure");
            snapshot = current;
            this.paint_highlights(cx);
            cx.emit(Parsed);
            // Parsing finishes after the RPC update's initial row measurement.
            let index = target
                .borrow()
                .as_ref()
                .and_then(|(id, positions)| positions.borrow().get(id).copied());
            if let Some(index) = index {
                let _ = scroller.update(cx, |scroller, cx| {
                    scroller.remeasure_items(index..index + 1, cx);
                });
            }
        });
        Self {
            text,
            quote_role: None,
            revision: 0,
            quote_highlight: None,
            find_highlights: None,
            painted: None,
            view,
            _subscription: subscription,
            row,
            pending: None,
        }
    }

    pub fn sync(&mut self, text: String, cx: &mut App) {
        #[cfg(feature = "performance")]
        let _span =
            tracing::debug_span!(target: "gupi::performance", "markdown.sync", bytes = text.len())
                .entered();
        if text == self.text {
            return;
        }
        self.revision = self.revision.wrapping_add(1);
        self.quote_highlight = None;
        self.paint_highlights(cx);
        self.view.update(cx, |state, cx| {
            if let Some(delta) = text.strip_prefix(&self.text) {
                state.push_str(delta, cx);
            } else {
                state.set_text(&text, cx);
            }
        });
        self.text = text;
    }
    pub(in crate::home) fn quote_source(
        &self,
        state: WeakEntity<Self>,
        cx: &App,
    ) -> Option<quote::highlight::Source> {
        let view = self.view.read(cx);
        let range = view
            .selected_source_range()
            .filter(|range| !range.is_empty())?;
        Some(quote::highlight::Source::Message {
            state,
            revision: self.revision,
            rendered: view.rendered_text(),
            range,
        })
    }
    pub(in crate::home) fn quote_current(
        &self,
        revision: u64,
        rendered: &RenderedText,
        cx: &App,
    ) -> bool {
        self.revision == revision
            && &self.view.read(cx).rendered_text() == rendered
            && self
                .row
                .borrow()
                .as_ref()
                .is_none_or(|(id, positions)| positions.borrow().contains_key(id))
    }
    pub(in crate::home) fn set_quote_highlight(
        &mut self,
        quote: Option<(u64, RenderedText, Range<usize>)>,
        cx: &mut App,
    ) {
        self.quote_highlight = quote;
        self.paint_highlights(cx);
    }
    pub(in crate::home) fn set_find_highlights(
        &mut self,
        highlights: Option<(RenderedText, Vec<RangeHighlight>)>,
        cx: &mut App,
    ) {
        self.find_highlights = highlights;
        self.paint_highlights(cx);
    }
    fn paint_highlights(&mut self, cx: &mut App) {
        let rendered = self.view.read(cx).rendered_text();
        let mut highlights = vec![];
        if let Some((revision, snapshot, range)) = &self.quote_highlight
            && self.quote_current(*revision, snapshot, cx)
            && let Some(range) = rendered.range_for_source(range.clone())
        {
            highlights.push(RangeHighlight::new(range, cx.theme().warning.opacity(0.2)));
        }
        if let Some((snapshot, find)) = &self.find_highlights
            && snapshot == &rendered
        {
            highlights.extend(find.iter().cloned());
        }
        if self.painted.as_ref() == Some(&(rendered.clone(), highlights.clone())) {
            return;
        }
        self.view.update(cx, |view, cx| {
            if let Err(error) = view.set_range_highlights(highlights.clone(), cx) {
                tracing::warn!(%error, "failed to compose conversation highlights");
            }
        });
        self.painted = Some((rendered, highlights));
    }
    #[cfg(test)]
    pub(in crate::home) fn highlighted_ranges(&self) -> Vec<Range<usize>> {
        self.painted
            .as_ref()
            .map(|(_, highlights)| {
                highlights
                    .iter()
                    .map(|highlight| highlight.range().clone())
                    .collect()
            })
            .unwrap_or_default()
    }
    pub fn reveal(&mut self, range: Range<usize>, epoch: Rc<Cell<u64>>, cx: &App) {
        self.pending = Some(Reveal {
            generation: epoch.get(),
            epoch,
            range,
            snapshot: self.view.read(cx).rendered_text(),
            requested: Instant::now(),
        });
    }
    fn render_view(&mut self, row: RowTarget, cx: &mut App) -> Entity<TextViewState> {
        *self.row.borrow_mut() = row;
        if let Some(reveal) = self.pending.take()
            && reveal.epoch.get() == reveal.generation
            && reveal.requested.elapsed().as_secs_f32() < 1.
            && reveal.snapshot == self.view.read(cx).rendered_text()
        {
            self.view.update(cx, |view, cx| {
                let _ = view.reveal_range(reveal.range, cx);
            });
        }
        self.paint_highlights(cx);
        self.view.clone()
    }
}

impl RenderOnce for Markdown {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        #[cfg(feature = "performance")]
        let _span = tracing::debug_span!(target: "gupi::performance", "markdown.render",
            view = ?window.current_view())
        .entered();
        let retained = window.use_keyed_state(format!("markdown-{}", self.id), cx, |_, cx| {
            self.registry
                .get(&self.id, self.text.clone(), self.scroller.clone(), cx)
        });
        let state = retained.read(cx).clone();
        let view = state.update(cx, |state, cx| {
            state.quote_role = self.quote.as_ref().map(|(_, _, role)| role.clone());
            state.sync(self.text, cx);
            state.render_view(self.row, cx)
        });
        // MessageContent aligns children instead of stretching them. Give the
        // Markdown root the available width before its list items are measured.
        let link_context = self.resource.clone();
        let content = TextView::new(&view)
            .image_source(|uri| gupi_resources::links::markdown_image(uri, None))
            .blockquote_style(
                StyleRefinement::default().border_color(crate::home::quote::attachments::rule(cx)),
            )
            .when_some(self.resource, |view, context| {
                let base = context.cwd.clone();
                view.plugin(super::resources::ResourceLinks { context, base })
            })
            .on_link_click(move |url, event, window, cx| {
                let context = link_context
                    .as_ref()
                    .map(|context| (context, context.cwd.as_path()));
                super::super::resource::open_link(context, url, event, window, cx);
            })
            .w_full()
            .min_w_0()
            .selectable(true)
            .stream_fade(self.stream_fade);
        #[cfg(feature = "performance")]
        let content = crate::performance::measure("markdown", false, content);
        if let Some((owner, key, role)) = self.quote {
            let events = quote::toolbar::region(
                quote::toolbar::Target::Text {
                    state: view.downgrade(),
                    markdown: state.downgrade(),
                    role: role.clone(),
                },
                owner.clone(),
                key.clone(),
            );
            let markdown = state.downgrade();
            gpui_kit::div()
                .relative()
                .id(format!("quote-message-{}", self.id))
                .w_full()
                .min_w_0()
                .child(content)
                .child(events)
                .context_menu(move |menu, window, cx| {
                    let text = view.read(cx).selected_text();
                    let selection = quote::Selection::new(
                        quote::Origin::Message { role: role.clone() },
                        text.clone(),
                    );
                    quote::menu(
                        menu,
                        owner.clone(),
                        quote::capture(
                            &owner,
                            &key,
                            Ok(selection),
                            markdown
                                .read_with(cx, |state, cx| state.quote_source(markdown.clone(), cx))
                                .ok()
                                .flatten(),
                            cx,
                        ),
                        text,
                        window,
                        cx,
                    )
                })
                .into_any_element()
        } else {
            content.into_any_element()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::ParentElement;
    use gpui_kit::Render;
    use gpui_kit::TestAppContext;
    use gpui_kit::component::Root;
    use gpui_kit::component::bubble::Bubble;
    use gpui_kit::component::bubble::BubbleContent;
    use gpui_kit::component::message::Message;
    use gpui_kit::component::message::MessageAlignment;
    use gpui_kit::component::message::MessageContent;
    use gpui_kit::component::text::RangeHighlight;
    use gpui_kit::div;
    use gpui_kit::px;
    use gpui_kit::size;
    use gpui_kit::test::TestWindowExt;

    struct WidthFixture {
        registry: Registry,
        markdown: Entity<MarkdownState>,
        scroller: Entity<MessageScrollerState>,
        width: f32,
        user: bool,
    }

    impl Render for WidthFixture {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let text = Markdown::new(
                "width-fixture".into(),
                self.markdown.read(cx).text.clone(),
                self.scroller.downgrade(),
                self.registry.clone(),
            );
            let message = if self.user {
                Message::new().alignment(MessageAlignment::End).content(
                    MessageContent::new().bubble(
                        Bubble::new().content(BubbleContent::new().child(div().child(text))),
                    ),
                )
            } else {
                Message::new().content(MessageContent::new().child(text))
            };
            div().w(px(self.width)).child(message)
        }
    }

    #[gpui_kit::test]
    fn markdown_wraps_in_message_content_without_widening_short_bubbles(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let sentence = "这里是用于检查布局的普通文字，包含多个段落和正常的中文标点。".repeat(12);
        for width in [420., 820.] {
            for (user, text) in [
                (false, sentence.clone()),
                (false, format!("- {sentence}")),
                (false, format!("- `ITEM-001` {sentence}")),
                (true, "你好".into()),
                (true, sentence.clone()),
                (true, format!("- `ITEM-001` {sentence}")),
            ] {
                let registry = Registry::default();
                let scroller = cx.new(|cx| MessageScrollerState::new(1, cx));
                let markdown = cx.update(|cx| {
                    registry.get("width-fixture", text.clone(), scroller.downgrade(), cx)
                });
                let (_, visual) = cx.add_window_view(|window, cx| {
                    let view = cx.new(|_| WidthFixture {
                        registry,
                        markdown: markdown.clone(),
                        scroller,
                        width,
                        user,
                    });
                    Root::new(view, window, cx)
                });
                visual.simulate_resize(size(px(1000.), px(1200.)));
                visual.run_until_parked();
                visual.update(|window, cx| {
                    window.render_frame(cx);
                    let bounds = markdown.read(cx).view.read(cx).bounds();
                    assert!(bounds.left() >= px(0.) && bounds.right() <= px(width));
                    if user && text == "你好" {
                        assert!(bounds.size.width < px(100.), "short bubble: {bounds:?}");
                        assert!(bounds.left() > px(width / 2.));
                    } else {
                        // Catch both intrinsic-width overflow and list items collapsing
                        // to marker width and wrapping into thousands of pixels tall.
                        assert!(bounds.size.width > px(width / 2.), "{bounds:?}");
                        assert!(bounds.size.height > px(30.) && bounds.size.height < px(600.));
                    }
                    window.remove_window();
                });
                visual.run_until_parked();
            }
        }
    }

    #[gpui_kit::test]
    fn snapshots_can_overtake_parsing_without_duplicating_or_losing_text(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let scroller = cx.new(|cx| MessageScrollerState::new(1, cx));
        let markdown =
            cx.new(|cx| MarkdownState::new("开始\n\n```rust\n".into(), scroller.downgrade(), cx));
        markdown.update(cx, |state, _| {
            *state.row.borrow_mut() = Some((
                "row".into(),
                Rc::new(RefCell::new(HashMap::from([("row".into(), 0)]))),
            ))
        });
        cx.run_until_parked();
        let notifications = Rc::new(Cell::new(0));
        let observed = notifications.clone();
        let _subscription =
            cx.update(|cx| cx.observe(&scroller, move |_, _| observed.set(observed.get() + 1)));
        let complete = "开始\n\n```rust\nfn main() {}\n```\n\n结束";
        markdown.update(cx, |state, cx| {
            for text in [
                "开始\n\n```rust\nfn",
                "开始\n\n```rust\nfn",
                "开始\n\n```rust\nfn main() {}\n``",
                complete,
            ] {
                state.sync(text.into(), cx);
            }
        });
        cx.run_until_parked();
        let text = |cx: &mut App| {
            markdown
                .read(cx)
                .view
                .read(cx)
                .rendered_text()
                .as_str()
                .to_owned()
        };
        assert!(cx.update(text).contains("fn main() {}"));
        assert!(notifications.get() > 0);
        markdown.update(cx, |state, cx| {
            state.sync("最终".into(), cx);
            state.sync("最终回答".into(), cx);
        });
        cx.run_until_parked();
        assert_eq!(cx.update(text).trim(), "最终回答");
        notifications.set(0);
        markdown.update(cx, |state, cx| state.sync("最终回答".into(), cx));
        cx.run_until_parked();
        assert_eq!(notifications.get(), 0);
        // Painting a result and navigating it must not trigger another row measurement.
        markdown.update(cx, |state, cx| {
            state.view.update(cx, |view, cx| {
                view.set_range_highlights([RangeHighlight::new(0..6, gpui_kit::rgb(0xffff00))], cx)
                    .unwrap();
                view.reveal_range(0..6, cx).unwrap();
            })
        });
        cx.run_until_parked();
        assert_eq!(
            notifications.get(),
            0,
            "highlight/reveal is not a content change"
        );
        markdown.update(cx, |state, cx| state.sync(String::new(), cx));
        cx.run_until_parked();
        assert!(cx.update(text).is_empty());
    }
}
