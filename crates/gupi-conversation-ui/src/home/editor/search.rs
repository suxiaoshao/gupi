//! Draft search uses plain text ranges and leaves atomic nodes intact.
use super::*;
use gpui_kit::base::input::{Rope, SearchMatcher};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{
    Enter, Escape, IndentInline, Input, InputState, OutdentInline, Replace, Search,
};
use gpui_kit::component::{
    ActiveTheme, Disableable, IconName, Selectable, Sizable, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gupi_settings::i18n::t;

pub(in crate::home) fn init(cx: &mut App) {
    let mac = cx.platform_info().is_mac();
    cx.bind_keys([
        KeyBinding::new("escape", Escape, Some("ComposerSearch")),
        KeyBinding::new(
            if mac { "cmd-f" } else { "ctrl-f" },
            Search,
            Some("ComposerSearch"),
        ),
        KeyBinding::new(
            if mac { "cmd-shift-f" } else { "ctrl-h" },
            Replace,
            Some("ComposerSearch"),
        ),
    ]);
}

pub(super) struct Panel {
    owner: WeakEntity<Editor>,
    query: Entity<InputState>,
    replacement: Entity<InputState>,
    matcher: SearchMatcher,
    ranges: Vec<Range<usize>>,
    index: usize,
    case_sensitive: bool,
    replace: bool,
    open: bool,
    _subscription: Subscription,
}

impl Panel {
    fn new(owner: WeakEntity<Editor>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let query = cx.new(|cx| InputState::new(window, cx).placeholder(t(cx, "composer-find")));
        let replacement =
            cx.new(|cx| InputState::new(window, cx).placeholder(t(cx, "composer-replace")));
        let subscription =
            cx.subscribe_in(&query, window, |this, _, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::Change) {
                    this.update_query(window, cx);
                }
            });
        Self {
            owner,
            query,
            replacement,
            matcher: SearchMatcher::new(),
            ranges: Vec::new(),
            index: 0,
            case_sensitive: false,
            replace: false,
            open: false,
            _subscription: subscription,
        }
    }

    fn show(
        &mut self,
        replace: bool,
        selected: &str,
        draft: &Draft,
        anchor: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open = true;
        self.replace |= replace;
        self.query.update(cx, |input, cx| {
            if !selected.is_empty() {
                input.set_value(selected, window, cx);
            }
            input.focus(window, cx);
            input.select_all(window, cx);
        });
        self.recompute(draft, Some(anchor), cx);
    }

    fn recompute(&mut self, draft: &Draft, anchor: Option<usize>, cx: &mut Context<Self>) {
        if !self.open {
            return;
        }
        let query = self.query.read(cx).value();
        self.matcher.update_query(&query, !self.case_sensitive);
        self.matcher.update(&Rope::from_str(&draft.editing_text()));
        let old = anchor
            .or_else(|| self.ranges.get(self.index).map(|range| range.start))
            .unwrap_or(0);
        let matches = self.matcher.matched_ranges();
        self.ranges.clear();
        let mut start = 0;
        let mut remaining = matches.iter().peekable();
        for node in draft.nodes() {
            let end = start + node.editing_len();
            while let Some(range) = remaining.next_if(|range| range.start < end) {
                if matches!(node, DraftNode::Text { .. }) && range.end <= end {
                    self.ranges.push(range.clone());
                }
            }
            start = end;
        }
        self.index =
            self.ranges.partition_point(|range| range.start < old) % self.ranges.len().max(1);
        cx.notify();
    }

    fn update_query(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let draft = self.owner.read_with(cx, |editor, cx| {
            editor.document(cx).cloned().unwrap_or_default()
        });
        if let Ok(draft) = draft {
            self.recompute(&draft, None, cx);
            self.reveal(window, cx);
        }
    }

    fn step(&mut self, previous: bool, window: &mut Window, cx: &mut Context<Self>) {
        let count = self.ranges.len();
        if count > 0 {
            self.index = (self.index + if previous { count - 1 } else { 1 }) % count;
            self.reveal(window, cx);
        }
    }

    fn reveal(&self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(range) = self.ranges.get(self.index) {
            let caret = Caret::new(range.start);
            _ = self
                .owner
                .update(cx, |editor, cx| editor.reveal(caret, window, cx));
        }
        cx.notify();
    }

    fn replace(&self, all: bool, window: &mut Window, cx: &mut Context<Self>) {
        let ranges = if all {
            self.ranges.clone()
        } else {
            self.ranges.get(self.index).cloned().into_iter().collect()
        };
        let Ok(Some(before)) = self
            .owner
            .read_with(cx, |editor, cx| editor.document(cx).cloned())
        else {
            return;
        };
        let value = self.replacement.read(cx).value().to_string();
        let owner = self.owner.clone();
        window.defer(cx, move |window, cx| {
            _ = owner.update(cx, |editor, cx| {
                if ranges.is_empty() || !editor.editable(cx) {
                    return;
                }
                if editor.document(cx) != Some(&before) {
                    return;
                }
                let mut draft = before;
                let caret = ranges[0].start + value.len();
                for range in ranges.into_iter().rev() {
                    draft.replace(range, Draft::from(value.as_str()));
                }
                editor.replace_draft(draft, caret..caret, window, cx);
            });
        });
    }

    fn toggle_replace(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let editable = self
            .owner
            .read_with(cx, |editor, cx| editor.editable(cx))
            .unwrap_or(false);
        if editable {
            self.replace = !self.replace;
            let target = if self.replace {
                &self.replacement
            } else {
                &self.query
            };
            target.focus_handle(cx).focus(window, cx);
            cx.notify();
        }
    }

    fn cycle_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.replace {
            return cx.propagate();
        }
        let query = self.query.focus_handle(cx);
        let replace = self.replacement.focus_handle(cx);
        let target = if query.is_focused(window) {
            replace
        } else {
            query
        };
        target.focus(window, cx);
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open = false;
        self.replace = false;
        _ = self.owner.update(cx, |editor, cx| {
            editor.focus(window, cx);
            cx.notify();
        });
        cx.notify();
    }
}

