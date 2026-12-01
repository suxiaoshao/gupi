//! Pi's Up/Down history recall for the conversation composer.
use super::*;
use gupi_conversation::draft::Draft;
use std::ops::Range;

actions!(gupi, [PreviousInput, NextInput]);

pub(super) fn init(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new(
            "up",
            PreviousInput,
            Some("GupiComposer > Input && ComposerDocument"),
        ),
        KeyBinding::new(
            "down",
            NextInput,
            Some("GupiComposer > Input && ComposerDocument"),
        ),
    ]);
}

pub(super) struct Browse {
    /// Distance from the newest entry.
    back: usize,
    shown: String,
    draft: Draft,
    selection: Range<usize>,
}

impl HomeView {
    fn recall_target(&self, cx: &App) -> Option<String> {
        let key = self.shown_key.clone()?;
        let input = self.input.read(cx);
        (input.editable(cx) && !input.is_composing() && input.selected_range().is_empty())
            .then_some(key)
    }
    pub(super) fn previous_input(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(key) = self.recall_target(cx) else {
            return cx.propagate();
        };
        if self
            .input
            .update(cx, |input, cx| input.vertical(false, false, window, cx))
        {
            return;
        }
        let history_len = self.state.read(cx).sessions()[&key].input_history().len();
        let browse = self.views[&key].input_browse.as_ref();
        let input = self.input.read(cx);
        let recall = input.document(cx).is_none_or(Draft::is_empty)
            || browse.is_some()
            || input.cursor() == 0;
        if !recall {
            self.input
                .update(cx, |input, cx| input.set_selected_range(0..0, window, cx));
            return;
        }
        let back = browse.map_or(0, |browse| browse.back + 1);
        if back >= history_len {
            return;
        }
        if browse.is_none() {
            let Some(draft) = input.document(cx).cloned() else {
                return;
            };
            let selection = input.selected_range();
            self.views.get_mut(&key).unwrap().input_browse = Some(Browse {
                back,
                shown: String::new(),
                draft,
                selection,
            });
        }
        self.show_input(&key, back, true, window, cx);
    }
    pub(super) fn next_input(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(key) = self.recall_target(cx) else {
            return cx.propagate();
        };
        if self
            .input
            .update(cx, |input, cx| input.vertical(true, false, window, cx))
        {
            return;
        }
        let Some(back) = self.views[&key].input_browse.as_ref().map(|b| b.back) else {
            let end = self.input.read(cx).value(cx).len();
            self.input.update(cx, |input, cx| {
                input.set_selected_range(end..end, window, cx)
            });
            return;
        };
        if back == 0 {
            let browse = self
                .views
                .get_mut(&key)
                .unwrap()
                .input_browse
                .take()
                .unwrap();
            self.input.update(cx, |input, cx| {
                input.replace_draft(browse.draft, browse.selection, window, cx);
            });
            return;
        }
        self.show_input(&key, back - 1, false, window, cx);
    }
    fn show_input(
        &mut self,
        key: &str,
        back: usize,
        older: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let history = self.state.read(cx).sessions()[key].input_history();
        let text = history[history.len() - 1 - back].clone();
        let browse = self
            .views
            .get_mut(key)
            .unwrap()
            .input_browse
            .as_mut()
            .unwrap();
        browse.back = back;
        browse.shown = text.clone();
        let draft = Draft::from_recorded(&text);
        let caret = if older { 0 } else { draft.editing_len() };
        self.slash.recalled(&text);
        self.input.update(cx, |input, cx| {
            input.replace_draft(draft, caret..caret, window, cx);
        });
    }
    /// Editing recalled text leaves history browsing, as in Pi.
    pub(super) fn input_edited(&mut self, key: &str, text: &str) {
        if let Some(view) = self.views.get_mut(key)
            && view
                .input_browse
                .as_ref()
                .is_some_and(|browse| browse.shown != text)
        {
            view.input_browse = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::base::input::InlineToken;
    use gpui_kit::test::TestWindowExt as _;
    use gupi_conversation::conversation::Session;
    use gupi_conversation::session_catalog::SessionInfo;
    use serde_json::json;
    use std::prelude::v1::test;

    fn session(key: &str, texts: &[&str]) -> Session {
        let mut session = Session::new(
            SessionInfo::new(Default::default(), key.into(), Default::default()),
            String::new(),
        );
        *session.state_for_test() = Some(
            serde_json::from_value(
                json!({"sessionId":key,"isStreaming":false,"isCompacting":false}),
            )
            .unwrap(),
        );
        session.replace_entries_for_test(pi_rpc::protocol::Entries {
            entries: texts.iter().enumerate().map(|(i, text)| serde_json::from_value(json!({
                "type":"message", "id":i.to_string(), "parentId":i.checked_sub(1).map(|i|i.to_string()),
                "timestamp":"2026-10-25T00:00:00Z", "message":{"role":"user", "content":text}
            })).unwrap()).collect(),
            leaf_id: texts.len().checked_sub(1).map(|i|i.to_string()),
        });
        session
    }
    fn mount(cx: &mut TestAppContext) -> (Entity<HomeView>, &mut VisualTestContext) {
        super::super::panes::tests::setup_initialized(
            cx,
            layout::LayoutState::default(),
            false,
            |home, window, cx| {
                home.update(cx, |home, cx| {
                    home.state.update(cx, |state, _| {
                        state
                            .sessions_for_test()
                            .insert("empty".into(), session("empty", &["older", "/latest"]));
                        state
                            .sessions_for_test()
                            .insert("other".into(), session("other", &["other session"]));
                    });
                    home.sync(false, window, cx);
                    home.input.focus_handle(cx).focus(window, cx);
                });
            },
        )
    }
    #[gpui_kit::test]
    fn recall_preserves_rich_draft_undo_and_session_ownership(cx: &mut TestAppContext) {
        let (home, visual) = mount(cx);
        let original = visual.update(|window, cx| {
            home.update(cx, |home, cx| {
                home.input.update(cx, |input, cx| {
                    input.set_value("draft ", window, cx);
                    input.insert_token(6..6, InlineToken::new("file", "@keep.rs"), window, cx);
                    input.set_selected_range(0..0, window, cx);
                });
                home.input.read(cx).document(cx).unwrap().clone()
            })
        });
        visual.run_until_parked();
        visual.simulate_keystrokes("up");
        visual.run_until_parked();
        visual.update(|_, cx| {
            assert_eq!(home.read(cx).input.read(cx).value(cx), "/latest");
            assert!(home.read(cx).command_panel.is_none());
        });
        visual.simulate_keystrokes("secondary-z");
        visual.run_until_parked();
        visual.update(|_, cx| {
            assert_eq!(
                home.read(cx).input.read(cx).document(cx).unwrap().clone(),
                original
            )
        });
        visual.simulate_keystrokes("up");
        visual.run_until_parked();
        // The other session must neither inherit the browse index nor overwrite it.
        visual.update(|window, cx| {
            home.update(cx, |home, cx| {
                home.state
                    .update(cx, |state, cx| state.select_existing("other", cx));
                home.sync(false, window, cx);
                home.input.focus_handle(cx).focus(window, cx);
            })
        });
        visual.simulate_keystrokes("up");
        visual.run_until_parked();
        visual.update(|_, cx| assert_eq!(home.read(cx).input.read(cx).value(cx), "other session"));
        visual.update(|window, cx| {
            home.update(cx, |home, cx| {
                home.state
                    .update(cx, |state, cx| state.select_existing("empty", cx));
                home.sync(false, window, cx);
                home.input.focus_handle(cx).focus(window, cx);
                let end = home.input.read(cx).value(cx).len();
                home.input.update(cx, |input, cx| {
                    input.set_selected_range(end..end, window, cx)
                });
            })
        });
        visual.simulate_keystrokes("down");
        visual.run_until_parked();
        visual.update(|_, cx| {
            let home = home.read(cx);
            assert_eq!(home.input.read(cx).document(cx).unwrap().clone(), original);
            assert_eq!(home.input.read(cx).selected_range(), 0..0);
            assert_eq!(
                home.state.read(cx).sessions()["empty"].document(),
                &original
            );
        });
    }
    #[gpui_kit::test]
    fn arrows_respect_visual_rows_and_editing_leaves_history(cx: &mut TestAppContext) {
        let (home, visual) = mount(cx);
        visual.update(|window, cx| {
            home.update(cx, |home, cx| {
                home.input.update(cx, |input, cx| {
                    input.set_value("wrapped words ".repeat(100), window, cx);
                    let end = input.value(cx).len();
                    input.set_selected_range(end..end, window, cx);
                });
            })
        });
        visual.update(|window, cx| {
            window.render_frame(cx);
        });
        visual.simulate_keystrokes("up");
        visual.run_until_parked();
        visual.update(|window, cx| {
            home.update(cx, |home, cx| {
                assert!(home.views["empty"].input_browse.is_none());
                assert!(home.input.read(cx).value(cx).starts_with("wrapped words"));
                home.input.update(cx, |input, cx| {
                    input.set_value("  ", window, cx);
                    input.set_selected_range(2..2, window, cx);
                });
            })
        });
        // Spaces are a nonempty draft: first Up goes to its beginning.
        visual.simulate_keystrokes("up");
        visual.run_until_parked();
        visual.update(|_, cx| {
            assert_eq!(home.read(cx).input.read(cx).value(cx), "  ");
            assert_eq!(home.read(cx).input.read(cx).selected_range(), 0..0);
        });
        visual.simulate_keystrokes("up up up");
        visual.run_until_parked();
        visual.update(|_, cx| assert_eq!(home.read(cx).input.read(cx).value(cx), "older"));
        visual.simulate_input("edit ");
        visual.run_until_parked();
        visual.update(|_, cx| assert!(home.read(cx).views["empty"].input_browse.is_none()));
        visual.simulate_keystrokes("down");
        visual.run_until_parked();
        visual.update(|_, cx| {
            let input = home.read(cx).input.read(cx);
            assert_eq!(input.value(cx), "edit older");
            assert_eq!(
                input.selected_range(),
                input.value(cx).len()..input.value(cx).len()
            );
        });
    }
}
