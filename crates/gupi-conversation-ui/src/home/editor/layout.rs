//! Layout and hit-testing for the bounded composer use Kit's public leaf geometry.
use super::*;
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::base::text::{
    InlineElement, InlineRenderContext, MarkdownExtensions, MarkdownNode, MarkdownParseContext,
    MarkdownPlugin, TextViewStyle,
    editor_host::{
        BlockNode, FlowPosition, InlineNode, LeafGeometry, Paragraph, RenderContext,
        collect_leaf_geometry,
    },
    markdown_ast,
};
use gpui_kit::component::{
    ActiveTheme, Icon,
    button::{Button, ButtonVariants},
    menu::{ContextMenuExt as _, PopupMenuItem},
};
use gupi_conversation::quotes::QuoteAttachment;
use gupi_settings::{assets::IconName, i18n::t};
use std::{collections::HashMap, sync::Arc};

type Decorations = HashMap<u64, Vec<(Range<usize>, Hsla)>>;
type TokenClick = dyn Fn(&InlineToken, &ClickEvent, &mut Window, &mut App) + Send + Sync;
type TokenTooltip = dyn Fn(&InlineToken, &App) -> String + Send + Sync;
type Paste = dyn Fn(&ClipboardItem, &mut Window, &mut App) -> bool;

#[derive(Default)]
pub(super) struct Geometry {
    pieces: Vec<(Range<usize>, Piece)>,
}

enum Piece {
    Text(LeafGeometry),
    Quote(Bounds<Pixels>),
}

impl Geometry {
    pub(super) fn clear(&mut self) {
        self.pieces.clear();
    }

    pub(super) fn hit(&self, point: Point<Pixels>) -> Option<Caret> {
        let (range, piece) = self.pieces.iter().min_by_key(|(_, piece)| {
            let bounds = match piece {
                Piece::Text(text) => text.bounds(),
                Piece::Quote(bounds) => *bounds,
            };
            (bounds.top() - point.y)
                .max(point.y - bounds.bottom())
                .max(px(0.))
        })?;
        Some(match piece {
            Piece::Text(text) => {
                let mut caret = text.caret_for_position(point);
                caret.index += range.start;
                caret
            }
            Piece::Quote(bounds) if point.y < bounds.center().y => Caret::new(range.start),
            Piece::Quote(_) => Caret::new(range.end),
        })
    }

    pub(super) fn caret(&self, caret: Caret) -> Option<Bounds<Pixels>> {
        let (leaf, origin) = self.caret_position(caret)?;
        Some(Bounds::new(origin, size(px(1.), leaf.caret_height())))
    }

    fn caret_position(&self, caret: Caret) -> Option<(&LeafGeometry, Point<Pixels>)> {
        self.pieces.iter().find_map(|(range, piece)| {
            let Piece::Text(text) = piece else {
                return None;
            };
            (range.start <= caret.index && caret.index <= range.end).then(|| {
                let origin = text.position_for_caret(Caret {
                    index: caret.index - range.start,
                    ..caret
                });
                (text, origin)
            })
        })
    }

    fn painted_caret(&self, caret: Caret, scale: f32) -> Option<Bounds<Pixels>> {
        let (leaf, origin) = self.caret_position(caret)?;
        let line_height = leaf.line_height();
        let height = leaf.caret_height();
        let x = (origin.x * scale).round() / scale;
        let width = (px(1.) * scale).round().max(px(1.)) / scale;
        let y = origin.y + (line_height - height) / 2.;
        Some(Bounds::new(point(x, y), size(width, height)))
    }

