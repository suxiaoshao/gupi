use super::*;
use std::time::Duration;

fn load_transcript(home: &Entity<HomeView>, window: &mut Window, cx: &mut App, count: usize) {
    use serde_json::json;

    let mut parent = None;
    let mut entries = Vec::new();
    for index in 0..count {
        let id = format!("row-{index}");
        let message = if index % 2 == 0 {
            json!({"role":"user","timestamp":index,"content":format!("Question {index}")})
        } else {
            let content = format!(
                "## Response {index}\n\n{}\n\n```rust\nlet answer = {index};\n```",
                "A line of Markdown with **bold** and `code` that can reflow. ".repeat(8)
            );
            json!({"role":"assistant","timestamp":index,"stopReason":"stop","content":content})
        };
        entries.push(serde_json::from_value(json!({
            "id": id, "parentId": parent, "timestamp": "2026-12-15T00:00:00Z", "type": "message",
            "message": message
        })).unwrap());
        parent = Some(id);
    }
    home.read(cx).state.clone().update(cx, |state, _| {
        let session = state.sessions_for_test().get_mut("empty").unwrap();
        session.replace_entries_for_test(pi_rpc::protocol::Entries {
            entries,
            leaf_id: parent,
        });
        *session.content_revision_for_test() += 1;
    });
    home.update(cx, |home, cx| home.sync(true, window, cx));
}

struct Frame {
    left: Bounds<Pixels>,
    title: Bounds<Pixels>,
    body: Bounds<Pixels>,
    messages: Bounds<Pixels>,
    row: Bounds<Pixels>,
    input: Bounds<Pixels>,
}

fn draw(window: &mut Window, cx: &mut App) {
    window.simulate_next_frame(cx);
    window.draw(cx).clear(cx);
}

fn frame(home: &Entity<HomeView>, visual: &mut VisualTestContext) -> Frame {
    let (input, row) = visual.update(|window, cx| {
        draw(window, cx);
        let view = home.read(cx).session_view().unwrap();
        let input = view.input.read(cx).frame_bounds.get().unwrap();
        let row = view.navigator.read(cx).frame.borrow().rows[0].1;
        (input, row)
    });
    Frame {
        left: visual.debug_bounds("left-pane").unwrap(),
        title: visual.debug_bounds("titlebar-sidebar").unwrap(),
        body: visual.debug_bounds("conversation-reading-column").unwrap(),
        messages: visual.debug_bounds("conversation-messages").unwrap(),
        row,
        input,
    }
}

