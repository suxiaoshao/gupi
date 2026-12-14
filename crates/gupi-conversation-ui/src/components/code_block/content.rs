use gpui_kit::{
    TestSupportExt as _,
    base::StyledExt as _,
    component::{
        ActiveTheme as _,
        scroll::{ScrollableElement as _, ScrollbarAxis},
    },
    prelude::*,
    *,
};
use std::{cell::RefCell, ops::Range, rc::Rc};

use super::layout::{Layout, Metrics};

/// Presentation of an individual logical line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CodeBlockLineVariant {
    #[default]
    Default,
    Highlighted,
    Added,
    Removed,
}
pub(super) use CodeBlockLineVariant as LineVariant;

impl CodeBlockLineVariant {
    pub(super) fn marker(self) -> Option<&'static str> {
        match self {
            Self::Added => Some("+"),
            Self::Removed => Some("−"),
            Self::Default | Self::Highlighted => None,
        }
    }
}

/// Text and optional syntax styles for a logical line. Styles use UTF-8 byte ranges.
pub struct CodeBlockLine {
    text: SharedString,
    variant: CodeBlockLineVariant,
    background: Option<Hsla>,
    highlights: Vec<(Range<usize>, HighlightStyle)>,
}

impl CodeBlockLine {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            variant: CodeBlockLineVariant::Default,
            background: None,
            highlights: Vec::new(),
        }
    }

    pub fn variant(mut self, variant: CodeBlockLineVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Override the background across this entire logical line, including wrapped rows.
    pub fn background(mut self, color: Hsla) -> Self {
        self.background = Some(color);
        self
    }

    /// Set syntax styles in source order. Earlier ranges take precedence where they overlap.
    pub fn highlights(
        mut self,
        highlights: impl IntoIterator<Item = (Range<usize>, HighlightStyle)>,
    ) -> Self {
        self.highlights = highlights.into_iter().collect();
        self.highlights.sort_by_key(|(range, _)| range.start);
        self
    }
}

pub(super) struct Document {
    pub(super) source: SharedString,
    pub(super) lines: Vec<Line>,
}

pub(super) struct Line {
    pub(super) bytes: Range<usize>,
    pub(super) variant: CodeBlockLineVariant,
    pub(super) background: Option<Hsla>,
    pub(super) highlights: Vec<(Range<usize>, HighlightStyle)>,
}

impl Document {
    fn text(source: SharedString) -> Self {
        let mut lines = Vec::new();
        append_rows(
            &source,
            0,
            CodeBlockLineVariant::Default,
            None,
            &[],
            &mut lines,
        );
        Self { source, lines }
    }

    fn lines(lines: impl IntoIterator<Item = CodeBlockLine>) -> Self {
        let mut source = String::new();
        let mut rows = Vec::new();
        for line in lines {
            if !rows.is_empty() {
                source.push('\n');
            }
            let start = source.len();
            source.push_str(&line.text);
            append_rows(
                &line.text,
                start,
                line.variant,
                line.background,
                &line.highlights,
                &mut rows,
            );
        }
        if rows.is_empty() {
            return Self::text("".into());
        }
        Self {
            source: source.into(),
            lines: rows,
        }
    }
}

fn append_rows(
    source: &str,
    offset: usize,
    variant: CodeBlockLineVariant,
    background: Option<Hsla>,
    highlights: &[(Range<usize>, HighlightStyle)],
    rows: &mut Vec<Line>,
) {
    let mut start = 0;
    for physical in source
        .split_inclusive('\n')
        .chain(source.is_empty().then_some(""))
    {
        let raw = physical
            .strip_suffix('\n')
            .map_or(physical, |line| line.strip_suffix('\r').unwrap_or(line));
        let end = start + raw.len();
        let row_highlights = highlights
            .iter()
            .filter_map(|(range, style)| {
                let left = range.start.max(start);
                let right = range.end.min(end);
                (left < right).then(|| (left - start..right - start, *style))
            })
            .collect();
        rows.push(Line {
            bytes: offset + start..offset + end,
            variant,
            background,
            highlights: row_highlights,
        });
        start += physical.len();
    }
}

