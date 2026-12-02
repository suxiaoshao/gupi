use crate::features::temporary::TemporaryView;
use gpui_kit::AppContext;
use gpui_kit::TestAppContext;
use gpui_kit::component::Root;
use gpui_kit::px;
use gpui_kit::size;
use gupi_conversation::conversation::ConversationState;
use gupi_conversation::conversation::Session;
use gupi_conversation::session_catalog::SessionInfo;
use gupi_settings::config::AppLanguage;

#[gpui_kit::test]
fn temporary_page_tab_search_and_recreation_preserve_the_draft(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::app::init_capability_hosts(cx);
        app_theme::init(cx);
        gupi_settings::theme::init(cx);
        gupi_settings::i18n::apply(AppLanguage::Chinese, cx);
        gupi_pi_runtime::init(cx);
        crate::app::temporary::init(cx);
        cx.set_global(gupi_settings::layout::LayoutState::default());
    });
    let state = cx.new(|cx| ConversationState::temporary("unused-pi".into(), cx));
    state.update(cx, |state, _| {
        let mut session = Session::new(
            {
                let mut info = SessionInfo::new(Default::default(), "first".into(), "/tmp".into());
                info.name = Some("Alpha".into());
                info.activity = "1".into();
                info
            },
            "draft".into(),
        );
        *session.state_for_test() = Some(
            serde_json::from_value(serde_json::json!({"sessionId":"fixture", "isStreaming":false,"isCompacting":false}))
                .unwrap(),
        );
        state.sessions_for_test().insert("first".into(), session);
        let mut hidden = fixture_session("standby");
        hidden.set_internal_for_test(true);
        state.sessions_for_test().insert("standby".into(), hidden);
        *state.selected_for_test() = Some("first".into());
    });
    for suffix in [" one", " two"] {
        let (_, visual) = cx.add_window_view(|window, cx| {
            let view = cx.new(|cx| TemporaryView::new(state.clone(), window, cx));
            view.update(cx, |view, cx| view.focus_search(window, cx));
            Root::new(view, window, cx)
        });
        visual.simulate_resize(size(px(960.), px(620.)));
        visual.update(|window, _| window.activate_window());
        visual.run_until_parked();
        visual.update(|window, cx| {
            use gpui_kit::test::TestWindowExt as _;
            assert!(window.try_find("temporary-session-first").is_some());
            assert!(window.try_find("temporary-session-standby").is_none());
            state.update(cx, |_, cx| {
                gupi_conversation::conversation::test_support::notify_session("standby", cx)
            });
        });
        visual.run_until_parked();
        visual.update(|window, _| {
            use gpui_kit::test::TestWindowExt as _;
            assert!(
                window.try_find("temporary-session-standby").is_none(),
                "incremental projection must not insert an internal standby row"
            );
        });
        visual.simulate_input("no-match");
        visual.update(|_, cx| assert_eq!(state.read(cx).selected().as_deref(), Some("first")));
        visual.simulate_keystrokes("tab");
        visual.dispatch_action(gpui_kit::component::input::MoveToEnd);
        visual.simulate_input(suffix);
        visual.run_until_parked();
        visual.update(|_, cx| {
            assert!(
                state
                    .read(cx)
                    .current()
                    .unwrap()
                    .draft()
                    .text()
                    .ends_with(suffix),
                "actual draft: {:?}",
                state.read(cx).current().unwrap().draft()
            )
        });
        visual.simulate_keystrokes("tab");
        visual.simulate_input(" still-searching");
        visual.update(|window, cx| {
            assert!(
                !state
                    .read(cx)
                    .current()
                    .unwrap()
                    .draft()
                    .text()
                    .contains("searching")
            );
            window.remove_window();
        });
        visual.run_until_parked();
    }
    state.read_with(cx, |state, _| {
        assert_eq!(
            state.current().unwrap().draft().text().as_ref(),
            "draft one two"
        );
        assert!(!state.current().unwrap().has_instance());
    });
}

fn init_interactions(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::app::init_capability_hosts(cx);
        app_theme::init(cx);
        gupi_settings::theme::init(cx);
        gupi_settings::i18n::apply(AppLanguage::Chinese, cx);
        gupi_pi_runtime::init(cx);
        crate::app::temporary::init(cx);
        crate::app::temporary::make_visible_for_test(cx);
        gupi_settings::keybindings::apply(&Default::default(), cx);
        cx.set_global(gupi_settings::layout::LayoutState::default());
    });
}
#[gpui_kit::test]
async fn workspace_recovery_buttons_follow_file_access_and_reset_without_a_dialog(
    cx: &mut TestAppContext,
) {
    use gpui_kit::component::WindowExt as _;
    use gpui_kit::test::{TestAppContextExt as _, TestWindowExt as _};
    use gupi_conversation_ui::home::HomeView;
    use std::time::Duration;

    init_interactions(cx);
    cx.executor().allow_parking();
    cx.update(|cx| {
        gpui_tokio::init(cx);
        crate::app::notifications::init(cx);
        cx.set_reduce_motion(true);
    });
    for (blocked, sidebar_visible) in [(false, true), (false, false), (true, true)] {
        cx.update(|cx| {
            let mut layout = gupi_settings::layout::LayoutState::default();
            layout.sidebar_visible = sidebar_visible;
            cx.set_global(layout);
        });
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("conversations.toml");
        let damaged = b"[[drafts";
        if blocked {
            // Reading a directory as a file fails on every supported platform.
            std::fs::create_dir(&path).unwrap();
        } else {
            std::fs::write(&path, damaged).unwrap();
        }
        let state = cx.new(|cx| ConversationState::with_workspace_file_for_test(path.clone(), cx));
        let window = cx.open_window(size(px(960.), px(620.)), |window, cx| {
            window.activate_window();
            let home = cx.new(|cx| HomeView::with_state(state, window, cx));
            home.update(cx, |home, cx| {
                home.set_notification_visible(true, window, cx)
            });
            Root::new(home, window, cx)
        });
        let trigger = "workspace-recovery-trigger";
        cx.wait_for(window.into(), Duration::from_secs(2), |window, _| {
            window.try_find(trigger).is_some()
        })
        .await;
        cx.update_window(window.into(), |_, window, cx| {
            assert!(window.find(trigger).visible());
            assert_eq!(
                window.try_find("titlebar-new-conversation").is_none(),
                sidebar_visible
            );
            assert!(window.try_find("workspace-recovery-details").is_none());
            window.click(trigger, cx);
        })
        .unwrap();
        let action = if blocked {
            "locate-workspace-file"
        } else {
            "backup-and-reset-workspace"
        };
        cx.wait_for(window.into(), Duration::from_secs(2), |window, _| {
            window.try_find(action).is_some()
        })
        .await;
        if blocked {
            cx.update_window(window.into(), |_, window, cx| {
                assert!(window.find(action).visible());
                assert!(window.try_find("backup-and-reset-workspace").is_none());
                assert!(window.notifications(cx).is_empty());
                window.remove_window();
            })
            .unwrap();
            assert!(path.is_dir());
        } else {
            cx.update_window(window.into(), |_, window, cx| {
                window.click(action, cx);
                assert!(!window.has_active_dialog(cx));
            })
            .unwrap();
            cx.wait_for(window.into(), Duration::from_secs(2), |window, _| {
                window.try_find("locate-workspace-backup").is_some()
            })
            .await;
            cx.update_window(window.into(), |_, window, _| {
                assert!(window.try_find(trigger).is_none());
                assert!(window.try_find("workspace-recovery-details").is_none());
                assert_eq!(
                    window.find("locate-workspace-backup").label(),
                    Some("在文件夹中显示")
                );
                window.remove_window();
            })
            .unwrap();
            let backup = std::fs::read_dir(directory.path())
                .unwrap()
                .flatten()
                .find(|entry| {
                    let name = entry.file_name();
                    let name = name.to_string_lossy();
                    name.starts_with("conversations-backup-") && name.ends_with(".toml")
                })
                .expect("backup created by the recovery button");
            assert_eq!(std::fs::read(backup.path()).unwrap(), damaged);
        }
    }
}