    fn marked_underlines(&self, marked: Range<usize>, text: &str) -> Vec<Bounds<Pixels>> {
        let mut lines: Vec<Bounds<Pixels>> = Vec::new();
        for (range, piece) in &self.pieces {
            let Piece::Text(leaf) = piece else { continue };
            let start = range.start.max(marked.start);
            let end = range.end.min(marked.end);
            if start >= end {
                continue;
            }
            for (offset, glyph) in text[start..end].grapheme_indices(true) {
                let index = start - range.start + offset;
                let first = leaf.position_for_caret(Caret::new(index));
                let last = leaf.position_for_caret(Caret::upstream(index + glyph.len()));
                let left = first.x.min(last.x);
                let right = first.x.max(last.x);
                let y = first.y + (leaf.line_height() + leaf.caret_height()) / 2. - px(1.);
                if let Some(line) = lines.last_mut().filter(|line| line.top() == y) {
                    let start = line.left().min(left);
                    line.size.width = line.right().max(right) - start;
                    line.origin.x = start;
                } else {
                    lines.push(Bounds::new(point(left, y), size(right - left, px(1.))));
                }
            }
        }
        lines
    }

    fn positions(&self, text: &str) -> Vec<(Caret, Bounds<Pixels>, Pixels)> {
        let mut positions = Vec::new();
        for (range, piece) in &self.pieces {
            let Piece::Text(leaf) = piece else { continue };
            let Some(part) = text.get(range.clone()) else {
                continue;
            };
            for offset in part
                .grapheme_indices(true)
                .map(|(i, _)| i)
                .chain(std::iter::once(part.len()))
            {
                let downstream = leaf.position_for_caret(Caret::new(offset));
                let upstream = leaf.position_for_caret(Caret::upstream(offset));
                let bounds = |point| Bounds::new(point, size(px(1.), leaf.caret_height()));
                positions.push((
                    Caret::new(range.start + offset),
                    bounds(downstream),
                    leaf.line_height(),
                ));
                if upstream != downstream {
                    positions.push((
                        Caret::upstream(range.start + offset),
                        bounds(upstream),
                        leaf.line_height(),
                    ));
                }
            }
        }
        positions
    }

    pub(super) fn vertical(
        &self,
        caret: Caret,
        text: &str,
        down: bool,
        x: &mut Option<Pixels>,
    ) -> Option<Caret> {
        let origin = self.caret(caret)?.origin;
        let x = *x.get_or_insert(origin.x);
        let neighbors: Vec<_> = self
            .positions(text)
            .into_iter()
            .filter_map(|(caret, bounds, line_height)| {
                let offset = if down {
                    bounds.top() - origin.y
                } else {
                    origin.y - bounds.top()
                };
                (offset > line_height * 0.55).then_some((caret, bounds.origin, offset, line_height))
            })
            .collect();
        let row = neighbors.iter().map(|(_, _, offset, _)| *offset).min()?;
        neighbors
            .into_iter()
            .filter(|(_, _, offset, line)| *offset - row < *line * 0.45)
            .min_by_key(|(_, position, _, _)| (position.x - x).abs())
            .map(|(caret, _, _, _)| caret)
    }

    fn line_edge(&self, caret: Caret, text: &str, end: bool) -> Option<Caret> {
        let y = self.caret(caret)?.top();
        self.positions(text)
            .into_iter()
            .filter(|(_, bounds, line)| (bounds.top() - y).abs() <= *line * 0.45)
            .map(|(caret, bounds, _)| (caret, if end { -bounds.left() } else { bounds.left() }))
            .min_by_key(|(_, x)| *x)
            .map(|(caret, _)| caret)
    }
}

struct TokenRenderer {
    click: Arc<TokenClick>,
    hint: Arc<TokenTooltip>,
}
impl MarkdownPlugin for TokenRenderer {
    fn name(&self) -> &str {
        "gupi-composer-token"
    }

    fn parse(&self, _: &markdown_ast::Node, _: &MarkdownParseContext<'_>) -> Option<MarkdownNode> {
        None
    }

