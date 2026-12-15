use crate::home::{HomeView, panes::tests::setup_initialized};
use gpui_kit::base::IndexPath;
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    App, Background, Bounds, ElementId, Entity, Focusable as _, ScaledPixels, TestAppContext,
    Window, px,
};
use gupi_conversation::history::HistoryDetail;
use gupi_settings::layout::LayoutState;
use serde_json::{Value, json};
use std::time::Duration;

fn history() -> pi_rpc::protocol::Entries {
    let mut entries = Vec::new();
    let mut leaf = None;
    let mut push = |id: String, message: Value| {
        entries.push(
            serde_json::from_value(json!({
                "type": "message",
                "id": id,
                "parentId": leaf,
                "timestamp": "2026-12-15T00:00:00Z",
                "message": message,
            }))
            .unwrap(),
        );
        leaf = Some(id);
    };
    push(
        "start".into(),
        json!({"role":"user","content":"Read the examples"}),
    );
    for step in 0..14 {
        push(
            format!("call-{step}"),
            json!({
                "role":"assistant","stopReason":"toolUse",
                "content":[{"type":"toolCall","id":format!("read-{step}"),"name":"read","arguments":{"path":format!("example-{step}.txt")}}]
            }),
        );
        push(
            format!("result-{step}"),
            json!({
                "role":"toolResult","toolCallId":format!("read-{step}"),"toolName":"read",
                "content":[{"type":"text","text":"Example content"}]
            }),
        );
    }
    push(
        "answer".into(),
        json!({"role":"assistant","stopReason":"stop","content":"Done"}),
    );
    pi_rpc::protocol::Entries {
        entries,
        leaf_id: leaf,
    }
}

fn confirm(home: &Entity<HomeView>, entry: &str, window: &mut Window, cx: &mut App) {
    let list = home.read(cx).history_list.clone();
    list.update(cx, |list, cx| {
        let index = list
            .delegate()
            .rows
            .iter()
            .position(|row| row.id == entry)
            .unwrap();
        list.set_selected_index(Some(IndexPath::new(index)), window, cx);
        list.focus_handle(cx).focus(window, cx);
    });
    window.press("enter", cx);
}

fn short_lines(window: &Window, ink: Background) -> Vec<Bounds<ScaledPixels>> {
    window
        .painted_quads()
        .iter()
        .filter_map(|quad| {
            (quad.background == ink
                && quad.bounds.size.width == px(2.).scale(window.scale_factor()))
            .then_some(quad.bounds)
        })
        .collect()
}

#[gpui_kit::test]
fn history_marks_the_visible_tool_only_after_the_group_scrolls(cx: &mut TestAppContext) {
    let mut preferences = LayoutState::default();
    preferences.history_pinned = true;
    let (home, visual) = setup_initialized(cx, preferences, false, |home, window, cx| {
        cx.set_reduce_motion(false);
        home.update(cx, |home, cx| {
            home.history_detail = HistoryDetail::All;
            home.state.update(cx, |state, _| {
                state
                    .sessions_for_test()
                    .get_mut("empty")
                    .unwrap()
                    .replace_entries_for_test(history());
            });
            home.sync(true, window, cx);
        });
    });
    let step = (
        ElementId::from("empty-tool-preview-tool-read-13"),
        "trigger",
    );
    visual.update(|window, cx| {
        assert!(short_lines(window, cx.theme().primary.into()).is_empty());
        confirm(&home, "result-13", window, cx);
    });
    visual.update(|window, cx| {
        window.render_frame(cx);
        assert_eq!(
            home.read(cx).views["empty"].preview.as_deref(),
            Some("result-13")
        );
        assert!(short_lines(window, cx.theme().primary.into()).is_empty());
    });
    let mut marked = None;
    for _ in 0..16 {
        visual.executor().advance_clock(Duration::from_millis(16));
        visual.update(|window, cx| {
            window.render_frame(cx);
            let marks = short_lines(window, cx.theme().primary.into());
            if marks.is_empty() {
                return;
            }
            assert_eq!(marks.len(), 1);
            let title = window.find(step.clone());
            assert!(title.visible());
            assert!(title.bounds().top().scale(window.scale_factor()) <= marks[0].top());
            assert!(marks[0].top() < title.bounds().bottom().scale(window.scale_factor()));
            marked = Some(marks[0]);
        });
        if marked.is_some() {
            break;
        }
    }
    let marked = marked.expect("a visible tool reached by history must be marked");
    let in_gutter = |bounds: Bounds<ScaledPixels>| {
        bounds.left() == marked.left() && bounds.size.width == marked.size.width
    };

    visual.executor().advance_clock(Duration::from_millis(100));
    visual.update(|window, cx| {
        window.render_frame(cx);
        let fade = window
            .painted_quads()
            .into_iter()
            .find(|quad| in_gutter(quad.bounds))
            .expect("the mark still occupies the landing position during its fade");
        assert_ne!(fade.background, cx.theme().primary.into());
    });
    visual.executor().advance_clock(Duration::from_millis(200));
    visual.update(|window, cx| {
        window.render_frame(cx);
        window.render_frame(cx);
        assert!(
            window
                .painted_quads()
                .iter()
                .all(|quad| !in_gutter(quad.bounds))
        );
        confirm(&home, "start", window, cx);
    });
    visual.update(|window, cx| {
        window.render_frame(cx);
        assert!(window.find("user-text-empty-start").visible());
        assert_eq!(short_lines(window, cx.theme().primary.into()).len(), 1);
        cx.set_reduce_motion(true);
        window.render_frame(cx);
        assert!(short_lines(window, cx.theme().primary.into()).is_empty());
        confirm(&home, "start", window, cx);
    });
    visual.update(|window, cx| {
        window.render_frame(cx);
        assert!(window.find("user-text-empty-start").visible());
        cx.set_reduce_motion(false);
        window.render_frame(cx);
        assert!(short_lines(window, cx.theme().primary.into()).is_empty());
    });
}