fn fixture_session(name: &str) -> Session {
    let mut session = Session::new(
        {
            let mut info = SessionInfo::new(Default::default(), name.into(), "/tmp".into());
            info.name = Some(name.into());
            info
        },
        String::new(),
    );
    // A detached in-memory fixture must never launch a real Pi process.
    *session.binding_for_test() = 1;
    *session.state_for_test() = Some(
        serde_json::from_value(
            serde_json::json!({"sessionId":name,"isStreaming":false,"isCompacting":false}),
        )
        .unwrap(),
    );
    session
}
fn answer(session: &mut Session, text: &str) {
    session.live_for_test().push(gupi_conversation::history::DisplayMessage::new(
        "answer".into(),
        serde_json::json!({"role":"assistant","stopReason":"stop","content":[{"type":"thinking","thinking":"private reasoning"},{"type":"text","text":text}]}),
    ));
    *session.content_revision_for_test() += 1;
}

#[gpui_kit::test]
fn response_failure_keeps_transcript_without_reconnect_action(cx: &mut TestAppContext) {
    use gpui_kit::test::TestWindowExt;
    init_interactions(cx);
    let state = cx.new(|cx| ConversationState::temporary("unused-pi".into(), cx));
    state.update(cx, |state, _| {
        let mut session = fixture_session("failed-response");
        session.receive_message_for_test(
            "message_end",
            &serde_json::json!({
                "message": {"role":"assistant", "timestamp":1, "content":[],
                    "stopReason":"error", "errorMessage":"Insufficient account funds"}
            }),
        );
        state
            .sessions_for_test()
            .insert("failed-response".into(), session);
        *state.selected_for_test() = Some("failed-response".into());
    });
    let (_, visual) = cx.add_window_view(|window, cx| {
        let view = cx.new(|cx| TemporaryView::new(state.clone(), window, cx));
        Root::new(view, window, cx)
    });
    visual.simulate_resize(size(px(960.), px(620.)));
    visual.run_until_parked();
    visual.update(|window, cx| {
        window.render_frame(cx);
        assert!(window.try_find("retry-session").is_none());
        let session = state.read(cx).current().unwrap();
        assert_eq!(
            session.activity(),
            gupi_conversation::conversation::Activity::Failed
        );
        assert_eq!(
            session.messages(None)[0].value["errorMessage"],
            "Insufficient account funds"
        );
    });
    visual.update(|_, cx| {
        state.update(cx, |state, cx| {
            *state
                .sessions_for_test()
                .get_mut("failed-response")
                .unwrap()
                .error_for_test() = Some(gupi_conversation::conversation::SessionError::Runtime(
                format!(
                    "Pi connection closed: /{}session.jsonl",
                    "long-path-without-spaces/".repeat(80)
                ),
            ));
            gupi_conversation::conversation::test_support::notify_session("failed-response", cx);
        });
    });
    visual.run_until_parked();
    visual.update(|window, cx| {
        window.render_frame(cx);
        assert!(window.try_find("retry-session").is_some());
        let details = window.find("runtime-details");
        assert_eq!(details.expanded(), Some(false));
        window.click("runtime-details", cx);
        assert_eq!(window.find("runtime-details").expanded(), Some(true));
        // Long diagnostics scroll independently instead of growing the composer.
        let raw = window
            .find((gpui_kit::ElementId::from("runtime-details"), "content"))
            .bounds();
        assert!(raw.size.height <= window.rem_size() * 12.);
        // Focus remains on the disclosure, so keyboard activation can close it.
        window.press("enter", cx);
        assert_eq!(window.find("runtime-details").expanded(), Some(false));
        state.update(cx, |state, cx| {
            let mut session = fixture_session("failed-load");
            answer(&mut session, "retained answer");
            *session.core_read_for_test() =
                gupi_conversation::conversation::test_support::CoreRead::Failed(format!(
                    "Permission denied: /{}session.jsonl",
                    "long-path-without-spaces/".repeat(80)
                ));
            state
                .sessions_for_test()
                .insert("failed-load".into(), session);
            *state.selected_for_test() = Some("failed-load".into());
            gupi_conversation::conversation::test_support::notify_session("failed-load", cx);
        });
    });
    visual.simulate_resize(size(px(480.), px(340.)));
    visual.run_until_parked();
    visual.update(|window, cx| {
        window.render_frame(cx);
        window.click("conversation-load-failed", cx);
        let raw = window
            .find((
                gpui_kit::ElementId::from("conversation-load-failed"),
                "content",
            ))
            .bounds();
        let reconnect = window.find("retry-messages").bounds();
        let composer = window.find("conversation-composer").bounds();
        assert!(raw.size.height <= window.rem_size() * 12.);
        assert!(raw.bottom() <= reconnect.top());
        assert!(reconnect.bottom() <= composer.top());
    });
}