    fn render_inline(
        &self,
        node: &MarkdownNode,
        _: &InlineRenderContext,
        _: &mut Window,
        cx: &mut App,
    ) -> Option<InlineElement> {
        let (offset, token, selected) = node.data::<(usize, InlineToken, bool)>()?;
        let icon = if token.id().starts_with("skill:") {
            IconName::BookOpen
        } else if token.id().starts_with("directory:") {
            IconName::Folder
        } else {
            IconName::FileText
        };
        let click = self.click.clone();
        let reference = token.clone();
        let hint = (self.hint)(token, cx);
        let theme = cx.theme();
        Some(InlineElement::new(
            Button::new(("composer-reference", *offset))
                .ghost()
                .h_5()
                .px_1()
                .py_0()
                .border_1()
                .border_color(if *selected {
                    theme.selection.alpha(1.)
                } else {
                    theme.border
                })
                .bg(if *selected {
                    theme.selection
                } else {
                    theme.muted
                })
                .text_xs()
                .accessibility_label(token.label().clone())
                .tooltip(hint)
                .child(
                    gpui_kit::component::h_flex()
                        .gap_1()
                        .child(Icon::new(icon).size_3())
                        .child(token.label().clone()),
                )
                .on_click(move |event, window, cx| click(&reference, event, window, cx)),
        ))
    }
}

struct Frame {
    child: Option<AnyElement>,
    target: Option<Entity<Editor>>,
    geometry: Rc<RefCell<Geometry>>,
    ranges: Vec<(u64, Range<usize>, bool)>,
    quote_bounds: Rc<RefCell<HashMap<u64, Bounds<Pixels>>>>,
    decorations: Decorations,
    caret: Caret,
    caret_color: Hsla,
    underline: Option<(Range<usize>, String, Hsla)>,
}

impl Element for Frame {
    type RequestLayoutState = AnyElement;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }
    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, AnyElement) {
        let mut child = self.child.take().unwrap();
        (child.request_layout(window, cx), child)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        child: &mut AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.quote_bounds.borrow_mut().clear();
        let (_, mut leaves) = collect_leaf_geometry(std::mem::take(&mut self.decorations), || {
            child.prepaint(window, cx)
        });
        let quotes = self.quote_bounds.borrow();
        self.geometry.borrow_mut().pieces = self
            .ranges
            .iter()
            .filter_map(|(key, range, quote)| {
                let piece = if *quote {
                    Piece::Quote(*quotes.get(key)?)
                } else {
                    Piece::Text(leaves.remove(key)?)
                };
                Some((range.clone(), piece))
            })
            .collect();
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        child: &mut AnyElement,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        child.paint(window, cx);
        if let Some((marked, text, color)) = &self.underline {
            for underline in self
                .geometry
                .borrow()
                .marked_underlines(marked.clone(), text)
            {
                window.paint_quad(fill(underline, *color));
            }
        }
        if let Some(target) = &self.target {
            let focus = target.focus_handle(cx);
            if focus.is_focused(window) {
                window.handle_input(&focus, ElementInputHandler::new(bounds, target.clone()), cx);
                if target.read(cx).paints_caret(window)
                    && let Some(caret) = self
                        .geometry
                        .borrow()
                        .painted_caret(self.caret, window.scale_factor())
                {
                    window.paint_quad(fill(caret, self.caret_color));
                }
            }
        }
    }
}

struct MeasureQuote {
    key: u64,
    child: AnyElement,
    bounds: Rc<RefCell<HashMap<u64, Bounds<Pixels>>>>,
}

impl Element for MeasureQuote {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }
    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.bounds.borrow_mut().insert(self.key, bounds);
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}

#[derive(IntoElement)]
pub(in crate::home) struct Surface {
    pub entity: Entity<Editor>,
    pub readonly: bool,
    pub token_click: Arc<TokenClick>,
    pub token_tooltip: Arc<TokenTooltip>,
    pub cards: Entity<super::super::quote::attachments::Attachments>,
    pub invalid_quotes: Vec<String>,
    pub paste: Rc<Paste>,
}

enum Block {
    Paragraph(Paragraph),
    Quote(Arc<QuoteAttachment>),
}