/// A scrollable, selectable body. The supplied text remains intact when selected or copied.
#[derive(IntoElement)]
pub struct CodeBlockContent {
    id: ElementId,
    document: Rc<Document>,
    style: StyleRefinement,
    wrap: bool,
    line_numbers: bool,
    start_line: usize,
    label: Option<SharedString>,
    padding: Edges<Rems>,
    block_focus: Option<FocusHandle>,
    backdrop: Option<Background>,
}

impl CodeBlockContent {
    pub fn text(source: impl Into<SharedString>) -> Self {
        Self::new(Document::text(source.into()))
    }

    pub fn lines(lines: impl IntoIterator<Item = CodeBlockLine>) -> Self {
        Self::new(Document::lines(lines))
    }

    fn new(document: Document) -> Self {
        Self {
            id: "code-block-content".into(),
            document: Rc::new(document),
            style: StyleRefinement::default(),
            wrap: false,
            line_numbers: false,
            start_line: 1,
            label: None,
            padding: Edges::all(rems(1.)),
            block_focus: None,
            backdrop: None,
        }
    }

    /// Set a distinct key if the same code block contains more than one body.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    pub fn line_numbers(mut self, line_numbers: bool) -> Self {
        self.line_numbers = line_numbers;
        self
    }

    pub fn start_line(mut self, start: usize) -> Self {
        self.start_line = start;
        self
    }

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub(super) fn track_block_focus(&mut self, window: &mut Window, cx: &mut App) -> bool {
        let focus = window.use_keyed_state(self.id.clone(), cx, |_, cx| {
            cx.focus_handle().tab_stop(true)
        });
        let focus = focus.read(cx).clone();
        let focused = focus.is_focused(window);
        self.block_focus = Some(focus);
        focused
    }

    pub(super) fn with_backdrop(mut self, backdrop: Option<Background>) -> Self {
        self.backdrop = backdrop;
        self
    }

    pub(super) fn with_padding(mut self, horizontal: Rems, top: Rems, bottom: Rems) -> Self {
        self.padding = Edges {
            top,
            right: horizontal,
            bottom,
            left: horizontal,
        };
        self
    }
}

impl Styled for CodeBlockContent {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for CodeBlockContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let document = self.document;
        let standalone = self.block_focus.is_none();
        let state =
            window.use_keyed_state((self.id.clone(), "code-selection"), cx, |_, cx| State {
                focus: self
                    .block_focus
                    .unwrap_or_else(|| cx.focus_handle().tab_stop(true)),
                scroll: ScrollHandle::new(),
                anchor: 0,
                head: 0,
                dragging: false,
                source: document.source.clone(),
            });
        state.update(cx, |state, _| {
            if state.source != document.source {
                state.source = document.source.clone();
                state.anchor = 0;
                state.head = 0;
                state.dragging = false;
                state.scroll.set_offset(Point::default());
            }
        });
        let focus = state.read(cx).focus.clone();
        let scroll = state.read(cx).scroll.clone();
        let theme = cx.theme();
        let ring = theme.ring;
        let mut viewport = div()
            .v_flex()
            .items_start()
            .w_full()
            .min_w_0()
            .min_h_0()
            .when(standalone, |viewport| {
                viewport.border_1().border_color(transparent_black())
            })
            .font_family(theme.mono_font_family.clone())
            .line_height(relative(1.625));
        viewport.style().refine(&self.style);
        let colors = Colors {
            muted_foreground: theme.muted_foreground,
            highlight: theme.foreground.opacity(0.05),
            danger: theme.danger,
            selection: theme.selection,
        };
        let fade_color = self
            .style
            .background
            .as_ref()
            .map_or(self.backdrop, Fill::color)
            .and_then(|color| color.as_solid())
            .filter(|color| color.a >= 1.);
        let geometry: Rc<RefCell<Option<Rc<Layout>>>> = Rc::new(RefCell::new(None));
        let key_geometry = geometry.clone();
        let keyboard = state.clone();
        let selector = self.id.to_string();
        viewport
            .id(self.id)
            .test_support()
            .debug_selector(move || selector.clone())
            .role(Role::MultilineTextInput)
            .aria_value(document.source.clone())
            .when_some(self.label, |this, label| this.aria_label(label))
            .a11y_synthetic_children(|tree| tree.parent_node().set_read_only())
            .track_focus(&focus)
            .tab_stop(true)
            .track_scroll(&scroll)
            .overflow_scroll()
            .when(standalone, |viewport| {
                viewport.focus_visible(move |style| style.border_color(ring))
            })
            .on_key_down(move |event, window, cx| {
                let Some(layout) = key_geometry.borrow().clone() else {
                    return;
                };
                if keyboard.read(cx).focus.is_focused(window)
                    && keyboard.update(cx, |state, cx| on_key_down(state, &layout, event, cx))
                {
                    cx.stop_propagation();
                    window.prevent_default();
                }
            })
            .child(Body {
                document,
                state,
                geometry,
                padding: self.padding,
                start: self.line_numbers.then_some(self.start_line),
                wrap: self.wrap,
                fade_color,
                colors,
            })
            .scrollbar(
                &scroll,
                if self.wrap {
                    ScrollbarAxis::Vertical
                } else {
                    ScrollbarAxis::Both
                },
            )
    }
}