#[gpui_kit::test]
fn temporary_new_reuses_unsent_draft_and_navigation_handles_more_than_nine(
    cx: &mut TestAppContext,
) {
    init_interactions(cx);
    let state = cx.new(|cx| ConversationState::temporary("unused-pi".into(), cx));
    state.update(cx, |state, cx| {
        for i in 0..12 {
            let key = format!("session-{i:02}");
            let mut session = fixture_session(&key);
            if i == 0 {
                *session.draft_for_test() = "preserve this draft".into();
                // A healthy draft still preparing its first connection can be
                // reused. Keep preparation pending without launching Pi.
                *session.binding_for_test() = 0;
                *session.core_read_for_test() =
                    gupi_conversation::conversation::test_support::CoreRead::CheckingFile {
                        _task: cx.spawn(async |_, _| std::future::pending().await),
                    };
            } else {
                answer(&mut session, "complete");
            }
            state.sessions_for_test().insert(key, session);
        }
        *state.selected_for_test() = Some("session-01".into());
    });
    let (_, visual) = cx.add_window_view(|window, cx| {
        let view = cx.new(|cx| TemporaryView::new(state.clone(), window, cx));
        view.update(cx, |view, cx| view.focus_search(window, cx));
        Root::new(view, window, cx)
    });
    visual.simulate_resize(size(px(960.), px(620.)));
    visual.run_until_parked();
    visual.simulate_keystrokes("secondary-9");
    visual.update(|_, cx| assert_eq!(state.read(cx).selected().as_deref(), Some("session-11")));
    visual.simulate_keystrokes("secondary-2");
    visual.update(|_, cx| assert_eq!(state.read(cx).selected().as_deref(), Some("session-01")));
    visual.simulate_keystrokes("secondary-n");
    visual.run_until_parked();
    visual.update(|_, cx| {
        let state = state.read(cx);
        assert_eq!(state.selected().as_deref(), Some("session-00"));
        assert_eq!(
            state.current().unwrap().draft().text().as_ref(),
            "preserve this draft"
        );
        assert_eq!(state.sessions().len(), 12);
    });
    visual.simulate_keystrokes("secondary-n");
    visual.update(|_, cx| assert_eq!(state.read(cx).sessions().len(), 12));
}

#[gpui_kit::test]
fn temporary_new_skips_failed_and_exited_drafts(cx: &mut TestAppContext) {
    init_interactions(cx);
    let state = cx.new(|cx| ConversationState::temporary("unused-pi".into(), cx));
    state.update(cx, |state, cx| {
        let mut failed = fixture_session("failed");
        *failed.binding_for_test() = 0;
        *failed.error_for_test() = Some(gupi_conversation::conversation::SessionError::Runtime(
            "Pi failed to start".into(),
        ));
        *failed.draft_for_test() = "keep failed draft".into();
        state.sessions_for_test().insert("failed".into(), failed);
        state
            .sessions_for_test()
            .insert("exited".into(), fixture_session("exited"));
        let mut read_failed = fixture_session("read-failed");
        *read_failed.binding_for_test() = 0;
        *read_failed.core_read_for_test() =
            gupi_conversation::conversation::test_support::CoreRead::Failed(
                "Cannot prepare workspace".into(),
            );
        state
            .sessions_for_test()
            .insert("read-failed".into(), read_failed);

        let mut healthy = fixture_session("healthy");
        *healthy.binding_for_test() = 0;
        *healthy.draft_for_test() = "keep healthy draft".into();
        *healthy.core_read_for_test() =
            gupi_conversation::conversation::test_support::CoreRead::CheckingFile {
                _task: cx.spawn(async |_, _| std::future::pending().await),
            };
        state.sessions_for_test().insert("healthy".into(), healthy);

        for selected in ["failed", "exited", "read-failed"] {
            *state.selected_for_test() = Some(selected.into());
            state.new_or_reuse(None, cx);
            assert_eq!(state.selected().as_deref(), Some("healthy"));
            assert_eq!(state.sessions().len(), 4);
            assert_eq!(
                state.current().unwrap().draft().text().as_ref(),
                "keep healthy draft"
            );
        }

        state.sessions_for_test().remove("healthy");
        *state.selected_for_test() = Some("exited".into());
        state.new_or_reuse(None, cx);
        let replacement = state.selected().clone().unwrap();
        assert!(replacement.starts_with("draft-"));
        assert_eq!(state.sessions().len(), 4);
        assert_eq!(
            state.sessions()["failed"].draft().text().as_ref(),
            "keep failed draft"
        );
        assert!(state.sessions()[&replacement].core_read().running());
        // Cancel preparation before it touches disk or starts a process.
        state
            .sessions_for_test()
            .get_mut(&replacement)
            .unwrap()
            .reset_reads_for_test();
    });
}

#[gpui_kit::test]
fn temporary_actions_filter_copy_and_restore_focus_without_sending(cx: &mut TestAppContext) {
    use gpui_kit::ClipboardItem;
    init_interactions(cx);
    let state = cx.new(|cx| ConversationState::temporary("unused-pi".into(), cx));
    state.update(cx, |state, _| {
        let mut session = fixture_session("first");
        answer(&mut session, "final answer");
        state.sessions_for_test().insert("first".into(), session);
        *state.selected_for_test() = Some("first".into());
    });
    let (_, visual) = cx.add_window_view(|window, cx| {
        let view = cx.new(|cx| TemporaryView::new(state.clone(), window, cx));
        view.update(cx, |view, cx| view.focus_search(window, cx));
        Root::new(view, window, cx)
    });
    visual.simulate_resize(size(px(960.), px(620.)));
    visual.run_until_parked();
    visual.simulate_keystrokes("secondary-k");
    visual.run_until_parked();
    visual.simulate_input("copy");
    visual.run_until_parked();
    visual.simulate_keystrokes("enter");
    visual.run_until_parked();
    visual.update(|_, cx| {
        assert_eq!(
            cx.read_from_clipboard()
                .and_then(|item| item.text())
                .as_deref(),
            Some("final answer")
        )
    });
    visual.update(|_, cx| cx.write_to_clipboard(ClipboardItem::new_string("sentinel".into())));
    visual.simulate_keystrokes("secondary-k");
    visual.simulate_keystrokes("secondary-enter");
    visual.run_until_parked();
    visual.update(|_, cx| {
        assert_eq!(
            cx.read_from_clipboard()
                .and_then(|item| item.text())
                .as_deref(),
            Some("final answer")
        )
    });
    // Escape must dismiss the action panel, not stop/hide the window.
    visual.simulate_keystrokes("secondary-k");
    visual.simulate_keystrokes("escape");
    visual.run_until_parked();
    visual.simulate_keystrokes("tab");
    visual.update(|_, cx| cx.write_to_clipboard(ClipboardItem::new_string("sentinel".into())));
    visual.simulate_keystrokes("shift-enter");
    visual.update(|_, cx| {
        assert_eq!(
            cx.read_from_clipboard().and_then(|i| i.text()).as_deref(),
            Some("sentinel")
        )
    });
    // Whitespace-only composer: Enter copies the final answer; no external
    // target exists in this fixture, so the UI stays open with a fallback notice.
    visual.simulate_keystrokes("enter");
    visual.run_until_parked();
    visual.update(|_, cx| {
        assert_eq!(
            cx.read_from_clipboard().and_then(|i| i.text()).as_deref(),
            Some("final answer")
        );
        assert!(!state.read(cx).current().unwrap().has_instance());
    });
    visual.simulate_input("follow up");
    visual.update(|_, cx| cx.write_to_clipboard(ClipboardItem::new_string("sentinel".into())));
    visual.simulate_keystrokes("enter");
    visual.update(|_, cx| {
        assert_eq!(
            cx.read_from_clipboard().and_then(|i| i.text()).as_deref(),
            Some("sentinel")
        )
    });
}