impl RenderOnce for Surface {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let editor = self.entity.read(cx);
        let selected = editor.selected_range();
        let marked = editor
            .composition
            .as_ref()
            .map(|composition| (composition.marked.clone(), editor.value(cx)));
        let focus = editor.focus.clone();
        let scroll = editor.scroll.clone();
        let caret = editor.selection.caret;
        let geometry = editor.geometry.clone();
        let writable = !self.readonly && editor.editable(cx);
        let draft = editor.displayed(cx).cloned().unwrap_or_default();
        let search = editor
            .search_ranges(cx)
            .map(|(ranges, index)| (ranges.to_vec(), index));
        let panel = editor.search_view(cx);
        let search_open = editor.search_open(cx);
        let mut blocks = Vec::new();
        let mut paragraph = Paragraph::default();
        let mut start = 0;
        let mut pos = 0;
        for node in draft.nodes() {
            match node {
                DraftNode::Text { text } => {
                    for line in text.split_inclusive('\n') {
                        if let Some(body) = line.strip_suffix('\n') {
                            let display = body.strip_suffix('\r').unwrap_or(body);
                            paragraph.push(InlineNode::new(display.to_string()));
                            blocks.push((
                                start..pos + display.len(),
                                Block::Paragraph(std::mem::take(&mut paragraph)),
                            ));
                            pos += line.len();
                            start = pos;
                        } else {
                            paragraph.push(InlineNode::new(line.to_string()));
                            pos += line.len();
                        }
                    }
                }
                DraftNode::Reference { .. } => {
                    if let Some(token) = node.token() {
                        paragraph.push(InlineNode::custom(
                            MarkdownNode::new(
                                "gupi-composer-token",
                                (
                                    pos,
                                    token,
                                    !search_open && selected.start <= pos && pos < selected.end,
                                ),
                            )
                            .text("\u{fffc}"),
                        ));
                    }
                    pos += node.editing_len();
                }
                DraftNode::Quote { quote, .. } => {
                    blocks.push((start..pos, Block::Paragraph(std::mem::take(&mut paragraph))));
                    let end = pos + node.editing_len();
                    blocks.push((pos..end, Block::Quote(quote.clone())));
                    pos = end;
                    start = pos;
                }
            }
        }
        blocks.push((start..pos, Block::Paragraph(paragraph)));
        let theme = cx.theme();
        let selection = theme.selection;
        let caret_color = theme.caret;
        let foreground = theme.foreground;
        let secondary_foreground = theme.muted_foreground;
        let match_bg = Hsla {
            s: 0.1,
            ..selection
        };
        let extensions = MarkdownExtensions::default().plugin(TokenRenderer {
            click: self.token_click.clone(),
            hint: self.token_tooltip.clone(),
        });
        let context = RenderContext::from_app(cx)
            .with_style(TextViewStyle::default().with_paragraph_gap(rems(0.)))
            .with_markdown_extensions(Arc::new(extensions))
            .with_body_font_size(window.rem_size() * 0.875);
        let quote_bounds = Rc::new(RefCell::new(HashMap::new()));
        let mut decorations = Decorations::new();
        let mut ranges = Vec::new();
        let mut children = Vec::new();
        for (index, (range, block)) in blocks.into_iter().enumerate() {
            let key = index as u64;
            let intersects =
                |other: &Range<usize>| range.start < other.end && other.start < range.end;
            let is_quote = matches!(block, Block::Quote(_));
            let child = match block {
                Block::Paragraph(paragraph) => {
                    if let Some((matches, current)) = &search {
                        for (i, found) in matches
                            .iter()
                            .enumerate()
                            .filter(|(_, found)| intersects(found))
                        {
                            let color = if i == *current { selection } else { match_bg };
                            decorations.entry(key).or_default().push((
                                range.start.max(found.start) - range.start
                                    ..range.end.min(found.end) - range.start,
                                color,
                            ));
                        }
                    }
                    if !search_open && intersects(&selected) {
                        let a = range.start.max(selected.start) - range.start;
                        let b = range.end.min(selected.end) - range.start;
                        decorations.entry(key).or_default().push((a..b, selection));
                    }
                    BlockNode::Paragraph(paragraph.with_leaf_key(key))
                        .render_with_id(
                            ("composer-line", index),
                            FlowPosition::at(&[], 0, true),
                            &context,
                            window,
                            cx,
                        )
                        .into_any_element()
                }
                Block::Quote(quote) => {
                    let selected = !search_open && intersects(&selected);
                    let invalid = self.invalid_quotes.contains(&quote.id);
                    let card = self.cards.update(cx, |cards, cx| {
                        cards.card(&quote, selected, invalid, writable, window, cx)
                    });
                    div()
                        .w_full()
                        .min_w_0()
                        .py_1()
                        .child(MeasureQuote {
                            key,
                            bounds: quote_bounds.clone(),
                            child: card,
                        })
                        .into_any_element()
                }
            };
            ranges.push((key, range, is_quote));
            children.push(child);
        }
        let placeholder = draft.is_empty().then(|| t(cx, "composer-placeholder"));
        let frame = Frame {
            child: Some(
                div()
                    .w_full()
                    .min_w_0()
                    .relative()
                    .px(rems(0.625))
                    .pt(rems(0.625))
                    .flex()
                    .flex_col()
                    .children(placeholder.map(|label| {
                        div()
                            .absolute()
                            .top(rems(0.625))
                            .left(rems(0.625))
                            .right(rems(0.625))
                            .line_height(rems(1.25))
                            .truncate()
                            .text_color(secondary_foreground)
                            .child(label)
                    }))
                    .children(children)
                    .into_any_element(),
            ),
            target: Some(self.entity.clone()),
            geometry: geometry.clone(),
            ranges,
            quote_bounds,
            decorations,
            caret,
            caret_color,
            underline: marked.map(|(range, text)| (range, text, foreground)),
        };
        let label = t(cx, "conversation-input");
        let field = div()
            .id("rich-composer")
            .key_context("Input ComposerDocument")
            .track_focus(&focus)
            .aria_label(label)
            .cursor(CursorStyle::IBeam)
            .relative()
            .min_w_0()
            .w_full()
            .min_h(rems(3.125))
            .max_h(rems(10.625))
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .text_sm()
            .line_height(rems(1.25))
            .text_color(foreground)
            .child(frame);
        let cut = !selected.is_empty() && writable;
        let has_selection = !selected.is_empty();
        let context = self
            .input_handlers(field, draft, window, cx)
            .test_support()
            .context_menu(move |menu, _, cx| {
                use gpui_kit::component::input::{Copy, Cut, Paste, SelectAll};
                menu.action_context(focus.clone())
                    .item(
                        PopupMenuItem::new(t(cx, "menu-cut"))
                            .action(Box::new(Cut))
                            .disabled(!cut),
                    )
                    .item(
                        PopupMenuItem::new(t(cx, "menu-copy"))
                            .action(Box::new(Copy))
                            .disabled(!has_selection),
                    )
                    .item(
                        PopupMenuItem::new(t(cx, "menu-paste"))
                            .action(Box::new(Paste))
                            .disabled(!writable),
                    )
                    .separator()
                    .item(PopupMenuItem::new(t(cx, "menu-select-all")).action(Box::new(SelectAll)))
            });
        gpui_kit::component::v_flex()
            .min_w_0()
            .w_full()
            .children(panel)
            .child(
                div()
                    .w_full()
                    .min_w_0()
                    .relative()
                    .rounded_t(cx.theme().radius_2xl() - px(1.))
                    .overflow_hidden()
                    .child(context)
                    .child(gpui_kit::component::scroll::Scrollbar::vertical(&scroll)),
            )
    }
}

