use gpui_kit::component::Root;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{AppContext as _, ElementId, ScrollDelta, TestAppContext, point, px, size};
use gupi_conversation::conversation::{ConversationState, Session};
use gupi_conversation::session_catalog::SessionInfo;
use gupi_settings::{i18n, layout};
use serde_json::json;

use crate::home::{HomeView, TestLayoutDirectory};

#[gpui_kit::test]
fn tool_steps_open_independently_and_copy_full_recorded_output(cx: &mut TestAppContext) {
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
    let first_output = "oldest\r\nsecond\r\nthird\r\nfourth\r\nfifth\r\n";
    let silent = format!("Set-Location '{}end'", "目录/".repeat(48));
    let state = cx.new(|cx| {
        let mut state = ConversationState::temporary("unused".into(), cx);
        let mut session = Session::new(
            SessionInfo::new(Default::default(), "a".into(), "/repo".into()),
            String::new(),
        );
        let messages = [
            json!({"role":"user","timestamp":1,"content":"Compare versions"}),
            json!({"role":"assistant","timestamp":2,"stopReason":"toolUse","content":[
                {"type":"toolCall","name":"bash","id":"first","arguments":{"command":"local --version"}},
                {"type":"toolCall","name":"powershell","id":"silent","arguments":{"command":silent}},
                {"type":"toolCall","name":"bash","id":"second","arguments":{"command":"ci --version"}},
                {"type":"toolCall","name":"extension","id":"empty","arguments":{}}
            ]}),
            json!({"role":"toolResult","timestamp":3,"toolCallId":"first","toolName":"bash","content":[{"type":"text","text":first_output}]}),
            json!({"role":"toolResult","timestamp":4,"toolCallId":"silent","toolName":"powershell","content":[]}),
            json!({"role":"toolResult","timestamp":4,"toolCallId":"second","toolName":"bash","content":[{"type":"text","text":"v24.18.0"}]}),
            json!({"role":"toolResult","timestamp":5,"toolCallId":"empty","toolName":"extension","content":[]}),
            json!({"role":"assistant","timestamp":6,"stopReason":"stop","content":"Done"}),
        ];
        let mut parent = None;
        let entries = messages.into_iter().enumerate().map(|(index, message)| {
            let id = format!("entry-{index}");
            let entry = serde_json::from_value(json!({
                "id":id,"parentId":parent,"timestamp":"2026-12-10T00:00:00Z",
                "type":"message","message":message
            })).unwrap();
            parent = Some(id);
            entry
        }).collect();
        session.replace_entries_for_test(pi_rpc::protocol::Entries { entries, leaf_id: parent });
        state.sessions_for_test().insert("a".into(), session);
        *state.selected_for_test() = Some("a".into());
        state
    });
    let (_, visual) = cx.add_window_view(|window, cx| {
        let view = cx.new(|cx| HomeView::with_state(state.clone(), window, cx));
        Root::new(view, window, cx)
    });
    visual.simulate_resize(size(px(420.), px(900.)));
    visual.run_until_parked();
    let disclosure = |id| (ElementId::from(id), "trigger");
    visual.update(|window, cx| {
        window.render_frame(cx);
        window.click(disclosure("a-run-after-entry-0"), cx);
        window.click(disclosure("a-group-tool-first"), cx);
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
