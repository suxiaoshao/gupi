//! Native editing of the document owned by the selected conversation.
mod actions;
mod blink;
mod layout;
mod native;
mod search;

use self::layout::Geometry;
use gpui_kit::base::text::editor_host::Caret;
use gpui_kit::component::input::{InlineToken, InputEvent};
use gpui_kit::*;
use gupi_conversation::conversation::ConversationState;
use gupi_conversation::draft::{Draft, DraftNode};
use std::{
    cell::{Cell, RefCell},
    ops::Range,
    rc::Rc,
};
use unicode_segmentation::UnicodeSegmentation as _;

pub(super) use layout::Surface;
pub(super) use search::init;

#[derive(Clone, Copy, Default)]
struct Selection {
    anchor: usize,
    caret: Caret,
}
impl Selection {
    fn at(index: usize) -> Self {
        Self {
            anchor: index,
            caret: Caret::new(index),
        }
    }

    fn range(self) -> Range<usize> {
        self.anchor.min(self.caret.index)..self.anchor.max(self.caret.index)
    }
}

#[derive(Clone)]
struct Edit {
    draft: Draft,
    selection: Selection,
}

struct Composition {
    before: Edit,
    rendered: Draft,
    marked: Range<usize>,
}

pub struct Editor {
    state: Entity<ConversationState>,
    key: Option<String>,
    selection: Selection,
    current: Draft,
    focus: FocusHandle,
    pub(super) frame_focus: FocusHandle,
    pub(super) frame_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    caret_visible: bool,
    caret_timer: Option<Task<()>>,
    _caret_subscriptions: Vec<Subscription>,
    history: Vec<Edit>,
    future: Vec<Edit>,
    composition: Option<Composition>,
    geometry: Rc<RefCell<Geometry>>,
    dragging: bool,
    preferred_x: Option<Pixels>,
    readonly: bool,
    scroll: ScrollHandle,
    search: Option<Entity<search::Panel>>,
}

impl EventEmitter<InputEvent> for Editor {}

impl Editor {
    pub(super) fn new(
        state: Entity<ConversationState>,
        key: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let current = key
            .as_ref()
            .and_then(|key| state.read(cx).sessions().get(key))
            .map(|session| session.document().clone())
            .unwrap_or_default();
        let end = current.editing_len();
        let focus = cx.focus_handle();
        let frame_focus = cx.focus_handle();
        let mut caret_subscriptions = Self::observe_caret(&focus, window, cx);
        caret_subscriptions.extend([
            cx.on_focus_in(&frame_focus, window, |_, _, cx| cx.notify()),
            cx.on_focus_out(&frame_focus, window, |_, _, _, cx| cx.notify()),
        ]);
        Self {
            state,
            key,
            selection: Selection::at(end),
            current,
            focus,
            frame_focus,
            frame_bounds: Rc::default(),
            caret_visible: true,
            caret_timer: None,
            _caret_subscriptions: caret_subscriptions,
            history: Vec::new(),
            future: Vec::new(),
            composition: None,
            geometry: Default::default(),
            dragging: false,
            preferred_x: None,
            readonly: false,
            scroll: ScrollHandle::new(),
            search: None,
        }
    }

