use gpui_kit::component::Root;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{AppContext as _, ElementId, ScrollDelta, TestAppContext, point, px, size};
use gupi_conversation::conversation::{ConversationState, Session};
use gupi_conversation::session_catalog::SessionInfo;
use gupi_settings::{i18n, layout};
use serde_json::json;

use crate::home::{HomeView, TestLayoutDirectory};

fn mount(
    cx: &mut TestAppContext,
    messages: impl IntoIterator<Item = serde_json::Value>,
) -> (&mut gpui_kit::VisualTestContext, tempfile::TempDir) {
    let layout_directory = tempfile::tempdir().unwrap();
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.set_reduce_motion(true);
        crate::host::install_headless(cx);
        app_theme::init(cx);
        gupi_settings::theme::init(cx);
        i18n::apply(Default::default(), cx);
        gpui_tokio::init(cx);
        gupi_pi_runtime::init(cx);
        cx.set_global(layout::LayoutState::default());
        cx.set_global(TestLayoutDirectory(layout_directory.path().into()));
    });
    let state = cx.new(|cx| {
        let mut state = ConversationState::temporary("unused".into(), cx);
        let mut session = Session::new(
            SessionInfo::new(Default::default(), "a".into(), "/repo".into()),
            String::new(),
        );
        let mut parent = None;
        let entries = messages
            .into_iter()
            .enumerate()
            .map(|(index, message)| {
                let id = format!("entry-{index}");
                let entry = serde_json::from_value(json!({
                    "id":id,"parentId":parent,"timestamp":"2026-12-10T00:00:00Z",
                    "type":"message","message":message
                }))
                .unwrap();
                parent = Some(id);
                entry
            })
            .collect();
        session.replace_entries_for_test(pi_rpc::protocol::Entries {
            entries,
            leaf_id: parent,
        });
        state.sessions_for_test().insert("a".into(), session);
        *state.selected_for_test() = Some("a".into());
        state
    });
    let (_, visual) = cx.add_window_view(|window, cx| {
        let view = cx.new(|cx| HomeView::with_state(state.clone(), window, cx));
        Root::new(view, window, cx)
    });
    (visual, layout_directory)
}

#[gpui_kit::test]
fn routed_answer_keeps_its_own_label_and_copy_at_narrow_width(cx: &mut TestAppContext) {
    use gupi_settings::config::{AppConfig, ThemeMode};
    use std::time::Duration;

    let long_id = "目录".repeat(30) + "/" + &"longmodel".repeat(25);
    let (visual, _dir) = mount(
        cx,
        [
            json!({"role":"user","timestamp":1,"content":"First"}),
            json!({"role":"assistant","timestamp":2,"stopReason":"stop","content":"Routed answer",
            "provider":"fixture","model":"fixture/auto","responseModel":long_id}),
            json!({"role":"user","timestamp":3,"content":"Second"}),
            json!({"role":"assistant","timestamp":4,"stopReason":"stop","content":"Same model",
            "provider":"fixture","model":"ordinary","responseModel":"ordinary","usage":{"totalTokens":25}}),
        ],
    );
    visual.simulate_resize(size(px(420.), px(800.)));
    for theme in [ThemeMode::Light, ThemeMode::Dark] {
        visual.update(|window, cx| {
            let mut config = AppConfig::default();
            config.theme = theme;
            gupi_settings::theme::apply(&config, window, cx);
            window.render_frame(cx);
            assert!(window.find("response-model-a-entry-1").visible());
            assert!(window.try_find("response-model-a-entry-3").is_none());
            assert!(window.find("copy-a-entry-1").visible());
            window.hover("usage-trigger-a-entry-1", cx);
        });
        visual.executor().advance_clock(Duration::from_millis(700));
        visual.run_until_parked();
        visual.update(|window, cx| {
            window.render_frame(cx);
            assert!(window.find("usage-details-a-entry-1").visible());
        });
    }
    visual.update(|window, cx| {
        window.click("copy-a-entry-3", cx);
        assert_eq!(
            cx.read_from_clipboard()
                .and_then(|item| item.text())
                .as_deref(),
            Some("Same model"),
        );
    });
}