struct State {
    focus: FocusHandle,
    scroll: ScrollHandle,
    source: SharedString,
    anchor: usize,
    head: usize,
    dragging: bool,
}

impl State {
    fn selection(&self) -> Range<usize> {
        self.anchor.min(self.head)..self.anchor.max(self.head)
    }

    fn extend_to(&mut self, head: usize, extend: bool) {
        let head = self.source.floor_char_boundary(head.min(self.source.len()));
        if !extend {
            self.anchor = head;
        }
        self.head = head;
    }
}

struct Colors {
    muted_foreground: Hsla,
    highlight: Hsla,
    danger: Hsla,
    selection: Hsla,
}

struct Body {
    document: Rc<Document>,
    state: Entity<State>,
    geometry: Rc<RefCell<Option<Rc<Layout>>>>,
    padding: Edges<Rems>,
    start: Option<usize>,
    wrap: bool,
    fade_color: Option<Hsla>,
    colors: Colors,
}

struct RequestLayout {
    metrics: Rc<Metrics>,
    measured: Rc<RefCell<Option<MeasuredLayout>>>,
}

struct MeasuredLayout {
    width: Option<Pixels>,
    layout: Rc<Layout>,
}

struct Prepaint {
    layout: Rc<Layout>,
    hitbox: Hitbox,
}

impl Element for Body {
    type RequestLayoutState = RequestLayout;
    type PrepaintState = Prepaint;

