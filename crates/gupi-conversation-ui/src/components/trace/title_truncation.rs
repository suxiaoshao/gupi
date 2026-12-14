use std::rc::Rc;

use gpui_kit::{
    App, AvailableSpace, Div, IntoElement as _, SharedString, StyledText, TextLayout, Window, size,
};

type TruncationCallback = dyn Fn(bool, &mut Window, &mut App);

pub(super) struct TruncationObserver(Rc<TruncationCallback>);

#[derive(PartialEq, Eq)]
struct Result {
    source: SharedString,
    truncated: bool,
}

impl TruncationObserver {
    pub(super) fn new(callback: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        Self(Rc::new(callback))
    }

    pub(super) fn observe(
        self,
        title: Div,
        source: SharedString,
        layout: Option<TextLayout>,
    ) -> Div {
        title.on_children_prepainted(move |bounds, window, cx| {
            let Some(bounds) = bounds.first() else { return };
            let truncated = if let Some(layout) = &layout {
                layout.text() != source.as_ref()
            } else {
                // Kit's ShimmerText uses StyledText under the inherited title style
                // but keeps its layout private. Measure with the width actually
                // allocated to the shimmer, including shrinkage beside metadata.
                let text = StyledText::new(source.clone());
                let layout = text.layout().clone();
                text.into_any_element().layout_as_root(
                    size(
                        AvailableSpace::Definite(bounds.size.width),
                        AvailableSpace::MaxContent,
                    ),
                    window,
                    cx,
                );
                layout.text() != source.as_ref()
            };

            let result = Result {
                source: source.clone(),
                truncated,
            };
            let changed = window.with_global_id("trace-title-truncation".into(), |id, window| {
                window.with_element_state(id, |previous: Option<Result>, _| {
                    (previous.as_ref() != Some(&result), result)
                })
            });
            if changed {
                let callback = self.0.clone();
                window.defer(cx, move |window, cx| callback(truncated, window, cx));
            }
        })
    }
}