#[test]
fn temporary_return_requires_successful_final_text_and_no_pending_input() {
    let mut session = fixture_session("first");
    answer(&mut session, "answer");
    assert_eq!(session.completed_answer().as_deref(), Some("answer"));
    session.live_for_test()[0].value_mut()["stopReason"] = "toolUse".into();
    assert!(session.completed_answer().is_none());
    session.live_for_test()[0].value_mut()["stopReason"] = "aborted".into();
    assert!(session.completed_answer().is_none());
    session.live_for_test()[0].value_mut()["stopReason"] = "stop".into();
    session.live_for_test()[0].value_mut()["content"] = serde_json::json!([{"type":"text","text":"progress"},{"type":"thinking","thinking":"private"},{"type":"text","text":"final"}]);
    session.live_for_test()[0].final_answer_part = Some(2);
    assert_eq!(session.completed_answer().as_deref(), Some("final"));
    *session.pending_count_for_test() = 1;
    assert!(session.completed_answer().is_none());
    *session.pending_count_for_test() = 0;
    *session.draft_for_test() = "  \n".into();
    assert!(session.composer_empty());
    session.mark_attachment_read_for_test();
    assert!(!session.composer_empty());
}

#[gpui_kit::test]
fn temporary_composing_text_and_attachments_never_trigger_return(cx: &mut TestAppContext) {
    use gpui_kit::ClipboardItem;
    use gpui_kit::EntityInputHandler;
    use gupi_conversation_ui::home::HomeView;
    init_interactions(cx);
    let state = cx.new(|cx| ConversationState::temporary("unused-pi".into(), cx));
    state.update(cx, |state, _| {
        let mut session = fixture_session("first");
        answer(&mut session, "final answer");
        state.sessions_for_test().insert("first".into(), session);
        *state.selected_for_test() = Some("first".into());
    });
    let mut home = None;
    let (_, visual) = cx.add_window_view(|window, cx| {
        let view = cx.new(|cx| HomeView::with_state(state.clone(), window, cx));
        home = Some(view.clone());
        Root::new(view, window, cx)
    });
    visual.run_until_parked();
    let home = home.unwrap();
    visual.update(|window, cx| {
        cx.write_to_clipboard(ClipboardItem::new_string("sentinel".into()));
        let input = home.read(cx).input().clone();
        input.update(cx, |input, cx| {
            input.replace_and_mark_text_in_range(None, " ", Some(0..1), window, cx)
        });
        home.update(cx, |home, cx| home.submit_or_paste(false, window, cx));
        assert_eq!(
            cx.read_from_clipboard().and_then(|i| i.text()).as_deref(),
            Some("sentinel")
        );
        input.update(cx, |input, cx| {
            input.unmark_text(window, cx);
            input.set_value("", window, cx);
        });
        state.update(cx, |state, _| {
            state
                .sessions_for_test()
                .get_mut("first")
                .unwrap()
                .attachments_for_test()
                .push(gupi_conversation::attachments::Attachment::file(
                    "/tmp/fixture.txt".into(),
                    0,
                ))
        });
        home.update(cx, |home, cx| home.submit_or_paste(false, window, cx));
        assert_eq!(
            cx.read_from_clipboard().and_then(|i| i.text()).as_deref(),
            Some("sentinel")
        );
    });
}

#[gpui_kit::test]
fn temporary_panel_switches_stop_hide_and_honors_rebound_shortcuts(cx: &mut TestAppContext) {
    use gpui_kit::ClipboardItem;
    use gupi_settings::commands::Kind;
    use gupi_settings::keybindings;
    init_interactions(cx);
    let state = cx.new(|cx| ConversationState::temporary("unused-pi".into(), cx));
    state.update(cx, |state, _| {
        let mut session = fixture_session("first");
        answer(&mut session, "final answer");
        state.sessions_for_test().insert("first".into(), session);
        *state.selected_for_test() = Some("first".into());
    });
    let (_, visual) = cx.add_window_view(|window, cx| {
        let view = cx.new(|cx| TemporaryView::new(state.clone(), window, cx));
        view.update(cx, |view, cx| view.focus_search(window, cx));
        Root::new(view, window, cx)
    });
    visual.simulate_resize(size(px(960.), px(620.)));
    visual.simulate_keystrokes("secondary-k");
    visual.run_until_parked();
    assert!(visual.debug_bounds("temporary-action-hide").is_some());
    assert!(visual.debug_bounds("temporary-action-stop").is_none());
    visual.update(|_, cx| {
        state.update(cx, |state, cx| {
            *state
                .sessions_for_test()
                .get_mut("first")
                .unwrap()
                .pending_count_for_test() = 1;
            cx.notify();
        })
    });
    visual.run_until_parked();
    assert!(visual.debug_bounds("temporary-action-stop").is_some());
    assert!(visual.debug_bounds("temporary-action-hide").is_none());
    visual.simulate_keystrokes("escape");
    visual.update(|_, cx| {
        state.update(cx, |state, cx| {
            *state
                .sessions_for_test()
                .get_mut("first")
                .unwrap()
                .pending_count_for_test() = 0;
            cx.notify();
        });
        let overrides = keybindings::Overrides::from([
            ("temporary_paste".into(), "ctrl-alt-v".into()),
            ("temporary_copy".into(), "ctrl-alt-c".into()),
            ("temporary_trash".into(), "ctrl-alt-d".into()),
            ("stop".into(), "ctrl-alt-s".into()),
        ]);
        for (id, value) in &overrides {
            assert!(
                keybindings::validate(id, value, &overrides, cx).is_ok(),
                "{id}"
            );
        }
        keybindings::apply(&overrides, cx);
        assert!(!keybindings::uses_enter(Kind::PasteAnswer, cx));
        cx.write_to_clipboard(ClipboardItem::new_string("sentinel".into()));
    });
    visual.simulate_keystrokes("enter");
    visual.simulate_keystrokes("secondary-enter");
    visual.run_until_parked();
    visual.update(|_, cx| {
        assert_eq!(
            cx.read_from_clipboard().and_then(|i| i.text()).as_deref(),
            Some("sentinel")
        )
    });
    visual.simulate_keystrokes("tab");
    visual.simulate_keystrokes("enter");
    visual.run_until_parked();
    visual.update(|_, cx| {
        assert_eq!(
            cx.read_from_clipboard().and_then(|i| i.text()).as_deref(),
            Some("sentinel")
        )
    });
    visual.simulate_keystrokes("ctrl-alt-v");
    visual.run_until_parked();
    visual.update(|_, cx| {
        assert_eq!(
            cx.read_from_clipboard().and_then(|i| i.text()).as_deref(),
            Some("final answer")
        );
        cx.write_to_clipboard(ClipboardItem::new_string("sentinel".into()));
    });
    visual.simulate_keystrokes("secondary-k");
    visual.simulate_keystrokes("ctrl-alt-c");
    visual.run_until_parked();
    visual.update(|_, cx| {
        assert_eq!(
            cx.read_from_clipboard().and_then(|i| i.text()).as_deref(),
            Some("final answer")
        );
        keybindings::apply(
            &keybindings::Overrides::from([
                ("temporary_paste".into(), String::new()),
                ("temporary_copy".into(), String::new()),
            ]),
            cx,
        );
        cx.write_to_clipboard(ClipboardItem::new_string("sentinel".into()));
    });
    visual.simulate_keystrokes("ctrl-alt-v");
    visual.simulate_keystrokes("ctrl-alt-c");
    visual.simulate_keystrokes("enter");
    visual.run_until_parked();
    visual.update(|_, cx| {
        assert_eq!(
            cx.read_from_clipboard().and_then(|i| i.text()).as_deref(),
            Some("sentinel")
        )
    });
}