    fn id(&self) -> Option<ElementId> {
        Some("source".into())
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        _: &mut App,
    ) -> (LayoutId, RequestLayout) {
        let text = window.text_style();
        let rem = window.rem_size();
        let metrics = Rc::new(Metrics {
            font_size: text.font_size.to_pixels(rem),
            line_height: window.line_height().max(px(1.)),
            padding: self.padding.map(|value| value.to_pixels(rem)),
            gutter_min_width: rem * 1.5,
            gutter_gap: rem * 0.75,
            marker_inset: rem * 0.25,
            text,
            muted_foreground: self.colors.muted_foreground,
            highlight: self.colors.highlight,
            danger: self.colors.danger,
            selection: self.colors.selection,
        });
        let measured = Rc::new(RefCell::new(None));
        let state = RequestLayout {
            metrics: metrics.clone(),
            measured: measured.clone(),
        };
        let document = self.document.clone();
        let (start, wrap) = (self.start, self.wrap);
        let mut style = Style::default();
        style.min_size.width = relative(1.).into();
        style.flex_shrink = 0.;
        if wrap {
            style.size.width = relative(1.).into();
        }
        let id = window.request_measured_layout(style, move |known, available, window, _| {
            let width = if wrap {
                known.width.or(match available.width {
                    AvailableSpace::Definite(width) => Some(width),
                    _ => None,
                })
            } else {
                None
            };
            let layout = Layout::build(&document, start, width, wrap, &metrics, window);
            let size = layout.size;
            *measured.borrow_mut() = Some(MeasuredLayout { width, layout });
            size
        });
        (id, state)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        measured: &mut RequestLayout,
        window: &mut Window,
        _: &mut App,
    ) -> Prepaint {
        let width = self.wrap.then_some(bounds.size.width);
        let layout = measured
            .measured
            .borrow()
            .as_ref()
            .filter(|measured| measured.width == width)
            .map(|measured| measured.layout.clone())
            .unwrap_or_else(|| {
                Layout::build(
                    &self.document,
                    self.start,
                    width,
                    self.wrap,
                    &measured.metrics,
                    window,
                )
            });
        *self.geometry.borrow_mut() = Some(layout.clone());
        Prepaint {
            layout,
            hitbox: window.insert_hitbox(bounds, HitboxBehavior::Normal),
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        measured: &mut RequestLayout,
        prepaint: &mut Prepaint,
        window: &mut Window,
        cx: &mut App,
    ) {
        let state = self.state.read(cx);
        let scroll = state.scroll.clone();
        let selected = state.selection();
        let caret = (state.focus.is_focused(window) && selected.is_empty()).then_some(state.head);
        prepaint
            .layout
            .paint(bounds, selected, caret, &measured.metrics, window, cx);
        if let Some(color) = self.fade_color.filter(|_| !self.wrap) {
            // Fade only the rows. Painting over the padding would square off
            // the surface's rounded corners at the ends of the scroll range.
            let padding = measured.metrics.padding;
            let mut rows = bounds;
            rows.origin.y += padding.top;
            rows.size.height -= padding.top + padding.bottom;
            paint_horizontal_fades(&scroll, rows, color, window);
        }
        window.set_cursor_style(CursorStyle::IBeam, &prepaint.hitbox);
        self.install_selection_handlers(bounds, prepaint, window);
    }
}

fn paint_horizontal_fades(
    scroll: &ScrollHandle,
    rows: Bounds<Pixels>,
    color: Hsla,
    window: &mut Window,
) {
    let remaining_left = -scroll.offset().x;
    let remaining_right = scroll.max_offset().x - remaining_left;
    let viewport = scroll.bounds().intersect(&rows);
    let width = rems(1.5)
        .to_pixels(window.rem_size())
        .min(viewport.size.width / 4.);
    if width <= px(0.) || viewport.size.height <= px(0.) {
        return;
    }

    let extent = size(width, viewport.size.height);
    let clear = linear_color_stop(color.opacity(0.), 0.);
    let solid = linear_color_stop(color, 0.);
    if remaining_left > px(0.5) {
        let gradient = linear_gradient(90., solid, linear_color_stop(color.opacity(0.), 1.));
        window.paint_quad(fill(Bounds::new(viewport.origin, extent), gradient));
    }
    if remaining_right > px(0.5) {
        let origin = point(viewport.right() - width, viewport.top());
        let gradient = linear_gradient(90., clear, linear_color_stop(color, 1.));
        window.paint_quad(fill(Bounds::new(origin, extent), gradient));
    }
}

impl Body {
    fn install_selection_handlers(
        &self,
        bounds: Bounds<Pixels>,
        prepaint: &Prepaint,
        window: &mut Window,
    ) {
        let state = self.state.clone();
        let layout = prepaint.layout.clone();
        let hitbox = prepaint.hitbox.clone();
        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble
                || event.button != MouseButton::Left
                || !hitbox.is_hovered(window)
            {
                return;
            }
            state.update(cx, |state, cx| {
                state.focus.focus(window, cx);
                let index = layout.index_at(event.position - bounds.origin, state.source.len());
                state.extend_to(index, event.modifiers.shift);
                state.dragging = true;
                cx.notify();
            });
            cx.stop_propagation();
        });
        let state = self.state.clone();
        let layout = prepaint.layout.clone();
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
            if phase == DispatchPhase::Bubble && state.read(cx).dragging {
                state.update(cx, |state, cx| {
                    if event.pressed_button != Some(MouseButton::Left) {
                        state.dragging = false;
                        return;
                    }
                    let viewport = state.scroll.bounds();
                    let position = event.position;
                    let over = point(
                        position.x - position.x.clamp(viewport.left(), viewport.right()),
                        position.y - position.y.clamp(viewport.top(), viewport.bottom()),
                    );
                    let applied = scroll_by(&state.scroll, over);
                    let index =
                        layout.index_at(position - bounds.origin + applied, state.source.len());
                    state.extend_to(index, true);
                    cx.notify();
                });
                cx.stop_propagation();
            }
        });
        let state = self.state.clone();
        window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
            if phase == DispatchPhase::Capture
                && event.button == MouseButton::Left
                && state.read(cx).dragging
            {
                state.update(cx, |state, _| state.dragging = false);
            }
        });
    }
}