impl Surface {
    fn input_handlers(
        self,
        surface: Stateful<Div>,
        draft: Draft,
        _: &mut Window,
        _: &mut App,
    ) -> Stateful<Div> {
        use gpui_kit::component::input as actions;
        let entity = self.entity;
        let paste_handler = self.paste;
        macro_rules! action {
            ($kind:ident, |$state:ident, $window:ident, $cx:ident| $body:expr) => {{
                let entity = entity.clone();
                move |_: &actions::$kind, $window: &mut Window, cx: &mut App| {
                    entity.update(cx, |$state, $cx| $body);
                }
            }};
        }
        let search_owner = entity.clone();
        let replace_owner = entity.clone();
        let select_left = entity.clone();
        let select_right = entity.clone();
        let select_up = entity.clone();
        let select_down = entity.clone();
        let select_edge_start = entity.clone();
        let select_edge_end = entity.clone();
        surface
            .on_action(move |_: &actions::Search, window, cx| {
                search_owner.update(cx, |editor, cx| editor.open_search(false, window, cx))
            })
            .on_action(move |_: &actions::Replace, window, cx| {
                replace_owner.update(cx, |editor, cx| editor.open_search(true, window, cx))
            })
            .on_action(move |_: &gpui_kit::base::actions::SelectLeft, window, cx| {
                select_left.update(cx, |editor, cx| {
                    editor.move_caret(
                        Caret::new(editor.adjacent(Direction::Left, cx)),
                        true,
                        window,
                        cx,
                    )
                });
            })
            .on_action(
                move |_: &gpui_kit::base::actions::SelectRight, window, cx| {
                    select_right.update(cx, |editor, cx| {
                        editor.move_caret(
                            Caret::new(editor.adjacent(Direction::Right, cx)),
                            true,
                            window,
                            cx,
                        )
                    });
                },
            )
            .on_action(move |_: &gpui_kit::base::actions::SelectUp, window, cx| {
                select_up.update(cx, |editor, cx| {
                    editor.vertical(false, true, window, cx);
                });
            })
            .on_action(move |_: &gpui_kit::base::actions::SelectDown, window, cx| {
                select_down.update(cx, |editor, cx| {
                    editor.vertical(true, true, window, cx);
                });
            })
            .on_action(move |_: &actions::SelectToStart, window, cx| {
                select_edge_start.update(cx, |editor, cx| {
                    editor.move_caret(Caret::new(0), true, window, cx)
                });
            })
            .on_action(move |_: &actions::SelectToEnd, window, cx| {
                select_edge_end.update(cx, |editor, cx| {
                    editor.move_caret(Caret::new(editor.value(cx).len()), true, window, cx)
                });
            })
            .role(Role::MultilineTextInput)
            .aria_value(draft.markdown())
            .on_mouse_down(MouseButton::Left, {
                let entity = entity.clone();
                move |event, window, cx| {
                    entity.update(cx, |editor, cx| {
                        editor.focus(window, cx);
                        editor.dragging = true;
                        editor.pointer(event.position, event.modifiers.shift, window, cx);
                    });
                }
            })
            .on_mouse_move({
                let entity = entity.clone();
                move |event, window, cx| {
                    if event.pressed_button == Some(MouseButton::Left) && entity.read(cx).dragging {
                        entity.update(cx, |editor, cx| {
                            editor.pointer(event.position, true, window, cx)
                        });
                    }
                }
            })
            .on_mouse_up(MouseButton::Left, {
                let entity = entity.clone();
                move |_, _, cx| entity.update(cx, |editor, _| editor.dragging = false)
            })
            .on_action(action!(Backspace, |editor, window, cx| editor.erase(
                Direction::Left,
                window,
                cx
            )))
            .on_action(action!(Delete, |editor, window, cx| editor.erase(
                Direction::Right,
                window,
                cx
            )))
            .on_action(action!(MoveLeft, |editor, window, cx| editor.horizontal(
                Direction::Left,
                window,
                cx
            )))
            .on_action(action!(MoveRight, |editor, window, cx| editor.horizontal(
                Direction::Right,
                window,
                cx
            )))
            .on_action(action!(MoveUp, |editor, window, cx| {
                editor.vertical(false, false, window, cx);
            }))
            .on_action(action!(MoveDown, |editor, window, cx| {
                editor.vertical(true, false, window, cx);
            }))
            .on_action(action!(MoveToStart, |editor, window, cx| editor
                .set_selected_range(0..0, window, cx)))
            .on_action(action!(MoveToEnd, |editor, window, cx| {
                let end = editor.value(cx).len();
                editor.set_selected_range(end..end, window, cx);
            }))
            .on_action(action!(MoveToPreviousWord, |editor, window, cx| editor
                .move_word(Direction::Left, false, window, cx)))
            .on_action(action!(MoveToNextWord, |editor, window, cx| editor
                .move_word(Direction::Right, false, window, cx)))
            .on_action(action!(SelectToPreviousWordStart, |editor, window, cx| {
                editor.move_word(Direction::Left, true, window, cx)
            }))
            .on_action(action!(SelectToNextWordEnd, |editor, window, cx| editor
                .move_word(Direction::Right, true, window, cx)))
            .on_action(action!(DeleteToPreviousWordStart, |editor, window, cx| {
                editor.erase_to(editor.word(Direction::Left, cx), window, cx)
            }))
            .on_action(action!(DeleteToNextWordEnd, |editor, window, cx| editor
                .erase_to(editor.word(Direction::Right, cx), window, cx)))
            .on_action(action!(DeleteToBeginningOfLine, |editor, window, cx| {
                let target = editor.geometry.borrow().line_edge(
                    editor.selection.caret,
                    &editor.value(cx),
                    false,
                );
                if let Some(target) = target {
                    editor.erase_to(target.index, window, cx);
                }
            }))
            .on_action(action!(DeleteToEndOfLine, |editor, window, cx| {
                let target = editor.geometry.borrow().line_edge(
                    editor.selection.caret,
                    &editor.value(cx),
                    true,
                );
                if let Some(target) = target {
                    editor.erase_to(target.index, window, cx);
                }
            }))
            .on_action(action!(MoveHome, |editor, window, cx| editor
                .move_line_edge(false, false, window, cx)))
            .on_action(action!(MoveEnd, |editor, window, cx| editor
                .move_line_edge(true, false, window, cx)))
            .on_action(action!(MoveToStartOfLine, |editor, window, cx| editor
                .move_line_edge(false, false, window, cx)))
            .on_action(action!(MoveToEndOfLine, |editor, window, cx| editor
                .move_line_edge(true, false, window, cx)))
            .on_action(action!(SelectToStartOfLine, |editor, window, cx| editor
                .move_line_edge(false, true, window, cx)))
            .on_action(action!(SelectToEndOfLine, |editor, window, cx| editor
                .move_line_edge(true, true, window, cx)))
            .on_action(action!(SelectAll, |editor, window, cx| {
                let end = editor.value(cx).len();
                editor.set_selected_range(0..end, window, cx);
            }))
            .on_action(action!(Undo, |editor, window, cx| editor
                .recall_edit(false, window, cx)))
            .on_action(action!(Redo, |editor, window, cx| editor
                .recall_edit(true, window, cx)))
            .on_action(action!(Copy, |editor, _window, cx| editor.copy(cx)))
            .on_action(action!(Cut, |editor, window, cx| {
                if editor.editable(cx) && !editor.is_composing() {
                    editor.copy(cx);
                    editor.replace(editor.selected_range(), Draft::default(), window, cx);
                }
            }))
            .on_action(action!(ShowCharacterPalette, |_editor, window, _cx| window
                .show_character_palette()))
            .on_action({
                let entity = entity.clone();
                move |_: &actions::Paste, window, cx| {
                    if !entity.read(cx).editable(cx) || entity.read(cx).is_composing() {
                        return;
                    }
                    if let Some(item) = cx.read_from_clipboard()
                        && !paste_handler(&item, window, cx)
                        && let Some(text) = item.text()
                    {
                        entity.update(cx, |editor, cx| {
                            editor.replace(editor.selected_range(), text.into(), window, cx)
                        });
                    }
                }
            })
            .on_action(move |enter: &actions::Enter, window, cx| {
                entity.update(cx, |editor, cx| {
                    if editor.is_composing() || !editor.editable(cx) {
                        return;
                    }
                    if enter.shift {
                        editor.replace(editor.selected_range(), Draft::from("\n"), window, cx);
                    } else {
                        cx.emit(InputEvent::PressEnter {
                            shift: false,
                            secondary: enter.secondary,
                        });
                    }
                });
            })
    }
}