impl Render for Panel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let matches = self.ranges.len();
        let count = if matches == 0 {
            "0/0".to_owned()
        } else {
            format!("{}/{matches}", self.index + 1)
        };
        let editable = self
            .owner
            .read_with(cx, |editor, cx| editor.editable(cx))
            .unwrap_or(false);
        let tint = cx.theme().muted_foreground;
        let button = |id, icon, label: String| {
            Button::new(id)
                .ghost()
                .xsmall()
                .icon(icon)
                .tooltip(label.clone())
                .accessibility_label(label)
        };
        v_flex()
            .id("composer-search-panel")
            .occlude()
            .key_context("ComposerSearch")
            .on_action(cx.listener(|this, _: &Escape, window, cx| this.close(window, cx)))
            .on_action(cx.listener(|this, action: &Enter, window, cx| {
                if this.replace && this.replacement.focus_handle(cx).is_focused(window) {
                    this.replace(false, window, cx);
                } else {
                    this.step(action.shift, window, cx);
                }
            }))
            .on_action(
                cx.listener(|this, _: &IndentInline, window, cx| this.cycle_focus(window, cx)),
            )
            .on_action(
                cx.listener(|this, _: &OutdentInline, window, cx| this.cycle_focus(window, cx)),
            )
            .on_action(cx.listener(|this, _: &Search, window, cx| {
                this.query.update(cx, |input, cx| {
                    input.focus(window, cx);
                    input.select_all(window, cx);
                });
            }))
            .on_action(cx.listener(|this, _: &Replace, window, cx| {
                this.toggle_replace(window, cx);
            }))
            .w_full()
            .gap_1()
            .px(rems(0.625))
            .py_2()
            .rounded_t(cx.theme().radius_2xl() - px(1.))
            .bg(cx.theme().popover)
            .border_b_1()
            .border_color(cx.theme().border)
            .child(
                h_flex()
                    .w_full()
                    .items_start()
                    .gap_2()
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap_1()
                            .child(
                                Input::new(&self.query)
                                    .small()
                                    .focus_bordered(false)
                                    .shadow_none()
                                    .w_full()
                                    .aria_label(t(cx, "composer-find"))
                                    .suffix(
                                        button(
                                            "case-sensitive",
                                            IconName::CaseSensitive,
                                            t(cx, "composer-match-case"),
                                        )
                                        .selected(self.case_sensitive)
                                        .on_click(
                                            cx.listener(|this, _, window, cx| {
                                                this.case_sensitive = !this.case_sensitive;
                                                this.update_query(window, cx);
                                            }),
                                        ),
                                    ),
                            )
                            .when(self.replace && editable, |column| {
                                column.child(
                                    Input::new(&self.replacement)
                                        .small()
                                        .focus_bordered(false)
                                        .shadow_none()
                                        .w_full()
                                        .aria_label(t(cx, "composer-replace")),
                                )
                            }),
                    )
                    .child(
                        v_flex()
                            .flex_none()
                            .gap_1()
                            .child(
                                h_flex()
                                    .h_6()
                                    .gap_2()
                                    .items_center()
                                    .when(editable, |row| {
                                        row.child(
                                            button(
                                                "replace-mode",
                                                IconName::Replace,
                                                t(cx, "composer-replace"),
                                            )
                                            .selected(self.replace)
                                            .on_click(
                                                cx.listener(|this, _, window, cx| {
                                                    this.toggle_replace(window, cx);
                                                }),
                                            ),
                                        )
                                    })
                                    .child(
                                        button(
                                            "previous",
                                            IconName::ChevronLeft,
                                            t(cx, "conversation-find-previous"),
                                        )
                                        .disabled(matches == 0)
                                        .on_click(
                                            cx.listener(|this, _, window, cx| {
                                                this.step(true, window, cx)
                                            }),
                                        ),
                                    )
                                    .child(
                                        button(
                                            "next",
                                            IconName::ChevronRight,
                                            t(cx, "conversation-find-next"),
                                        )
                                        .disabled(matches == 0)
                                        .on_click(
                                            cx.listener(|this, _, window, cx| {
                                                this.step(false, window, cx)
                                            }),
                                        ),
                                    )
                                    .child(
                                        div()
                                            .text_sm()
                                            .flex_1()
                                            .min_w_10()
                                            .text_color(tint)
                                            .child(count),
                                    )
                                    .child(
                                        button(
                                            "close",
                                            IconName::Close,
                                            t(cx, "conversation-find-close"),
                                        )
                                        .on_click(
                                            cx.listener(|this, _, window, cx| {
                                                this.close(window, cx)
                                            }),
                                        ),
                                    ),
                            )
                            .when(self.replace && editable, |column| {
                                column.child(
                                    h_flex()
                                        .gap_2()
                                        .child(
                                            Button::new("replace-one")
                                                .small()
                                                .label(t(cx, "composer-replace"))
                                                .disabled(matches == 0)
                                                .on_click(cx.listener(|this, _, window, cx| {
                                                    this.replace(false, window, cx)
                                                })),
                                        )
                                        .child(
                                            Button::new("replace-all")
                                                .small()
                                                .label(t(cx, "composer-replace-all"))
                                                .disabled(matches == 0)
                                                .on_click(cx.listener(|this, _, window, cx| {
                                                    this.replace(true, window, cx)
                                                })),
                                        ),
                                )
                            }),
                    ),
            )
    }
}

