//! Editing actions shared by keyboard, pointer, and menu paths.
use super::*;

impl Editor {
    pub(super) fn move_caret(
        &mut self,
        caret: Caret,
        extend: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let anchor = if extend {
            self.selection.anchor
        } else {
            caret.index
        };
        self.change_selection(Selection { anchor, caret }, window, cx);
    }

    pub(super) fn reveal(&mut self, caret: Caret, window: &mut Window, cx: &mut Context<Self>) {
        let owner = cx.weak_entity();
        window.on_next_frame(move |window, cx| {
            _ = owner.update(cx, |editor, cx| {
                let Some(caret) = editor.geometry.borrow().caret(caret) else {
                    return;
                };
                let viewport = editor.scroll.bounds();
                if viewport.size.height <= px(0.) {
                    return;
                }
                let scroll_y = if caret.bottom() > viewport.bottom() {
                    viewport.bottom() - caret.bottom()
                } else if caret.top() < viewport.top() {
                    viewport.top() - caret.top()
                } else {
                    return;
                };
                editor
                    .scroll
                    .set_offset(editor.scroll.offset() + point(px(0.), scroll_y));
                window.refresh();
                cx.notify();
            });
        });
    }

    pub(super) fn word(&self, direction: Direction, cx: &App) -> usize {
        let value = self.value(cx);
        let index = self.cursor();
        let word = |part: &str| {
            part.chars()
                .any(|ch| ch.is_alphanumeric() || ch == '_' || ch == '\u{fffc}')
        };
        match direction {
            Direction::Left => value[..index]
                .split_word_bound_indices()
                .rev()
                .find(|&(_, part)| word(part))
                .map_or(0, |(offset, _)| offset),
            Direction::Right => value[index..]
                .split_word_bound_indices()
                .find(|&(_, part)| word(part))
                .map_or(value.len(), |(offset, part)| index + offset + part.len()),
        }
    }

    pub(super) fn move_word(
        &mut self,
        direction: Direction,
        extend: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.is_composing() {
            let offset = self.word(direction, cx);
            self.preferred_x = None;
            self.move_caret(Caret::new(offset), extend, window, cx);
        }
    }

    pub(super) fn erase_to(&mut self, target: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_composing() {
            return;
        }
        let selection = self.selected_range();
        let range = if selection.is_empty() {
            self.cursor().min(target)..self.cursor().max(target)
        } else {
            selection
        };
        self.replace(range, Draft::default(), window, cx);
    }
}