impl Editor {
    fn move_line_edge(
        &mut self,
        end: bool,
        extend: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let target = self
            .geometry
            .borrow()
            .line_edge(self.selection.caret, &self.value(cx), end);
        if let Some(caret) = target {
            self.preferred_x = None;
            let anchor = if extend {
                self.selection.anchor
            } else {
                caret.index
            };
            self.change_selection(Selection { anchor, caret }, window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::home::{layout, panes::tests::setup_initialized};
    use core::prelude::v1::test;
    use gupi_conversation::quotes::{Origin, Selection as QuoteSelection};

    #[gpui_kit::test]
    fn draft_caret_snaps_at_atom_edges_and_keeps_wrap_affinity(cx: &mut TestAppContext) {
        let plain_end = "你好 Latin!".len();
        let mut draft = Draft::from("你好 Latin!\ncompare ");
        let file_start = draft.editing_len();
        draft.push(DraftNode::reference(&InlineToken::new(
            "file:src/editor.rs",
            "@src/editor.rs",
        )));
        let file_end = draft.editing_len();
        draft.push(DraftNode::Text {
            text: " with ".into(),
        });
        let skill_start = draft.editing_len();
        draft.push(DraftNode::reference(&InlineToken::new(
            "skill:review",
            "/skill:review",
        )));
        let skill_end = draft.editing_len();
        let quote_start = skill_end;
        draft.push(DraftNode::quote(QuoteAttachment::new(
            QuoteSelection::new(
                Origin::Message {
                    role: "assistant".into(),
                },
                "Snapshot".into(),
            ),
            "Assistant".into(),
            "Assistant".into(),
            "Comment: ".into(),
        )));
        let quote_end = draft.editing_len();
        draft.push(DraftNode::Text {
            text: "mixed 中文 text wraps here ".repeat(12),
        });
        let (home, visual) = setup_initialized(
            cx,
            layout::LayoutState::default(),
            false,
            |home, window, cx| {
                home.update(cx, |home, cx| {
                    home.state.update(cx, |state, _| {
                        *state
                            .sessions_for_test()
                            .get_mut("empty")
                            .unwrap()
                            .state_for_test() = Some(
                            serde_json::from_value(serde_json::json!({
                                "sessionId": "caret-geometry",
                                "isStreaming": false,
                                "isCompacting": false,
                            }))
                            .unwrap(),
                        );
                    });
                    home.sync(false, window, cx);
                    home.input.update(cx, |editor, cx| {
                        editor.replace_draft(draft, 0..0, window, cx);
                    });
                });
            },
        );
        visual.simulate_resize(size(px(880.), px(760.)));
        for scale in [1., 2.] {
            visual.simulate_scale_factor_change(scale);
            visual.run_until_parked();
            visual.update(|window, cx| {
                window.draw(cx).clear(cx);
                assert_eq!(window.scale_factor(), scale);
                let editor = home.read(cx).input.read(cx);
                let geometry = editor.geometry.borrow();
                let positions = geometry.positions(&editor.value(cx));
                let wrap = positions
                    .windows(2)
                    .find(|pair| {
                        pair[0].0.index == pair[1].0.index && pair[0].1.top() > pair[1].1.top()
                    })
                    .expect("the draft wraps across two visual rows");
                let mut carets = [
                    plain_end,
                    file_start,
                    file_end,
                    skill_start,
                    skill_end,
                    quote_start,
                    quote_end,
                ]
                .map(Caret::new)
                .to_vec();
                carets.extend([wrap[0].0, wrap[1].0]);
                for caret in carets {
                    let (leaf, line_start) = geometry.caret_position(caret).unwrap();
                    let painted = geometry
                        .painted_caret(caret, window.scale_factor())
                        .unwrap();
                    let x = f32::from(painted.left()) * scale;
                    assert_eq!(x.fract(), 0., "{caret:?} at {scale}x");
                    assert!((painted.left() - line_start.x).abs() <= px(0.5 / scale));
                    assert!(painted.size.width * scale >= px(1.));
                    assert_eq!(painted.size.height, leaf.caret_height());
                    let leading = painted.top() - line_start.y;
                    let trailing = line_start.y + leaf.line_height() - painted.bottom();
                    assert!(
                        (leading - trailing).abs() < px(0.001),
                        "{caret:?} at {scale}x"
                    );
                }
            });
        }
    }
}