#[gpui_kit::test]
fn user_message_images_are_compact_separate_and_open_preview(cx: &mut TestAppContext) {
    use base64::Engine as _;
    use base64::engine::general_purpose::STANDARD;
    use gpui_kit::InputEvent as _;
    use gpui_kit::SharedString;
    use gpui_kit::test::TestWindowExt;
    use gupi_conversation::history::DisplayMessage;
    init_interactions(cx);
    let mut png = std::io::Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(1080, 290)
        .write_to(&mut png, image::ImageFormat::Png)
        .unwrap();
    let image = serde_json::json!({"type":"image", "mimeType":"image/png", "data":STANDARD.encode(png.get_ref())});
    let state = cx.new(|cx| ConversationState::temporary("unused-pi".into(), cx));
    state.update(cx, |state, _| {
        let mut session = fixture_session("images");
        for (id, content) in [
            ("photo", serde_json::json!([image.clone()])),
            (
                "mixed",
                serde_json::json!([{"type":"text", "text":"会不会更好"}, image.clone(), image]),
            ),
        ] {
            session.live_for_test().push(DisplayMessage::new(
                id.into(),
                serde_json::json! ({ "role" : "user" , "content" : content }),
            ));
        }
        session.mark_transcript_message_for_test();
        *session.content_revision_for_test() += 1;
        state.sessions_for_test().insert("images".into(), session);
        *state.selected_for_test() = Some("images".into());
    });
    let (_, visual) = cx.add_window_view(|window, cx| {
        let view = cx.new(|cx| TemporaryView::new(state.clone(), window, cx));
        Root::new(view, window, cx)
    });
    visual.simulate_resize(size(px(1100.), px(860.)));
    visual.run_until_parked();
    visual.update(|window, cx| {
        window.render_frame(cx);
        assert!(window.try_find("user-text-images-photo").is_none());
        let single = window.find("user-image-images-photo-0").bounds();
        let rem: f32 = window.rem_size().into();
        assert!(f32::from(single.size.width) <= rem * 12. + 1.);
        let ratio = f32::from(single.size.width) / f32::from(single.size.height);
        assert!((ratio - 1080. / 290.).abs() < 0.05);
        let images = window.find("user-images-images-mixed").bounds();
        let text = window.find("user-text-images-mixed").bounds();
        assert!(images.bottom() <= text.top());
        let first = window.find("user-image-images-mixed-1").bounds();
        let second = window.find("user-image-images-mixed-2").bounds();
        assert_eq!(first.top(), second.top());
        assert!(first.right() < second.left());
        window.click(SharedString::from("user-image-images-mixed-1"), cx);
        assert!(window.try_find("image-preview").is_some());
    });
    visual.run_until_parked();
    visual.update(|window, cx| {
        window.render_frame(cx);
        let original = window.find("image-preview-bitmap").bounds();
        window.click("image-preview-zoom-in", cx);
        assert!(window.find("image-preview-bitmap").bounds().size.width > original.size.width);
        let surface = window.find("image-preview-canvas").bounds();
        let before_pan = window.find("image-preview-bitmap").bounds();
        window.drag(
            surface.center(),
            surface.center() + gpui_kit::point(px(80.), px(30.)),
            cx,
        );
        let after_pan = window.find("image-preview-bitmap").bounds();
        assert_eq!(after_pan.size, before_pan.size);
        assert_eq!(
            after_pan.origin - before_pan.origin,
            gpui_kit::point(px(80.), px(30.))
        );
        let position = surface.center();
        for event in [
            gpui_kit::MouseDownEvent {
                button: gpui_kit::MouseButton::Middle,
                position,
                ..Default::default()
            }
            .to_platform_input(),
            gpui_kit::MouseMoveEvent {
                pressed_button: Some(gpui_kit::MouseButton::Middle),
                position: position + gpui_kit::point(px(-45.), px(35.)),
                ..Default::default()
            }
            .to_platform_input(),
            gpui_kit::MouseUpEvent {
                button: gpui_kit::MouseButton::Middle,
                position: position + gpui_kit::point(px(-65.), px(55.)),
                ..Default::default()
            }
            .to_platform_input(),
        ] {
            window.dispatch_event(event, cx);
        }
        window.render_frame(cx);
        let after_middle = window.find("image-preview-bitmap").bounds();
        assert_eq!(after_middle.size, after_pan.size);
        assert_eq!(
            after_middle.origin - after_pan.origin,
            gpui_kit::point(px(-65.), px(55.))
        );
        window.dispatch_event(
            gpui_kit::ScrollEvent {
                source: gpui_kit::ScrollSource::Pointer,
                position,
                delta: gpui_kit::ScrollDelta::Pixels(gpui_kit::point(px(21.), px(-17.))),
                modifiers: Default::default(),
                touch_phase: gpui_kit::TouchPhase::Moved,
            }
            .to_platform_input(),
            cx,
        );
        window.render_frame(cx);
        let after_scroll = window.find("image-preview-bitmap").bounds();
        assert_eq!(after_scroll.size, after_middle.size);
        assert_eq!(
            after_scroll.origin - after_middle.origin,
            gpui_kit::point(px(21.), px(-17.))
        );
        window.press("escape", cx);
        assert!(!window.try_find("image-preview").is_some());
        assert_eq!(state.read(cx).current().unwrap().live().len(), 2);
    });
}