#[gpui_kit::test]
fn tool_time_wraps_within_its_trigger_when_they_cannot_fit_on_one_line(cx: &mut TestAppContext) {
    let (visual, _dir) = mount(
        cx,
        [
            json!({"role":"user","timestamp":1,"content":"Run the check"}),
            json!({"role":"assistant","timestamp":2,"stopReason":"toolUse","content":[
                {"type":"toolCall","id":"timed","name":"bash","arguments":{"command":"check"}}
            ]}),
            json!({"role":"toolResult","timestamp":3,"toolCallId":"timed","toolName":"bash",
            "isError":true,"content":"failed","durationMs":u64::MAX}),
        ],
    );
    let trigger = (ElementId::from("a-tool-preview-tool-timed"), "trigger");
    let height = |visual: &mut gpui_kit::VisualTestContext, width| {
        visual.simulate_resize(size(px(width), px(800.)));
        visual.run_until_parked();
        visual.update(|window, cx| {
            window.render_frame(cx);
            let timing = window.find("tool-duration-tool-timed");
            let step = window.find(trigger.clone());
            assert!(timing.visible());
            assert!(step.bounds().contains(&timing.bounds().center()));
            step.bounds().size.height
        })
    };
    let wide = height(visual, 420.);
    let narrow = height(visual, 225.);
    assert!(narrow > wide);
    assert_eq!(height(visual, 420.), wide);
}

#[gpui_kit::test]
fn tool_steps_open_independently_and_copy_full_recorded_output(cx: &mut TestAppContext) {
    let first_output = "oldest\r\nsecond\r\nthird\r\nfourth\r\nfifth\r\n";
    let silent = format!("Set-Location '{}end'", "目录/".repeat(48));
    let (visual, _dir) = mount(
        cx,
        [
            json!({"role":"user","timestamp":1,"content":"Compare versions"}),
            json!({"role":"assistant","timestamp":2,"stopReason":"toolUse","content":[
                {"type":"toolCall","name":"bash","id":"first","arguments":{"command":"local --version"}},
                {"type":"toolCall","name":"powershell","id":"silent","arguments":{"command":silent}},
                {"type":"toolCall","name":"bash","id":"second","arguments":{"command":"ci --version"}},
                {"type":"toolCall","name":"extension","id":"empty","arguments":{}}
            ]}),
            json!({"role":"toolResult","timestamp":3,"toolCallId":"first","toolName":"bash","durationMs":0,"content":[{"type":"text","text":first_output}]}),
            json!({"role":"toolResult","timestamp":4,"toolCallId":"silent","toolName":"powershell","content":[]}),
            json!({"role":"toolResult","timestamp":4,"toolCallId":"second","toolName":"bash","content":[{"type":"text","text":"v24.18.0"}]}),
            json!({"role":"toolResult","timestamp":5,"toolCallId":"empty","toolName":"extension","content":[]}),
            json!({"role":"assistant","timestamp":6,"stopReason":"stop","content":"Done"}),
        ],
    );
    visual.simulate_resize(size(px(420.), px(900.)));
    visual.run_until_parked();
    let disclosure = |id| (ElementId::from(id), "trigger");
    visual.update(|window, cx| {
        window.render_frame(cx);
        window.click(disclosure("a-run-after-entry-0"), cx);
        window.click(disclosure("a-group-tool-first"), cx);
        let timed = "tool-duration-tool-first";
        assert!(window.find(timed).visible());
        assert!(window.try_find("tool-duration-tool-second").is_none());
        assert!(
            window
                .try_find(disclosure("a-tool-preview-tool-empty"))
                .is_none()
        );
        let silent_step = disclosure("a-tool-preview-tool-silent");
        window.click(silent_step.clone(), cx);
        assert!(
            window
                .find("tool-preview-a-tool-silent-input-body")
                .visible()
        );
        window.click("tool-preview-a-tool-silent-input-copy", cx);
        assert_eq!(
            cx.read_from_clipboard().and_then(|item| item.text()),
            Some(silent.clone())
        );
        assert!(window.try_find("tool-record-a-tool-silent").is_some());
        window.click(silent_step, cx);
        window.click(disclosure("a-tool-preview-tool-first"), cx);
        assert!(window.find(timed).visible());
        let copy = window.find("tool-preview-a-tool-first-output-copy");
        assert!(copy.visible());
        window.click("tool-preview-a-tool-first-output-copy", cx);
        assert_eq!(
            cx.read_from_clipboard()
                .and_then(|item| item.text())
                .as_deref(),
            Some(first_output)
        );
        assert!(window.find("tool-record-a-tool-first").visible());
        let second = disclosure("a-tool-preview-tool-second");
        window.scroll(
            "tool-preview-a-tool-first-output-body",
            ScrollDelta::Pixels(point(px(0.), px(-180.))),
            cx,
        );
        assert!(window.find(second.clone()).visible());
        window.click(second.clone(), cx);
        assert_eq!(
            window
                .find(disclosure("a-tool-preview-tool-first"))
                .expanded(),
            Some(true)
        );
        assert_eq!(window.find(second).expanded(), Some(true));
        assert!(window.try_find("tool-record-a-tool-second").is_none());
    });
}