fn on_key_down(
    state: &mut State,
    layout: &Layout,
    event: &KeyDownEvent,
    cx: &mut Context<State>,
) -> bool {
    let key = event.keystroke.key.as_str();
    let mods = event.keystroke.modifiers;
    let primary = mods.secondary(cx);
    if primary && !mods.alt {
        match key {
            "a" => {
                state.anchor = 0;
                state.head = state.source.len();
                cx.notify();
                return true;
            }
            "c" if !state.selection().is_empty() => {
                cx.write_to_clipboard(ClipboardItem::new_string(
                    state.source[state.selection()].to_string(),
                ));
                return true;
            }
            _ => {}
        }
    }

    let selected = state.selection();
    let cursor = layout.position_for_index(state.head);
    let page = state.scroll.bounds().size.height.max(layout.line_height);
    let index = match key {
        "escape" if !selected.is_empty() => state.head,
        "left" if !mods.shift && !selected.is_empty() => selected.start,
        "right" if !mods.shift && !selected.is_empty() => selected.end,
        "left" => state.source[..state.head]
            .char_indices()
            .next_back()
            .map_or(0, |(index, _)| index),
        "right" => {
            state.head
                + state.source[state.head..]
                    .chars()
                    .next()
                    .map_or(0, char::len_utf8)
        }
        "home" if primary => 0,
        "end" if primary => state.source.len(),
        "home" => layout.index_at(point(px(0.), cursor.y), state.source.len()),
        "end" => layout.index_at(point(Pixels::MAX, cursor.y), state.source.len()),
        "up" => layout.index_at(
            cursor - point(px(0.), layout.line_height),
            state.source.len(),
        ),
        "down" => layout.index_at(
            cursor + point(px(0.), layout.line_height),
            state.source.len(),
        ),
        "pageup" => layout.index_at(cursor - point(px(0.), page), state.source.len()),
        "pagedown" => layout.index_at(cursor + point(px(0.), page), state.source.len()),
        _ => return false,
    };
    state.extend_to(index, mods.shift && key != "escape");
    let origin = layout.position_for_index(index) + state.scroll.offset();
    let view = state.scroll.bounds().size;
    scroll_by(
        &state.scroll,
        point(
            origin.x - origin.x.clamp(px(0.), (view.width - px(2.)).max(px(0.))),
            origin.y
                - origin
                    .y
                    .clamp(px(0.), (view.height - layout.line_height).max(px(0.))),
        ),
    );
    cx.notify();
    true
}

/// Returns the content displacement in the scroll direction.
fn scroll_by(handle: &ScrollHandle, delta: Point<Pixels>) -> Point<Pixels> {
    let offset = handle.offset();
    let max = handle.max_offset();
    let wanted = offset - delta;
    let next = point(
        wanted.x.clamp(-max.x, px(0.)),
        wanted.y.clamp(-max.y, px(0.)),
    );
    handle.set_offset(next);
    offset - next
}