impl Editor {
    pub(in crate::home) fn search_open(&self, cx: &App) -> bool {
        self.search
            .as_ref()
            .is_some_and(|panel| panel.read(cx).open)
    }

    pub(super) fn open_search(
        &mut self,
        replace: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.is_composing() {
            return;
        }
        let Some(draft) = self.document(cx).cloned() else {
            return;
        };
        let selection = self.selected_range();
        let selected = draft.edit_slice(selection.clone());
        let text = if let [DraftNode::Text { text }] = selected.nodes() {
            text.as_str()
        } else {
            ""
        };
        let owner = cx.weak_entity();
        let panel = self
            .search
            .get_or_insert_with(|| cx.new(|cx| Panel::new(owner, window, cx)));
        panel.update(cx, |panel, cx| {
            panel.show(replace, text, &draft, selection.start, window, cx)
        });
        cx.notify();
    }

    pub(super) fn search_view(&self, cx: &App) -> Option<Entity<Panel>> {
        self.search.clone().filter(|panel| panel.read(cx).open)
    }

    pub(super) fn search_ranges<'a>(&self, cx: &'a App) -> Option<(&'a [Range<usize>], usize)> {
        self.search
            .as_ref()
            .map(|panel| panel.read(cx))
            .filter(|panel| panel.open)
            .map(|panel| (panel.ranges.as_slice(), panel.index))
    }

    pub(super) fn refresh_search(&self, cx: &mut Context<Self>) {
        if let Some(panel) = self.search_view(cx) {
            panel.update(cx, |panel, cx| panel.recompute(&self.current, None, cx));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::home::panes::tests::setup_initialized;
    use gpui_kit::test::TestWindowExt as _;
    use gupi_conversation::quotes::{Origin, QuoteAttachment, Selection};
    use std::prelude::v1::test;

    #[gpui_kit::test]
    fn replace_all_changes_only_prose_in_a_composer_draft(cx: &mut TestAppContext) {
        let (home, visual) =
            setup_initialized(cx, Default::default(), false, |home, window, cx| {
                home.update(cx, |home, cx| {
                    let state = home.state().clone();
                    state.update(cx, |state, cx| {
                        let session = state.sessions_for_test().get_mut("empty").unwrap();
                        *session.state_for_test() = Some(serde_json::from_value(serde_json::json!({
                        "sessionId": "draft-search", "isStreaming": false, "isCompacting": false
                    })).unwrap());
                        gupi_conversation::conversation::test_support::notify_session("empty", cx);
                    });
                    let mut original = Draft::from("needle ");
                    original.push(DraftNode::reference(&InlineToken::new(
                        "file",
                        "@needle.txt",
                    )));
                    original.push(DraftNode::quote(QuoteAttachment::new(
                        Selection::new(
                            Origin::Message {
                                role: "assistant".into(),
                            },
                            "needle snapshot".into(),
                        ),
                        "needle source".into(),
                        "needle source".into(),
                        "Comment: ".into(),
                    )));
                    original.append(Draft::from(" needle"));
                    let editor = home.input().clone();
                    state.update(cx, |state, cx| state.set_document("empty", original, cx));
                    editor.focus_handle(cx).focus(window, cx);
                });
            });
        visual.run_until_parked();
        visual.simulate_keystrokes("secondary-f");
        visual.simulate_input("needle");
        visual.run_until_parked();
        visual.update(|window, cx| {
            assert!(home.read(cx).input().read(cx).search_open(cx));
            window.click("replace-mode", cx);
        });
        visual.run_until_parked();
        visual.simulate_input("changed");
        visual.update(|window, cx| window.click("replace-all", cx));
        visual.run_until_parked();
        visual.simulate_keystrokes("escape");
        visual.run_until_parked();
        visual.update(|window, cx| {
            let editor = home.read(cx).input().read(cx);
            assert!(editor.focus_handle(cx).is_focused(window));
            let draft = editor.document(cx).unwrap();
            assert_eq!(draft.editing_text(), "changed \u{fffc}\u{fffc} changed");
            assert!(draft.nodes().iter().any(|node| {
                node.token()
                    .is_some_and(|token| token.text().as_ref() == "@needle.txt")
            }));
            assert_eq!(
                draft.quotes().next().unwrap().selection.text,
                "needle snapshot"
            );
        });
    }
}