fn open_run<'a>(
    cx: &'a mut TestAppContext,
    name: &str,
    arguments: serde_json::Value,
    content: serde_json::Value,
) -> (&'a mut gpui_kit::VisualTestContext, tempfile::TempDir) {
    let (visual, dir) = mount(
        cx,
        [
            json!({"role":"user","timestamp":1,"content":"Inspect the project"}),
            json!({"role":"assistant","timestamp":2,"stopReason":"toolUse","content":[
                {"type":"toolCall","name":name,"id":"call","arguments":arguments}
            ]}),
            json!({"role":"toolResult","timestamp":3,"toolCallId":"call","toolName":name,"content":content}),
            json!({"role":"assistant","timestamp":4,"stopReason":"stop","content":"Done"}),
        ],
    );
    visual.simulate_resize(size(px(1500.), px(900.)));
    visual.run_until_parked();
    visual.update(|window, cx| {
        window.render_frame(cx);
        window.click((ElementId::from("a-run-after-entry-0"), "trigger"), cx);
    });
    visual.run_until_parked();
    (visual, dir)
}

#[gpui_kit::test]
fn search_preview_recovers_the_query_only_when_the_title_clips(cx: &mut TestAppContext) {
    // Either field fits the inline budget alone. Together they need the full record.
    let path = "workspace/".repeat(8);
    let pattern = "conversation_tool_preview_preserves_the_complete_search_pattern";
    let (visual, _dir) = open_run(
        cx,
        "grep",
        json!({"path":path,"pattern":pattern}),
        json!([{"type":"text","text":"match"}]),
    );
    let trigger = (ElementId::from("a-tool-preview-tool-call"), "trigger");
    visual.update(|window, cx| window.click(trigger.clone(), cx));
    for (width, needs_record) in [(1500., false), (380., true), (1500., false)] {
        visual.simulate_resize(size(px(width), px(900.)));
        visual.run_until_parked();
        visual.update(|window, cx| {
            window.render_frame(cx);
            assert_eq!(window.find(trigger.clone()).expanded(), Some(true));
            assert!(
                window
                    .find("tool-preview-a-tool-call-output-body")
                    .visible()
            );
            assert_eq!(
                window
                    .try_find("tool-record-a-tool-call")
                    .is_some_and(|button| button.visible()),
                needs_record,
                "incorrect recovery action at {width}px"
            );
        });
    }
}

#[gpui_kit::test]
fn empty_read_exposes_a_disclosure_only_while_the_path_is_clipped(cx: &mut TestAppContext) {
    let (visual, _dir) = open_run(
        cx,
        "read",
        json!({"path":"crates/gupi-conversation-ui/src/home/messages/tool_details/preview.rs"}),
        json!([]),
    );
    let trigger = (ElementId::from("a-tool-preview-tool-call"), "trigger");
    for (width, clipped) in [(1500., false), (380., true), (1500., false)] {
        visual.simulate_resize(size(px(width), px(900.)));
        visual.run_until_parked();
        visual.update(|window, cx| {
            window.render_frame(cx);
            if clipped {
                window.click(trigger.clone(), cx);
                assert_eq!(window.find(trigger.clone()).expanded(), Some(true));
                assert!(window.try_find("tool-record-a-tool-call").is_none());
            } else {
                assert!(
                    window.try_find(trigger.clone()).is_none(),
                    "empty disclosure at {width}px"
                );
            }
        });
    }
}