#[gpui_kit::test]
fn temporary_summary_dialog_escape_preserves_window_and_conversation(cx: &mut TestAppContext) {
    use gpui_kit::Modifiers;
    use gpui_kit::component::WindowExt as _;
    init_interactions(cx);
    let state = cx.new(|cx| ConversationState::temporary("unused-pi".into(), cx));
    state.update(cx, |state, _| {
        let mut session = fixture_session("summary");
        session.mark_transcript_message_for_test();
        session.live_for_test().push(gupi_conversation::history::DisplayMessage::new(
            "summary-entry".into(),
            serde_json::json!({"role":"compaction", "content":"# Summary\n\nOriginal **Markdown**."}),
        ));
        *session.content_revision_for_test() += 1;
        state.sessions_for_test().insert("summary".into(), session);
        *state.selected_for_test() = Some("summary".into());
    });
    let (_, visual) = cx.add_window_view(|window, cx| {
        let view = cx.new(|cx| TemporaryView::new(state.clone(), window, cx));
        Root::new(view, window, cx)
    });
    visual.simulate_resize(size(px(960.), px(620.)));
    visual.update(|window, _| window.activate_window());
    visual.run_until_parked();
    visual.update(|window, cx| window.draw(cx).clear(cx));
    let button = visual
        .debug_bounds("summary-details-summary-entry")
        .expect("summary trigger");
    visual.simulate_click(button.center(), Modifiers::default());
    visual.run_until_parked();
    visual.update(|window, cx| {
        assert!(window.has_active_dialog(cx));
        assert_eq!(
            cx.global::<gupi_settings::commands::ConversationCommands>()
                .0,
            [false; 6]
        );
    });
    visual.simulate_keystrokes("escape");
    visual.run_until_parked();
    visual.update(|window, cx| {
        assert!(!window.has_active_dialog(cx));
        assert!(
            cx.global::<gupi_settings::commands::ConversationCommands>()
                .0[0]
        );
        assert!(window.is_window_active());
        assert_eq!(state.read(cx).selected().as_deref(), Some("summary"));
        assert!(!state.read(cx).sessions()["summary"].stopping());
    });
}

#[gpui_kit::test]
fn custom_message_preserves_block_order_copy_and_image_preview(cx: &mut TestAppContext) {
    use base64::Engine as _;
    use base64::engine::general_purpose::STANDARD;
    use gpui_kit::test::TestWindowExt;
    init_interactions(cx);
    let mut png = std::io::Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(160, 80)
        .write_to(&mut png, image::ImageFormat::Png)
        .unwrap();
    let state = cx.new(|cx| ConversationState::temporary("unused-pi".into(), cx));
    state.update(cx, |state, _| {
        let mut session = fixture_session("plugin");
        session.replace_entries_for_test(serde_json::from_value(serde_json::json!({
            "entries":[{
                "id":"notice", "parentId":null, "type":"custom_message",
                "timestamp":"2026-09-26T00:00:00Z", "customType":"check", "display":true,
                "content":[
                    {"type":"text","text":"Before **image**"},
                    {"type":"image","mimeType":"image/png","data":STANDARD.encode(png.get_ref())},
                    {"type":"text","text":"After image"}
                ], "details":{"private":"metadata"}
            }], "leafId":"notice"
        })).unwrap());
        session.mark_transcript_message_for_test();
        *session.content_revision_for_test() += 1;
        state.sessions_for_test().insert("plugin".into(), session);
        *state.selected_for_test() = Some("plugin".into());
    });
    let (_, visual) = cx.add_window_view(|window, cx| {
        let view = cx.new(|cx| TemporaryView::new(state.clone(), window, cx));
        Root::new(view, window, cx)
    });
    visual.simulate_resize(size(px(1100.), px(860.)));
    visual.run_until_parked();
    visual.update(|window, cx| {
        window.render_frame(cx);
        let before = window.find("plugin-plugin-notice-0").bounds();
        let image = window.find("plugin-plugin-notice-1").bounds();
        let after = window.find("plugin-plugin-notice-2").bounds();
        assert!(before.bottom() <= image.top());
        assert!(image.bottom() <= after.top());
        window.click("copy-plugin-notice", cx);
        assert_eq!(
            cx.read_from_clipboard().unwrap().text().unwrap(),
            "Before **image**\nAfter image"
        );
        window.click("plugin-plugin-notice-1", cx);
        assert!(window.try_find("image-preview").is_some());
        window.press("escape", cx);
        assert!(window.try_find("image-preview").is_none());
        assert_eq!(state.read(cx).current().unwrap().history().entries.len(), 1);
        assert!(!state.read(cx).current().unwrap().has_instance());
    });
}

#[gpui_kit::test]
fn session_info_dialog_from_temporary_actions_copies_updates_and_closes(cx: &mut TestAppContext) {
    use gpui_kit::component::WindowExt;
    use gpui_kit::test::TestWindowExt;
    init_interactions(cx);
    // Keep click targets stationary, as in the upstream Dialog interaction tests.
    cx.update(|cx| cx.set_reduce_motion(true));
    let state = cx.new(|cx| ConversationState::temporary("unused-pi".into(), cx));
    state.update(cx, |state, _| {
        let mut session = fixture_session("information");
        *session.draft_for_test() = "keep this draft".into();
        state
            .sessions_for_test()
            .insert("information".into(), session);
        *state.selected_for_test() = Some("information".into());
    });
    let (_, visual) = cx.add_window_view(|window, cx| {
        let view = cx.new(|cx| TemporaryView::new(state.clone(), window, cx));
        view.update(cx, |view, cx| view.focus_search(window, cx));
        Root::new(view, window, cx)
    });
    visual.simulate_resize(size(px(1100.), px(860.)));
    visual.update(|window, _| window.activate_window());
    visual.run_until_parked();
    visual.simulate_keystrokes("secondary-k");
    visual.simulate_input("会话信息");
    visual.run_until_parked();
    visual.simulate_keystrokes("enter");
    visual.run_until_parked();
    visual.update(|window, cx| {
        window.render_frame(cx);
        assert!(window.has_active_dialog(cx));
        window.click("session-info-copy-id", cx);
        assert_eq!(
            cx.read_from_clipboard().unwrap().text().as_deref(),
            Some("information")
        );
        assert!(window.try_find("session-info-reveal-file").is_none());
        state.update(cx, |state, cx| {
            state
                .sessions_for_test()
                .get_mut("information")
                .unwrap()
                .info_for_test()
                .cwd = "/tmp/updated-directory".into();
            gupi_conversation::conversation::test_support::notify_controls("information", cx);
        });
    });
    visual.run_until_parked();
    visual.update(|window, cx| {
        window.render_frame(cx);
        window.click("session-info-copy-directory", cx);
        assert_eq!(
            cx.read_from_clipboard().unwrap().text().as_deref(),
            Some("/tmp/updated-directory")
        );
        window.press("escape", cx);
        assert!(!window.has_active_dialog(cx));
        assert!(window.is_window_active());
        assert_eq!(
            state.read(cx).current().unwrap().draft().text().as_ref(),
            "keep this draft"
        );
        assert!(!state.read(cx).current().unwrap().has_instance());
    });
}