    pub fn document<'a>(&self, cx: &'a App) -> Option<&'a Draft> {
        let key = self.key.as_ref()?;
        self.state
            .read(cx)
            .sessions()
            .get(key)
            .map(|session| session.document())
    }

    fn displayed<'a>(&'a self, cx: &'a App) -> Option<&'a Draft> {
        self.composition
            .as_ref()
            .map(|marked| &marked.rendered)
            .or_else(|| self.document(cx))
    }

    pub fn value(&self, cx: &App) -> String {
        self.displayed(cx)
            .map_or_else(String::new, Draft::editing_text)
    }

    pub fn selected_range(&self) -> Range<usize> {
        self.selection.range()
    }

    pub fn cursor(&self) -> usize {
        self.selection.caret.index
    }

    pub fn is_composing(&self) -> bool {
        self.composition.is_some()
    }

    pub(super) fn has_pointer_selection(&self) -> bool {
        self.dragging
    }

    pub fn focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
    }

    pub(super) fn editable(&self, cx: &App) -> bool {
        !self.readonly
            && self
                .key
                .as_ref()
                .and_then(|key| self.state.read(cx).sessions().get(key))
                .is_some_and(|s| s.can_edit_draft() && s.pending_ui().is_empty())
    }

    pub(super) fn set_readonly(&mut self, readonly: bool, window: &Window, cx: &mut Context<Self>) {
        if self.readonly != readonly {
            self.readonly = readonly;
            if readonly {
                self.cancel_composition(cx);
            }
            self.reset_caret(false, window, cx);
            cx.notify();
        }
    }

    pub(super) fn sync_external(
        &mut self,
        draft: Draft,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.current == draft {
            return false;
        }
        self.selection = Selection::at(draft.editing_len());
        self.current = draft;
        self.composition = None;
        self.history.clear();
        self.future.clear();
        self.geometry.borrow_mut().clear();
        self.reset_caret(true, window, cx);
        window.notify_text_input_changed(&self.focus);
        self.refresh_search(cx);
        cx.notify();
        true
    }

    pub(super) fn anchor_at(&self, index: usize) -> Option<Bounds<Pixels>> {
        self.geometry.borrow().caret(Caret::new(index))
    }

    #[cfg(test)]
    pub(super) fn range_to_bounds(&self, range: &Range<usize>) -> Option<Bounds<Pixels>> {
        let geometry = self.geometry.borrow();
        let start = geometry.caret(Caret::new(range.start))?;
        let end = geometry.caret(Caret::upstream(range.end))?;
        Some(start.union(&end))
    }

    pub(super) fn remove_quote(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(draft) = self.document(cx) else {
            return;
        };
        let mut start = 0;
        for node in draft.nodes() {
            let end = start + node.editing_len();
            if matches!(node, DraftNode::Quote { quote, .. } if quote.id == id) {
                self.replace(start..end, Draft::default(), window, cx);
                return;
            }
            start = end;
        }
    }

    fn change_selection(
        &mut self,
        selection: Selection,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.selection = selection;
        self.reset_caret(true, window, cx);
        window.notify_text_selection_changed(&self.focus);
        self.reveal(selection.caret, window, cx);
        cx.notify();
    }

    pub fn set_selected_range(
        &mut self,
        range: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let text = self.value(cx);
        let start = text.floor_char_boundary(range.start.min(text.len()));
        let end = text.floor_char_boundary(range.end.min(text.len()));
        self.preferred_x = None;
        self.change_selection(
            Selection {
                anchor: start,
                caret: Caret::new(end),
            },
            window,
            cx,
        );
    }

    fn edit(&self, cx: &App) -> Option<Edit> {
        Some(Edit {
            draft: self.document(cx)?.clone(),
            selection: self.selection,
        })
    }

    fn write(
        &mut self,
        draft: Draft,
        selection: Selection,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.current = draft.clone();
        if let Some(key) = &self.key {
            self.state
                .update(cx, |state, cx| state.set_document(key, draft, cx));
        }
        self.selection = selection;
        self.preferred_x = None;
        self.reset_caret(true, window, cx);
        window.notify_text_input_changed(&self.focus);
        self.refresh_search(cx);
        self.reveal(selection.caret, window, cx);
        cx.emit(InputEvent::Change);
        cx.notify();
    }

    fn record(&mut self, previous: Edit) {
        if self.history.len() == 100 {
            self.history.remove(0);
        }
        self.history.push(previous);
        self.future.clear();
    }

    pub(super) fn replace_draft(
        &mut self,
        draft: Draft,
        selection: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(before) = self.edit(cx) else { return };
        if !self.editable(cx) {
            return;
        }
        if before.draft != draft {
            self.record(before);
        }
        self.write(
            draft,
            Selection {
                anchor: selection.start,
                caret: Caret::new(selection.end),
            },
            window,
            cx,
        );
    }

    pub(super) fn replace(
        &mut self,
        range: Range<usize>,
        replacement: Draft,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(mut draft) = self.document(cx).cloned() else {
            return;
        };
        let end = range.start + replacement.editing_len();
        draft.replace(range, replacement);
        self.replace_draft(draft, end..end, window, cx);
    }

    pub fn set_value(
        &mut self,
        value: impl Into<Draft>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let draft = value.into();
        let end = draft.editing_len();
        self.replace_draft(draft, end..end, window, cx);
    }

    pub(crate) fn insert_token(
        &mut self,
        range: Range<usize>,
        token: InlineToken,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut replacement = Draft::default();
        if token.text().contains(['\n', '\r']) || token.label().contains(['\n', '\r']) {
            replacement = Draft::from(token.text().as_ref());
        } else {
            replacement.push(DraftNode::reference(&token));
        }
        self.replace(range, replacement, window, cx);
    }

    pub(super) fn insert_quote(
        &mut self,
        quote: gupi_conversation::quotes::QuoteAttachment,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.editable(cx) || self.is_composing() {
            return false;
        }
        let mut replacement = Draft::default();
        replacement.push(DraftNode::quote(quote));
        let pos = self.cursor();
        self.replace(pos..pos, replacement, window, cx);
        true
    }

    pub(super) fn edit_quote(
        &mut self,
        id: &str,
        comment: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(mut draft) = self.document(cx).cloned() else {
            return false;
        };
        if !self.editable(cx)
            || !draft.set_comment(
                id,
                comment,
                &gupi_settings::i18n::t(cx, "quote-comment-prefix"),
            )
        {
            return false;
        }
        let mut end = 0;
        for node in draft.nodes() {
            end += node.editing_len();
            if matches!(node, DraftNode::Quote { quote, .. } if quote.id == id) {
                break;
            }
        }
        self.replace_draft(draft, end..end, window, cx);
        true
    }

    fn recall_edit(&mut self, redo: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_composing() || !self.editable(cx) {
            return;
        }
        let Some(current) = self.edit(cx) else { return };
        let (from, to) = if redo {
            (&mut self.future, &mut self.history)
        } else {
            (&mut self.history, &mut self.future)
        };
        if let Some(edit) = from.pop() {
            to.push(current);
            self.write(edit.draft, edit.selection, window, cx);
        }
    }

    fn cancel_composition(&mut self, cx: &mut Context<Self>) {
        if let Some(composition) = self.composition.take() {
            self.selection = composition.before.selection;
            cx.notify();
        }
    }

    fn adjacent(&self, direction: Direction, cx: &App) -> usize {
        let text = self.value(cx);
        let ix = self.cursor().min(text.len());
        match direction {
            Direction::Left => text[..ix]
                .grapheme_indices(true)
                .next_back()
                .map_or(0, |(offset, _)| offset),
            Direction::Right => text[ix..]
                .graphemes(true)
                .next()
                .map_or(ix, |grapheme| ix + grapheme.len()),
        }
    }

    fn erase(&mut self, direction: Direction, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_composing() {
            return;
        }
        let range = self.selected_range();
        let range = if range.is_empty() {
            let adjacent = self.adjacent(direction, cx);
            adjacent.min(range.start)..adjacent.max(range.end)
        } else {
            range
        };
        self.replace(range, Draft::default(), window, cx);
    }

    fn horizontal(&mut self, direction: Direction, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_composing() {
            return;
        }
        let range = self.selected_range();
        let next = match direction {
            Direction::Left if !range.is_empty() => range.start,
            Direction::Right if !range.is_empty() => range.end,
            _ => self.adjacent(direction, cx),
        };
        self.set_selected_range(next..next, window, cx);
    }

    pub(super) fn vertical(
        &mut self,
        down: bool,
        extend: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.is_composing() {
            return false;
        }
        let text = self.value(cx);
        let next = self.geometry.borrow().vertical(
            self.selection.caret,
            &text,
            down,
            &mut self.preferred_x,
        );
        let Some(caret) = next else { return false };
        self.move_caret(caret, extend, window, cx);
        cx.stop_propagation();
        true
    }

    fn pointer(
        &mut self,
        position: Point<Pixels>,
        extend: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let caret = self.geometry.borrow().hit(position);
        if let Some(caret) = caret {
            self.preferred_x = None;
            let anchor = if extend {
                self.selection.anchor
            } else {
                caret.index
            };
            self.change_selection(Selection { anchor, caret }, window, cx);
        }
    }

    fn copy(&mut self, cx: &mut Context<Self>) {
        let selection = self.selected_range();
        if !selection.is_empty()
            && let Some(draft) = self.displayed(cx)
        {
            cx.write_to_clipboard(ClipboardItem::new_string(
                draft.edit_slice(selection).markdown(),
            ));
        }
    }
}

impl Focusable for Editor {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

#[derive(Clone, Copy)]
enum Direction {
    Left,
    Right,
}
