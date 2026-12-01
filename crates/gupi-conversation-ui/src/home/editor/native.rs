//! Platform text input uses UTF-16. Draft and layout positions use UTF-8.
use super::*;

fn utf16(text: &str, range: Range<usize>) -> Range<usize> {
    text[..range.start].encode_utf16().count()..text[..range.end].encode_utf16().count()
}

fn bytes(text: &str, range: Range<usize>) -> Range<usize> {
    let offset = |target| {
        let mut units = 0;
        for (index, ch) in text.char_indices() {
            if units >= target {
                return index;
            }
            units += ch.len_utf16();
        }
        text.len()
    };
    offset(range.start)..offset(range.end)
}

impl Editor {
    fn platform_range(&self, text: &str, range: Option<Range<usize>>) -> Range<usize> {
        range
            .map(|range| bytes(text, range))
            .or_else(|| {
                self.composition
                    .as_ref()
                    .map(|marked| marked.marked.clone())
            })
            .unwrap_or_else(|| self.selected_range())
    }
}

impl EntityInputHandler for Editor {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        adjusted: &mut Option<Range<usize>>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<String> {
        let text = self.value(cx);
        let range = bytes(&text, range);
        *adjusted = Some(utf16(&text, range.clone()));
        Some(text[range].to_string())
    }

    fn selected_text_range(
        &mut self,
        ignore_readonly: bool,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        if !ignore_readonly && !self.editable(cx) {
            return None;
        }
        Some(UTF16Selection {
            range: utf16(&self.value(cx), self.selected_range()),
            reversed: self.selection.caret.index < self.selection.anchor,
        })
    }

    fn marked_text_range(&self, _: &mut Window, cx: &mut Context<Self>) -> Option<Range<usize>> {
        Some(utf16(
            &self.value(cx),
            self.composition.as_ref()?.marked.clone(),
        ))
    }

    fn unmark_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(marked) = self.composition.take() {
            self.record(marked.before);
            self.write(marked.rendered, self.selection, window, cx);
        }
    }

    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.editable(cx) {
            return;
        }
        let range = self.platform_range(&self.value(cx), range);
        if let Some(marked) = self.composition.take() {
            let mut draft = marked.rendered;
            let end = range.start + text.len();
            draft.replace(range, Draft::from(text));
            self.record(marked.before);
            self.write(draft, Selection::at(end), window, cx);
        } else {
            self.replace(range, Draft::from(text), window, cx);
        }
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        selected: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.editable(cx) {
            return;
        }
        if text.is_empty() && self.is_composing() {
            self.cancel_composition(cx);
            self.reset_caret(true, window, cx);
            window.notify_text_input_changed(&self.focus);
            return;
        }
        let range = self.platform_range(&self.value(cx), range);
        let Some(mut draft) = self.displayed(cx).cloned() else {
            return;
        };
        let before = self
            .composition
            .take()
            .map(|marked| marked.before)
            .or_else(|| self.edit(cx));
        let Some(before) = before else { return };
        let start = range.start;
        let end = start + text.len();
        draft.replace(range, Draft::from(text));
        self.composition = Some(Composition {
            before,
            rendered: draft,
            marked: start..end,
        });
        let selection = selected.map_or_else(
            || Selection::at(end),
            |range| {
                let range = bytes(text, range);
                Selection {
                    anchor: start + range.start,
                    caret: Caret::new(start + range.end),
                }
            },
        );
        self.change_selection(selection, window, cx);
        window.notify_text_input_changed(&self.focus);
    }

    fn bounds_for_range(
        &mut self,
        range: Range<usize>,
        _: Bounds<Pixels>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let offset = bytes(&self.value(cx), range).start;
        let caret = if offset == self.cursor() {
            self.selection.caret
        } else {
            Caret::new(offset)
        };
        self.geometry.borrow().caret(caret)
    }

    fn character_index_for_point(
        &mut self,
        position: Point<Pixels>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<usize> {
        let index = self.geometry.borrow().hit(position)?.index;
        let text = self.value(cx);
        Some(text[..index.min(text.len())].encode_utf16().count())
    }

    fn set_selected_text_range(
        &mut self,
        utf16: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = bytes(&self.value(cx), utf16);
        self.set_selected_range(range, window, cx);
    }

    fn text_length_utf16(&mut self, _: &mut Window, cx: &mut Context<Self>) -> Option<usize> {
        Some(self.value(cx).encode_utf16().count())
    }

    fn accepts_text_input(&self, _: &mut Window, cx: &mut Context<Self>) -> bool {
        self.editable(cx)
    }
}