fn content_edges(frame: &Frame) -> [(&'static str, Pixels); 9] {
    let Frame {
        body, row, input, ..
    } = frame;
    [
        ("column left", body.left()),
        ("column right", body.right()),
        ("column width", body.size.width),
        ("row left", row.left()),
        ("row right", row.right()),
        ("row width", row.size.width),
        ("input left", input.left()),
        ("input right", input.right()),
        ("input width", input.size.width),
    ]
}

fn assert_content_phase(selector: &str, from: &Frame, samples: &[Frame]) {
    let to = samples.last().unwrap();
    for frame in std::iter::once(from).chain(samples) {
        near(frame.row.left(), frame.input.left());
        near(frame.row.right(), frame.input.right());
        assert!(frame.body.left() >= frame.messages.left() - px(1.));
        assert!(frame.body.right() <= frame.messages.right() + px(1.));
    }
    for (index, (edge, start)) in content_edges(from).into_iter().enumerate() {
        let at = |frame: &Frame| content_edges(frame)[index].1;
        let finish = at(to);
        let first = at(&samples[0]);
        assert!(
            (first - start).abs() <= px(1.),
            "{selector} {edge} jumped at 0ms: {start:?} -> {first:?}, target {finish:?}"
        );
        assert!(
            (at(&samples[samples.len() - 2]) - finish).abs() <= px(4.),
            "{selector} {edge} jumped at the end: {:?} -> {finish:?}",
            at(&samples[samples.len() - 2])
        );
        let direction = if finish < start { -1. } else { 1. };
        for pair in samples.windows(2) {
            let (previous, current) = (at(&pair[0]), at(&pair[1]));
            assert!(
                (current - previous) * direction >= -px(1.),
                "{selector} {edge} reversed: {previous:?} -> {current:?}"
            );
            assert!(
                current >= start.min(finish) - px(1.) && current <= start.max(finish) + px(1.),
                "{selector} {edge} overshot: {start:?} -> {current:?} -> {finish:?}"
            );
        }
        if (finish - start).abs() > px(8.) {
            assert!(
                samples
                    .iter()
                    .any(|sample| (at(sample) - start).abs() > px(2.)
                        && (at(sample) - finish).abs() > px(2.)),
                "{selector} {edge} skipped all intermediate positions: {start:?} -> {finish:?}"
            );
        }
    }
}

#[gpui_kit::test]
fn pane_toggles_keep_the_reading_and_input_edges_continuous(cx: &mut TestAppContext) {
    let (home, visual) = setup_initialized(
        cx,
        layout::LayoutState::default(),
        false,
        |home, window, cx| {
            cx.set_reduce_motion(false);
            load_transcript(home, window, cx, 32);
        },
    );
    for (selector, width) in [("toggle-workspace", 1214.), ("toggle-sidebar", 960.)] {
        visual.simulate_resize(size(px(width), px(741.)));
        let mut phases = Vec::new();
        for _ in 0..2 {
            let before = frame(&home, visual);
            visual.update(|window, cx| window.click(selector, cx));
            let mut samples = vec![frame(&home, visual)];
            let mut elapsed = 0;
            for time in std::iter::once(1)
                .chain((8..180).step_by(8))
                .chain([179, 180])
            {
                visual
                    .executor()
                    .advance_clock(Duration::from_millis(time - elapsed));
                samples.push(frame(&home, visual));
                elapsed = time;
            }
            assert!(
                (before.row.size.width - samples.last().unwrap().row.size.width).abs() > px(8.)
            );
            phases.push((before, samples));
        }
        for (before, samples) in &phases {
            assert_content_phase(selector, before, samples);
        }

        visual.update(|window, cx| window.click(selector, cx));
        advance(visual, 50);
        let before_reversing = frame(&home, visual);
        visual.update(|window, cx| window.click(selector, cx));
        let mut samples = vec![frame(&home, visual)];
        for _ in 0..24 {
            visual.executor().advance_clock(Duration::from_millis(8));
            samples.push(frame(&home, visual));
        }
        assert_content_phase(selector, &before_reversing, &samples);
    }
}

fn near(actual: Pixels, expected: Pixels) {
    assert!(
        (actual - expected).abs() <= px(1.),
        "{actual:?} != {expected:?}"
    );
}

fn aligned(frame: &Frame, hidden_title: Pixels, shown_left: Pixels) {
    let progress = f32::from(frame.left.size.width) / f32::from(shown_left);
    near(
        frame.title.size.width,
        hidden_title + (shown_left - hidden_title) * progress,
    );
    near(frame.messages.left(), frame.left.right());
    assert!(frame.body.left() >= frame.messages.left());
    assert!(frame.body.right() <= frame.messages.right() + px(1.));
    near(frame.input.center().x, frame.body.center().x);
}

#[gpui_kit::test]
fn sidebar_reversal_keeps_title_messages_and_draft_aligned(cx: &mut TestAppContext) {
    let (home, visual) = setup_initialized(
        cx,
        layout::LayoutState::default(),
        false,
        |home, window, cx| {
            load_transcript(home, window, cx, 8);
        },
    );
    let before = frame(&home, visual);
    let sidebar = visual.debug_bounds("sidebar-sliding-content").unwrap();
    assert!(before.left.size.width > px(0.));
    visual.update(|window, cx| window.click("toggle-sidebar", cx));
    let start = frame(&home, visual);
    near(start.left.size.width, before.left.size.width);
    assert!(visual.debug_bounds("sidebar-resize").is_none());

    visual.executor().advance_clock(Duration::from_millis(50));
    let middle = frame(&home, visual);
    assert!(middle.left.size.width > px(0.) && middle.left.size.width < before.left.size.width);
    let leaving = visual.debug_bounds("sidebar-sliding-content").unwrap();
    assert!(leaving.left() < sidebar.left());
    near(leaving.right(), middle.left.right());
    visual.update(|window, cx| window.click("toggle-sidebar", cx));
    let reversed = frame(&home, visual);
    near(reversed.left.size.width, middle.left.size.width);
    near(reversed.title.size.width, middle.title.size.width);
    near(reversed.body.origin.x, middle.body.origin.x);
    visual.executor().advance_clock(Duration::from_millis(180));
    near(frame(&home, visual).left.size.width, before.left.size.width);
    visual.update(|window, cx| window.click("toggle-sidebar", cx));
    frame(&home, visual);
    visual.executor().advance_clock(Duration::from_millis(180));
    let end = frame(&home, visual);
    near(end.left.size.width, px(0.));
    for measured in [&before, &middle, &end] {
        aligned(measured, end.title.size.width, before.left.size.width);
    }

    visual.update(|window, cx| {
        let shortcut = if Modifiers::secondary_key(cx).platform {
            "cmd-b"
        } else {
            "ctrl-b"
        };
        window.press(shortcut, cx);
    });
    near(frame(&home, visual).left.size.width, before.left.size.width);

    visual.update(|window, cx| window.click("toggle-sidebar", cx));
    advance(visual, 180);
    visual.update(|window, cx| window.click("toggle-sidebar", cx));
    advance(visual, 50);
    assert!(frame(&home, visual).left.size.width < before.left.size.width);
    assert!(
        visual
            .debug_bounds("sidebar-sliding-content")
            .unwrap()
            .left()
            < sidebar.left()
    );
    // A Tab captured while the sidebar enters should use fully exposed bounds.
    visual.update(|window, cx| window.press("tab", cx));
    near(frame(&home, visual).left.size.width, before.left.size.width);
}

#[gpui_kit::test]
fn pane_motion_keeps_the_reading_anchor_in_a_long_transcript(cx: &mut TestAppContext) {
    let (home, visual) = setup_initialized(
        cx,
        layout::LayoutState::default(),
        false,
        |home, window, cx| {
            load_transcript(home, window, cx, 2000);
        },
    );
    for (selector, width, reduced) in [
        ("toggle-workspace", 1214., false),
        ("toggle-history", 1214., false),
        ("toggle-sidebar", 1728., false),
        ("toggle-sidebar", 960., false),
        ("toggle-sidebar", 960., true),
    ] {
        visual.simulate_resize(size(px(width), px(741.)));
        let (scroller, expected) = visual.update(|window, cx| {
            cx.set_reduce_motion(reduced);
            draw(window, cx);
            let scroller = home.read(cx).session_view().unwrap().scroller.clone();
            assert_eq!(scroller.read(cx).item_count(), 2000);
            assert!(
                scroller.update(cx, |scroller, cx| scroller.scroll_to_offset(
                    ListOffset {
                        item_ix: 800,
                        offset_in_item: px(8.),
                    },
                    cx
                ))
            );
            draw(window, cx);
            let top = scroller.read(cx).logical_scroll_top();
            assert_eq!(top.item_ix, 800);
            (scroller, top)
        });
        for _ in 0..4 {
            visual.update(|window, cx| {
                window.click(selector, cx);
            });
            let first = frame(&home, visual);
            if reduced {
                let target = visual.update(|_, cx| {
                    let panes = &home.read(cx).pane_layout;
                    if home.read(cx).show_sidebar {
                        px(panes.left)
                    } else {
                        px(0.)
                    }
                });
                near(first.left.size.width, target);
            }
            for _ in 0..12 {
                visual.executor().advance_clock(Duration::from_millis(16));
                visual.update(|window, cx| {
                    draw(window, cx);
                    let top = scroller.read(cx).logical_scroll_top();
                    assert_eq!(top.item_ix, expected.item_ix);
                    near(top.offset_in_item, expected.offset_in_item);
                });
            }
        }
    }
}

#[gpui_kit::test]
fn streaming_during_pane_motion_respects_both_reading_and_following(cx: &mut TestAppContext) {
    use gupi_conversation::conversation::Changes;
    use serde_json::json;

    let (home, visual) = setup_initialized(
        cx,
        layout::LayoutState::default(),
        false,
        |home, window, cx| {
            cx.set_reduce_motion(false);
            load_transcript(home, window, cx, 2000);
        },
    );
    visual.simulate_resize(size(px(1214.), px(741.)));
    let (state, scroller) = visual.update(|window, cx| {
        draw(window, cx);
        let home = home.read(cx);
        (
            home.state.clone(),
            home.session_view().unwrap().scroller.clone(),
        )
    });
    let receive = |kind, raw, cx: &mut App| {
        state.update(cx, |state, cx| {
            let session = state.sessions_for_test().get_mut("empty").unwrap();
            session.receive_message_for_test(kind, &raw);
            *session.content_revision_for_test() += 1;
            let mut changes = Changes::default();
            changes.bodies.insert("empty".into());
            cx.emit(ConversationEvent::Changed(changes));
        });
    };
    visual.update(|_, cx| {
        receive(
            "message_end",
            json!({"message":{"role":"user","timestamp":2000,"content":"Continue"}}),
            cx,
        );
        receive(
            "message_start",
            json!({"message":{
                "role":"assistant","timestamp":2001,"content":[{"type":"text","text":""}]
            }}),
            cx,
        );
    });
    visual.run_until_parked();
    let anchor = ListOffset {
        item_ix: 800,
        offset_in_item: px(8.),
    };
    for following in [false, true] {
        visual.update(|window, cx| {
            scroller.update(cx, |list, cx| {
                if following {
                    list.scroll_to_end(cx);
                } else {
                    list.scroll_to_offset(anchor, cx);
                }
            });
            draw(window, cx);
        });
        for toggle in ["toggle-sidebar", "toggle-history", "toggle-workspace"] {
            let mut previous_height = px(0.);
            visual.update(|window, cx| window.click(toggle, cx));
            for ms in [32, 48, 64, 56] {
                visual.update(|_, cx| receive("message_update", json!({"assistantMessageEvent":{
                    "type":"text_delta","contentIndex":0,"delta":"Streaming output during a panel transition. ".repeat(14)
                }}), cx));
                visual.run_until_parked();
                advance(visual, ms);
                visual.update(|_, cx| {
                    let list = scroller.read(cx);
                    assert_eq!(list.is_following_tail(), following, "{toggle}");
                    if following {
                        let view = home.read(cx).session_view().unwrap();
                        let frame = view.navigator.read(cx).frame.borrow();
                        let (index, row) = frame.rows.last().unwrap();
                        assert_eq!(index + 1, list.item_count());
                        if toggle == "toggle-history" {
                            assert!(
                                row.size.height > previous_height,
                                "last reply did not grow: {:?} -> {:?}",
                                previous_height,
                                row.size.height
                            );
                            previous_height = row.size.height;
                        }
                    } else {
                        let top = list.logical_scroll_top();
                        assert_eq!(top.item_ix, anchor.item_ix, "{toggle}");
                        near(top.offset_in_item, anchor.offset_in_item);
                    }
                });
            }
        }
    }
}

fn advance(visual: &mut VisualTestContext, millis: u64) {
    visual
        .executor()
        .advance_clock(Duration::from_millis(millis));
    visual.update(draw);
}

#[gpui_kit::test]
fn history_floats_above_the_actual_composer_without_reflowing_the_transcript(
    cx: &mut TestAppContext,
) {
    use gupi_conversation::attachments::Attachment;
    let mut preferences = layout::LayoutState::default();
    preferences.history_width_rem = 22.;
    let (home, visual) = setup_initialized(cx, preferences, false, |home, window, cx| {
        cx.set_reduce_motion(false);
        load_transcript(home, window, cx, 160);
    });
    visual.simulate_resize(size(px(1214.), px(741.)));
    let closed = frame(&home, visual);
    visual.update(|window, cx| window.click("toggle-history", cx));
    advance(visual, 40);
    let opened = frame(&home, visual);
    assert_eq!(content_edges(&closed), content_edges(&opened));
    assert_eq!(closed.messages, opened.messages);
    assert_eq!(closed.input, opened.input);
    let floating = visual.debug_bounds("history-overlay-surface").unwrap();
    near(floating.bottom(), opened.messages.bottom());
    assert!(floating.bottom() <= opened.input.top());

    visual.update(|window, cx| {
        home.update(cx, |home, cx| {
            home.state.update(cx, |state, cx| {
                state.set_draft(
                    "empty",
                    "First line\nSecond line\nThird line\nLast line".into(),
                    cx,
                );
            });
            home.sync(false, window, cx);
        });
    });
    let multiline = frame(&home, visual);
    assert!(multiline.input.size.height > opened.input.size.height);
    near(
        visual
            .debug_bounds("history-overlay-surface")
            .unwrap()
            .bottom(),
        multiline.messages.bottom(),
    );

    visual.update(|window, cx| {
        home.update(cx, |home, cx| {
            home.state.update(cx, |state, _| {
                let session = state.sessions_for_test().get_mut("empty").unwrap();
                *session.state_for_test() = Some(serde_json::from_value(serde_json::json!({
                    "sessionId": "history-overlay-fixture", "isStreaming": false, "isCompacting": false,
                })).unwrap());
                session.attachments_for_test().push(Attachment::file("history-fixture.txt".into(), 4));
            });
            home.sync(false, window, cx);
        });
    });
    let expanded = frame(&home, visual);
    assert!(expanded.input.size.height > multiline.input.size.height);
    assert!(expanded.messages.bottom() < multiline.messages.bottom());
    near(
        visual
            .debug_bounds("history-overlay-surface")
            .unwrap()
            .bottom(),
        expanded.messages.bottom(),
    );
    advance(visual, 180);
    let settled = visual.debug_bounds("history-overlay-surface").unwrap();
    let preferred = visual.update(|window, _| window.rem_size() * 22.);
    near(expanded.messages.right() - settled.left(), preferred);
    near(settled.bottom(), expanded.messages.bottom());
    visual.update(|window, cx| window.click("toggle-history", cx));
    advance(visual, 40);
    near(
        visual
            .debug_bounds("history-overlay-surface")
            .unwrap()
            .bottom(),
        expanded.messages.bottom(),
    );
    assert_eq!(
        content_edges(&expanded),
        content_edges(&frame(&home, visual))
    );
    visual.update(|window, cx| {
        cx.set_reduce_motion(true);
        window.click("toggle-history", cx);
        draw(window, cx);
    });
    let settled = visual.debug_bounds("history-overlay-surface").unwrap();
    near(expanded.messages.right() - settled.left(), preferred);
    near(settled.bottom(), expanded.messages.bottom());
    visual.update(|window, cx| window.click("toggle-history", cx));
    assert!(visual.debug_bounds("history-overlay-surface").is_none());
}

#[gpui_kit::test]
fn closing_the_last_empty_workspace_tab_closes_and_reopens_the_workspace(cx: &mut TestAppContext) {
    let (home, visual) = setup_initialized(
        cx,
        layout::LayoutState::default(),
        false,
        |home, window, cx| {
            cx.set_reduce_motion(false);
            load_transcript(home, window, cx, 8);
        },
    );
    for width in [1728., 700.] {
        visual.simulate_resize(size(px(width), px(741.)));
        visual.update(|window, cx| window.click("toggle-workspace", cx));
        finish_panel_transition(visual);
        let docked = visual.debug_bounds("workspace-sliding-content");
        visual.update(|window, cx| {
            assert!(cx.global::<layout::LayoutState>().workspace_pinned);
            window.click("workspace-add", cx);
            let id = home
                .read(cx)
                .session_view()
                .unwrap()
                .workspace
                .active
                .clone()
                .unwrap();
            window.click(format!("close-workspace-{id}"), cx);
            assert!(home.read(cx).pane_layout.visible(Panel::Workspace));
            assert_eq!(
                home.read(cx).session_view().unwrap().workspace.order.len(),
                1
            );
            window.click("close-workspace-workspace:new", cx);
            assert!(!home.read(cx).pane_layout.visible(Panel::Workspace));
            assert!(!cx.global::<layout::LayoutState>().workspace_pinned);
        });
        if let Some(docked) = docked {
            advance(visual, 40);
            let sliding = visual.debug_bounds("workspace-sliding-content").unwrap();
            assert!(sliding.left() > docked.left());
        }
        finish_panel_transition(visual);
        visual.update(|window, cx| {
            assert!(window.try_find("workspace-add").is_none());
            assert!(
                home.read(cx)
                    .workspace_button_focus
                    .contains_focused(window, cx)
            );
            window.click("toggle-workspace", cx);
        });
        finish_panel_transition(visual);
        assert!(visual.debug_bounds("launcher-files").is_some());
        visual.update(|window, cx| window.click("toggle-workspace", cx));
        finish_panel_transition(visual);
    }
}

#[gpui_kit::test]
fn recorded_window_slides_real_panes_and_keeps_the_message_scrollbar_at_the_outer_edge(
    cx: &mut TestAppContext,
) {
    let (home, visual) = setup_initialized(
        cx,
        layout::LayoutState::default(),
        false,
        |home, window, cx| {
            cx.set_reduce_motion(false);
            load_transcript(home, window, cx, 160);
        },
    );
    visual.simulate_resize(size(px(1212.), px(735.)));
    visual.simulate_accessibility_activation();
    visual.update(|window, cx| {
        draw(window, cx);
        assert!(window.is_a11y_active());
    });
    let scroller = visual.update(|_, cx| home.read(cx).session_view().unwrap().scroller.clone());
    visual.update(|window, cx| {
        scroller.update(cx, |state, cx| {
            state.scroll_to_offset(
                ListOffset {
                    item_ix: 40,
                    offset_in_item: px(7.),
                },
                cx,
            );
        });
        draw(window, cx);
    });
    let anchor = visual.update(|_, cx| scroller.read(cx).logical_scroll_top());
    let closed = frame(&home, visual);
    visual.update(|window, cx| window.click("toggle-history", cx));
    advance(visual, 45);
    let entering = visual.debug_bounds("history-overlay-surface").unwrap();
    let history_middle = frame(&home, visual);
    near(history_middle.messages.right(), closed.messages.right());
    assert_eq!(history_middle.body, closed.body);
    advance(visual, 180);
    let opened = visual.debug_bounds("history-overlay-surface").unwrap();
    assert!(opened.left() < entering.left());
    assert!(opened.right() < closed.messages.right());
    near(
        frame(&home, visual).messages.right(),
        closed.messages.right(),
    );
    visual.update(|_, cx| {
        assert_eq!(scroller.read(cx).logical_scroll_top(), anchor);
    });
    let history_list =
        visual.update(|_, cx| home.read(cx).history_list.read(cx).scroll_handle().clone());
    visual.simulate_event(ScrollEvent {
        position: history_list.bounds().center(),
        delta: ScrollDelta::Pixels(point(px(0.), px(-150.))),
        modifiers: Modifiers::default(),
        touch_phase: TouchPhase::Moved,
        source: Default::default(),
    });
    visual.update(|_, cx| {
        assert_ne!(history_list.offset().y, px(0.));
        assert_eq!(scroller.read(cx).logical_scroll_top(), anchor);
    });
    let bottom = -history_list.max_offset().y;
    history_list.set_offset(point(px(0.), bottom));
    advance(visual, 0);
    visual.simulate_event(ScrollEvent {
        position: history_list.bounds().center(),
        delta: ScrollDelta::Pixels(point(px(0.), px(-150.))),
        modifiers: Modifiers::default(),
        touch_phase: TouchPhase::Moved,
        source: Default::default(),
    });
    visual.update(|_, cx| {
        near(history_list.offset().y, bottom);
        assert_eq!(scroller.read(cx).logical_scroll_top(), anchor);
    });
    let rail = point(
        closed.messages.right() - px(8.),
        closed.messages.top() + px(155.),
    );
    visual.update(|window, cx| window.drag(rail, rail + point(px(0.), px(125.)), cx));
    visual.update(|_, cx| {
        assert_ne!(scroller.read(cx).logical_scroll_top(), anchor);
        assert!(home.read(cx).pane_layout.history_overlay);
    });

    visual.update(|window, cx| window.click("toggle-history", cx));
    advance(visual, 45);
    let leaving = visual.debug_bounds("history-overlay-surface").unwrap();
    assert!(leaving.left() > opened.left());
    near(
        frame(&home, visual).messages.right(),
        closed.messages.right(),
    );
    assert!(visual.update(|window, _| window.try_find("history-options").is_none()));
    advance(visual, 180);
    assert!(visual.debug_bounds("history-overlay-surface").is_none());

    let workspace_anchor = visual.update(|_, cx| scroller.read(cx).logical_scroll_top());
    visual.update(|window, cx| window.click("toggle-workspace", cx));
    advance(visual, 45);
    let entering = visual.debug_bounds("workspace-sliding-content").unwrap();
    let work_middle = frame(&home, visual);
    assert!(work_middle.messages.right() < closed.messages.right());
    assert!(work_middle.body.size.width < closed.body.size.width);
    advance(visual, 180);
    let opened = visual.debug_bounds("workspace-sliding-content").unwrap();
    assert!(opened.left() < entering.left());
    near(
        frame(&home, visual).messages.right(),
        opened.left() - px(geometry::DIVIDER),
    );
    let reading = visual.debug_bounds("conversation-reading-column").unwrap();
    visual.update(|window, cx| {
        assert_eq!(scroller.read(cx).logical_scroll_top(), workspace_anchor);
        let jump = (ElementId::Name("messages-empty".into()), "jump-to-latest");
        near(
            window.find(jump.clone()).bounds().center().x,
            reading.center().x,
        );
        window.click(jump, cx);
        assert!(scroller.read(cx).is_following_tail());
    });
    let split_body = frame(&home, visual);
    visual.update(|window, cx| window.click("toggle-history", cx));
    advance(visual, 180);
    let over_split = visual.debug_bounds("history-overlay-surface").unwrap();
    assert!(over_split.right() < opened.left());
    assert_eq!(split_body.body, frame(&home, visual).body);
    visual.update(|window, cx| window.click("toggle-history", cx));
    advance(visual, 180);
    visual.update(|window, cx| window.click("toggle-workspace", cx));
    advance(visual, 45);
    let leaving = visual.debug_bounds("workspace-sliding-content").unwrap();
    assert!(leaving.left() > opened.left());
    assert!(visual.debug_bounds("launcher-files").is_some());
    advance(visual, 180);
    assert!(visual.debug_bounds("workspace-sliding-content").is_none());
    near(
        frame(&home, visual).messages.right(),
        closed.messages.right(),
    );
    visual.update(|_, cx| assert!(scroller.read(cx).is_following_tail()));
}

#[gpui_kit::test]
fn workspace_edges_and_toggle_stay_aligned_during_reversal(cx: &mut TestAppContext) {
    let (home, visual) = setup_initialized(
        cx,
        layout::LayoutState::default(),
        false,
        |home, window, cx| {
            load_transcript(home, window, cx, 8);
        },
    );
    visual.simulate_resize(size(px(3100.), px(800.)));
    visual.update(|window, cx| window.click("toggle-workspace", cx));
    advance(visual, 50);
    let title = visual.debug_bounds("titlebar-workspace").unwrap();
    let work = visual.debug_bounds("workspace-docked").unwrap();
    let target =
        visual.update(|_, cx| px(home.read(cx).pane_layout.workspace_width + geometry::DIVIDER));
    assert!(work.size.width > px(0.) && work.size.width < target);
    near(title.origin.x, work.origin.x);
    near(title.size.width, work.size.width);
    let button = visual.update(|window, cx| {
        assert_eq!(window.find_all("toggle-workspace").len(), 1);
        let button = window.find("toggle-workspace").bounds();
        window.click("toggle-workspace", cx);
        assert!(window.try_find("workspace-add").is_none());
        near(
            window.find("toggle-workspace").bounds().origin.x,
            button.origin.x,
        );
        button
    });
    near(
        visual.debug_bounds("workspace-docked").unwrap().origin.x,
        work.origin.x,
    );
    advance(visual, 180);
    assert!(visual.debug_bounds("workspace-docked").is_none());
    visual.update(|window, _| {
        near(
            window.find("toggle-workspace").bounds().origin.x,
            button.origin.x,
        )
    });
}

#[gpui_kit::test]
fn leaving_history_overlay_releases_the_editor_while_the_surface_fades(cx: &mut TestAppContext) {
    let (home, visual) = setup_initialized(
        cx,
        layout::LayoutState::default(),
        false,
        |home, window, cx| {
            load_transcript(home, window, cx, 160);
        },
    );
    visual.simulate_resize(size(px(700.), px(800.)));
    let before = frame(&home, visual);
    visual.update(|window, cx| window.click("toggle-history", cx));
    let entering = visual.debug_bounds("history-overlay-surface").unwrap();
    assert!(entering.right() > px(700.));
    advance(visual, 50);
    let middle = visual.debug_bounds("history-overlay-surface").unwrap();
    assert!(middle.origin.x < entering.origin.x);
    near(frame(&home, visual).body.origin.x, before.body.origin.x);
    let rail = point(
        before.messages.right() - px(8.),
        before.messages.top() + px(155.),
    );
    visual.update(|window, cx| {
        let scroller = home.read(cx).session_view().unwrap().scroller.clone();
        let top = scroller.read(cx).logical_scroll_top();
        window.drag(rail, rail + point(px(0.), px(125.)), cx);
        assert_ne!(scroller.read(cx).logical_scroll_top(), top);
        assert!(home.read(cx).pane_layout.history_overlay);
    });
    visual.update(|window, cx| {
        assert!(window.try_find("history-options").is_some());
        window.click("toggle-history", cx);
        assert!(window.try_find("history-options").is_none());
    });
    assert!(visual.debug_bounds("history-overlay-surface").is_some());
    visual.update(|window, cx| {
        window.click("rich-composer", cx);
        assert!(
            home.read(cx)
                .input
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
        );
    });
    advance(visual, 180);
    assert!(visual.debug_bounds("history-overlay-surface").is_none());
    let after = frame(&home, visual);
    near(after.body.origin.x, before.body.origin.x);
    near(after.body.size.width, before.body.size.width);
}

#[gpui_kit::test]
fn file_navigator_motion_stays_inside_the_workspace_and_compact_list_returns(
    cx: &mut TestAppContext,
) {
    let mut preferences = layout::LayoutState::default();
    preferences.workspace_pinned = true;
    let (home, visual) = setup_initialized(cx, preferences, false, |home, window, cx| {
        home.update(cx, |home, cx| {
            home.select_workspace_tab(None, window, cx);
            home.open_source("/missing-layout-fixture.rs".into(), false, window, cx);
        });
    });
    let outer = visual.debug_bounds("workspace-docked").unwrap();
    let open = visual.debug_bounds("workspace-navigator-pane").unwrap();
    visual.update(|window, cx| window.click("source-navigator", cx));
    advance(visual, 50);
    let closing = visual.debug_bounds("workspace-navigator-pane").unwrap();
    assert!(closing.size.width < open.size.width && closing.size.width > px(0.));
    near(closing.right(), outer.right());
    assert_eq!(visual.debug_bounds("workspace-docked"), Some(outer));
    advance(visual, 180);
    assert!(visual.debug_bounds("workspace-navigator-pane").is_none());

    visual.simulate_resize(size(px(1100.), px(800.)));
    visual.update(draw);
    assert!(visual.update(|_, cx| home.read(cx).workspace_layout.compact));
    visual.update(|window, cx| window.click("source-navigator", cx));
    visual.update(|window, cx| {
        draw(window, cx);
        assert!(home.read(cx).temporary_list());
        assert!(window.try_find("source-navigator").is_none());
        assert!(window.try_find("workspace-list-back").is_some());
    });
    let list = visual.debug_bounds("workspace-page-transition").unwrap();
    let outer = visual.debug_bounds("workspace-docked").unwrap();
    assert!(list.origin.x < outer.origin.x);
    advance(visual, 120);
    visual.update(|window, cx| {
        window.click("workspace-list-back", cx);
        assert!(window.try_find("workspace-list-back").is_none());
    });
    let detail = visual.debug_bounds("workspace-page-transition").unwrap();
    assert!(detail.origin.x > outer.origin.x);
    visual.update(|_, cx| cx.set_reduce_motion(true));
    visual.update(|window, cx| {
        draw(window, cx);
        assert!(window.try_find("source-navigator").is_some());
    });
    assert!(visual.debug_bounds("workspace-page-transition").is_none());
    visual.update(|window, cx| {
        cx.set_reduce_motion(false);
        draw(window, cx);
    });
    assert!(visual.debug_bounds("workspace-page-transition").is_none());
}

#[gpui_kit::test]
fn maximizing_and_restoring_slide_the_new_page_without_leaving_an_old_page(
    cx: &mut TestAppContext,
) {
    let mut preferences = layout::LayoutState::default();
    preferences.workspace_pinned = true;
    let (home, visual) = setup_initialized(cx, preferences, false, |home, window, cx| {
        load_transcript(home, window, cx, 8);
    });
    let before = frame(&home, visual);
    visual.update(|window, cx| {
        window.click("workspace-maximize", cx);
        assert!(window.try_find("session-title").is_none());
        assert_eq!(window.find_all("toggle-workspace").len(), 1);
    });
    let entering = visual.debug_bounds("workspace-page-transition").unwrap();
    assert!(entering.origin.x > before.left.right());
    assert!(visual.debug_bounds("conversation-reading-column").is_none());
    advance(visual, 120);
    visual.update(|window, cx| window.click("workspace-maximize", cx));
    let entering = visual.debug_bounds("workspace-page-transition").unwrap();
    assert!(entering.origin.x < before.left.right());
    assert!(visual.debug_bounds("conversation-reading-column").is_some());

    visual.simulate_resize(size(px(1800.), px(800.)));
    visual.update(draw);
    assert!(visual.debug_bounds("workspace-page-transition").is_none());
    assert!(visual.update(|_, cx| !home.read(cx).pane_layout.maximized));
}