#[gpui_kit::test]
fn temporary_find_shortcut_does_not_filter_sessions_or_edit_the_draft(cx: &mut TestAppContext) {
    init_interactions(cx);
    let state = cx.new(|cx| ConversationState::temporary("unused-pi".into(), cx));
    state.update(cx, |state, _| {
        let mut session = fixture_session("Alpha");
        answer(&mut session, "# Searchable **needle**");
        session.mark_transcript_message_for_test();
        *session.draft_for_test() = "draft".into();
        state.sessions_for_test().insert("alpha".into(), session);
        *state.selected_for_test() = Some("alpha".into());
    });
    let (_, visual) = cx.add_window_view(|window, cx| {
        let view = cx.new(|cx| TemporaryView::new(state.clone(), window, cx));
        view.update(cx, |view, cx| view.focus_search(window, cx));
        Root::new(view, window, cx)
    });
    visual.simulate_resize(size(px(960.), px(620.)));
    visual.run_until_parked();
    let messages = visual.debug_bounds("conversation-messages").unwrap();
    visual.simulate_click(
        messages.origin + gpui_kit::point(px(8.), px(8.)),
        Default::default(),
    );
    visual.simulate_keystrokes("secondary-f");
    visual.simulate_input("needle");
    visual.run_until_parked();
    assert!(visual.debug_bounds("conversation-find-scope").is_some());
    state.read_with(visual, |state, _| {
        assert_eq!(state.current().unwrap().draft().text().as_ref(), "draft")
    });
    visual.simulate_keystrokes("escape");
    visual.run_until_parked();
    assert!(visual.debug_bounds("conversation-find-scope").is_none());
    // Escape returns to the message search owner; Focus input explicitly targets the composer.
    visual.simulate_keystrokes("secondary-l");
    visual.dispatch_action(gpui_kit::component::input::MoveToEnd);
    visual.simulate_input(" preserved");
    state.read_with(visual, |state, _| {
        assert_eq!(
            state.current().unwrap().draft().text().as_ref(),
            "draft preserved"
        )
    });
}

#[gpui_kit::test]
fn find_expands_recorded_skill_instructions_and_copy_keeps_original(cx: &mut TestAppContext) {
    use gpui_kit::SharedString;
    use gpui_kit::test::TestWindowExt;
    init_interactions(cx);
    let original = "<skill name=\"review\" location=\"/tmp/SKILL.md\">\nRecorded **hidden-needle** instructions\n</skill>\n\nUser request";
    let state = cx.new(|cx| ConversationState::temporary("unused-pi".into(), cx));
    state.update(cx, |state, _| {
        let mut session = fixture_session("skill");
        session
            .live_for_test()
            .push(gupi_conversation::history::DisplayMessage::new(
                "user".into(),
                serde_json::json! ({ "role" : "user" , "content" : original }),
            ));
        *session.content_revision_for_test() += 1;
        session.mark_transcript_message_for_test();
        state.sessions_for_test().insert("skill".into(), session);
        *state.selected_for_test() = Some("skill".into());
    });
    let (_, visual) = cx.add_window_view(|window, cx| {
        let view = cx.new(|cx| TemporaryView::new(state.clone(), window, cx));
        Root::new(view, window, cx)
    });
    visual.simulate_resize(size(px(960.), px(620.)));
    visual.run_until_parked();
    visual.update(|window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("skill-user").expanded(), Some(false));
    });
    let messages = visual.debug_bounds("conversation-messages").unwrap();
    visual.simulate_click(
        messages.origin + gpui_kit::point(px(8.), px(8.)),
        Default::default(),
    );
    visual.simulate_keystrokes("secondary-f");
    visual.simulate_input("hidden-needle");
    visual.run_until_parked();
    visual.update(|window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("skill-user").expanded(), Some(true));
        window.click(SharedString::from("copy-skill-user"), cx);
        assert_eq!(
            cx.read_from_clipboard().and_then(|c| c.text()).as_deref(),
            Some(original)
        );
        window.remove_window();
    });
}

#[gpui_kit::test]
fn session_editors_preserve_composition_selection_and_undo_across_switches(
    cx: &mut TestAppContext,
) {
    use gpui_kit::EntityInputHandler;
    use gpui_kit::prelude::*;
    use gpui_kit::{Context, Entity, FocusHandle, IntoElement, Render, Window, div};

    struct FocusFixture {
        home: Entity<HomeView>,
        other: FocusHandle,
    }
    impl Render for FocusFixture {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .child(
                    div()
                        .id("other-focus")
                        .track_focus(&self.other)
                        .child("Other workspace control"),
                )
                .child(self.home.clone())
        }
    }

    use gpui_kit::Focusable;
    use gupi_conversation_ui::home::HomeView;
    init_interactions(cx);
    let state = cx.new(|cx| ConversationState::temporary("unused-pi".into(), cx));
    state.update(cx, |state, _| {
        for key in ["first", "second"] {
            state
                .sessions_for_test()
                .insert(key.into(), fixture_session(key));
        }
        *state.selected_for_test() = Some("first".into());
    });
    let mut home = None;
    let other_focus = cx.update(|cx| cx.focus_handle());
    let (_, visual) = cx.add_window_view(|window, cx| {
        let view = cx.new(|cx| HomeView::with_state(state.clone(), window, cx));
        home = Some(view.clone());
        let fixture = cx.new(|_| FocusFixture {
            home: view,
            other: other_focus.clone(),
        });
        Root::new(fixture, window, cx)
    });
    let home = home.unwrap();
    visual.run_until_parked();
    let first = visual.update(|window, cx| {
        let input = home.read(cx).input().clone();
        input.update(cx, |input, cx| {
            input.replace_text_in_range(None, "abcd", window, cx);
        });
        input
    });
    visual.run_until_parked();
    visual.update(|window, cx| {
        first.update(cx, |input, cx| {
            input.set_selected_range(2..2, window, cx);
            input.replace_and_mark_text_in_range(None, "ni", Some(2..2), window, cx);
        });
        state.update(cx, |_, cx| {
            gupi_conversation::conversation::test_support::notify_controls("first", cx)
        });
    });
    visual.run_until_parked();
    visual.update(|window, cx| {
        assert_eq!(first.read(cx).value(cx), "abnicd");
        assert_eq!(first.read(cx).cursor(), 4);
        first.update(cx, |input, cx| {
            assert!(input.marked_text_range(window, cx).is_some());
        });
        state.update(cx, |state, cx| {
            *state.selected_for_test() = Some("second".into());
            gupi_conversation::conversation::test_support::notify_selection(cx);
        });
    });
    visual.run_until_parked();
    visual.update(|window, cx| {
        let second = home.read(cx).input().clone();
        assert_ne!(first.entity_id(), second.entity_id());
        assert!(second.read(cx).focus_handle(cx).is_focused(window));
        second.update(cx, |input, cx| {
            input.replace_text_in_range(None, "second", window, cx)
        });
        other_focus.focus(window, cx);
        state.update(cx, |state, cx| {
            *state.selected_for_test() = Some("first".into());
            gupi_conversation::conversation::test_support::notify_selection(cx);
        });
    });
    visual.run_until_parked();
    visual.update(|window, cx| {
        assert_eq!(home.read(cx).input().entity_id(), first.entity_id());
        assert!(other_focus.is_focused(window));
        assert_eq!(first.read(cx).value(cx), "abnicd");
        first.update(cx, |input, cx| {
            assert!(input.marked_text_range(window, cx).is_some());
            input.replace_text_in_range(None, "你", window, cx);
            input.focus(window, cx);
        });
    });
    visual.run_until_parked();
    visual.update(|_, cx| {
        assert_eq!(first.read(cx).value(cx), "ab你cd");
        assert_eq!(
            state.read(cx).sessions()["second"].draft().text().as_ref(),
            "second"
        );
    });
    visual.dispatch_action(gpui_kit::component::input::Undo);
    visual.run_until_parked();
    visual.update(|_, cx| {
        assert_eq!(first.read(cx).value(cx), "abcd");
    });
    // An explicit external edit still replaces the retained editor.
    visual.update(|_, cx| {
        state.update(cx, |state, cx| {
            state.set_draft_content("first", "external".into(), cx)
        });
    });
    visual.run_until_parked();
    visual.update(|_, cx| assert_eq!(first.read(cx).value(cx), "external"));
    // An explicit request resolves the deferred selection before focusing.
    visual.update(|window, cx| {
        other_focus.focus(window, cx);
        state.update(cx, |state, cx| {
            *state.selected_for_test() = Some("second".into());
            gupi_conversation::conversation::test_support::notify_selection(cx);
        });
        home.update(cx, |home, cx| home.focus_composer(window, cx));
        let input = home.read(cx).input().read(cx);
        assert!(input.focus_handle(cx).is_focused(window));
        assert_eq!(input.value(cx), "second");
    });
    visual.simulate_input(" typed");
    visual.update(|_, cx| {
        assert_eq!(
            state.read(cx).sessions()["second"].draft().text().as_ref(),
            "second typed"
        );
        assert_eq!(first.read(cx).value(cx), "external");
    });
}

#[gpui_kit::test]
fn hidden_home_does_not_restore_commands_from_background_changes(cx: &mut TestAppContext) {
    use gupi_conversation_ui::home::HomeView;
    use gupi_settings::commands::{ConversationCommands, conversation_commands};
    init_interactions(cx);
    let state = cx.new(|cx| ConversationState::temporary("unused-pi".into(), cx));
    state.update(cx, |state, _| {
        state
            .sessions_for_test()
            .insert("first".into(), fixture_session("first"));
        *state.selected_for_test() = Some("first".into());
    });
    let mut home = None;
    let (_, visual) = cx.add_window_view(|window, cx| {
        let view = cx.new(|cx| HomeView::with_state(state.clone(), window, cx));
        home = Some(view.clone());
        Root::new(view, window, cx)
    });
    let home = home.unwrap();
    visual.update(|window, _| window.activate_window());
    visual.run_until_parked();
    visual.update(|window, cx| {
        assert!(cx.global::<ConversationCommands>().0[0]);
        home.update(cx, |view, cx| {
            view.set_notification_visible(false, window, cx)
        });
        conversation_commands([false; 6], window, cx);
        state.update(cx, |_, cx| {
            gupi_conversation::conversation::test_support::notify_controls("first", cx)
        });
    });
    visual.run_until_parked();
    visual.update(|window, cx| {
        assert_eq!(cx.global::<ConversationCommands>().0, [false; 6]);
        home.update(cx, |view, cx| {
            view.set_notification_visible(true, window, cx)
        });
    });
    visual.run_until_parked();
    visual.update(|_, cx| assert!(cx.global::<ConversationCommands>().0[0]));
}

#[cfg(target_os = "windows")]
#[gpui_kit::test]
fn window_menus_fit_above_page_controls_and_restore_editor_focus(cx: &mut TestAppContext) {
    use gpui_kit::Focusable;
    use gpui_kit::component::Theme;
    use gpui_kit::test::TestWindowExt;
    use gupi_conversation_ui::home::HomeView;

    init_interactions(cx);
    let state = cx.new(|cx| ConversationState::new("unused-pi".into(), cx));
    state.update(cx, |state, _| {
        state
            .sessions_for_test()
            .insert("first".into(), fixture_session("first"));
        *state.selected_for_test() = Some("first".into());
    });
    let mut home = None;
    let (_, visual) = cx.add_window_view(|window, cx| {
        crate::app::menus::refresh_native(cx);
        let view = cx.new(|cx| HomeView::with_state(state.clone(), window, cx));
        home = Some(view.clone());
        Root::new(view, window, cx)
    });
    let home = home.unwrap();
    visual.simulate_resize(size(px(800.), px(600.)));
    for language in [
        AppLanguage::Chinese,
        AppLanguage::English,
        AppLanguage::German,
    ] {
        for font_size in [14., 20., 24.] {
            visual.update(|_, cx| {
                gupi_settings::i18n::apply(language, cx);
                crate::app::menus::refresh_native(cx);
                Theme::update(cx, |theme| theme.font_size = px(font_size));
            });
            visual.run_until_parked();
            visual.update(|window, cx| {
                window.render_frame(cx);
                let sidebar = window.find("toggle-sidebar").bounds();
                let mut previous_right = sidebar.left();
                for ix in 0..6_usize {
                    let menu = window.within("app-menu-bar").within(ix).find("menu");
                    let bounds = menu.bounds();
                    if font_size == 14. {
                        assert!(
                            menu.visible(),
                            "menu {ix} must remain visible at default size"
                        );
                    }
                    assert!(bounds.top() >= px(0.) && bounds.bottom() <= sidebar.top());
                    assert!(bounds.left() >= previous_right);
                    if ix == 0 {
                        assert_eq!(bounds.left(), sidebar.left());
                    }
                    previous_right = bounds.right();
                }
                // Long labels at larger rem may scroll, but must remain reachable
                // without consuming the platform controls or the drag target.
                let menu_limit = window.viewport_size().width - px(102.) - window.rem_size() * 4.;
                let menu_index = if previous_right > menu_limit {
                    assert!(
                        font_size > 14.,
                        "default-size menus must fit without scrolling"
                    );
                    window.within("app-menu-bar").within(0_usize).scroll(
                        "menu",
                        gpui_kit::ScrollDelta::Pixels(gpui_kit::point(px(-1000.), px(0.))),
                        cx,
                    );
                    let last = window.within("app-menu-bar").within(5_usize).find("menu");
                    assert!(last.visible());
                    assert!(
                        last.bounds().right() <= menu_limit,
                        "{language:?} font {font_size}: {:?}, limit {menu_limit:?}",
                        last.bounds()
                    );
                    5_usize
                } else {
                    0_usize
                };
                home.update(cx, |home, cx| home.focus_composer(window, cx));
                window
                    .within("app-menu-bar")
                    .within(menu_index)
                    .click("menu", cx);
            });
            visual.run_until_parked();
            visual.simulate_keystrokes("right escape");
            visual.run_until_parked();
            visual.update(|window, cx| {
                assert!(
                    home.read(cx)
                        .input()
                        .read(cx)
                        .focus_handle(cx)
                        .is_focused(window)
                );
            });
        }
    }
}
