use crate::home::panes::tests::setup_initialized;
use gpui_kit::test::{TestEventExt as _, TestQueryExt as _, TestWindowExt as _};
use gpui_kit::{App, ClipboardItem, ElementId, TestAppContext, Window};
use gupi_conversation::conversation::test_support::CoreRead;
use gupi_conversation::conversation::{Session, SessionError};
use gupi_conversation::session_catalog::SessionInfo;
use gupi_settings::config::AppLanguage;
use gupi_settings::layout;
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[cfg(windows)]
const PROJECT: &str = "C:/fixtures/workspace";
#[cfg(not(windows))]
const PROJECT: &str = "/fixtures/workspace";

fn project_id(control: &'static str) -> ElementId {
    (
        ElementId::from(Arc::<Path>::from(Path::new(PROJECT))),
        control,
    )
        .into()
}

fn session(index: usize) -> (String, Session) {
    let key = format!("session-{index}");
    let mut info = SessionInfo::new(
        format!("/fixtures/history/{key}.jsonl").into(),
        key.clone(),
        PROJECT.into(),
    );
    info.name = Some(format!("Conversation {index}"));
    (key, Session::new(info, String::new()))
}

fn menu_click(label: &str, window: &mut Window, cx: &mut App) {
    let mut menu = window.within("popup-menu");
    let item = menu.find_by_label(label);
    menu.click(item.path().last().unwrap().clone(), cx);
}

#[gpui_kit::test]
fn project_and_session_menus_act_on_the_row_without_selecting_it(cx: &mut TestAppContext) {
    let (home, visual) =
        setup_initialized(cx, layout::LayoutState::default(), false, |home, _, cx| {
            gupi_settings::i18n::apply(AppLanguage::English, cx);
            let state = home.read(cx).state.clone();
            state.update(cx, |state, cx| {
                let (key, current) = session(0);
                let (other_key, mut other) = session(1);
                *other.unread_for_test() = true;
                *other.error_for_test() = Some(SessionError::Runtime("Unavailable".into()));
                *state.sessions_for_test() = [(key.clone(), current), (other_key, other)].into();
                state.select_existing(&key, cx);
                gupi_conversation::conversation::notify(cx);
            });
        });
    visual.update(|window, cx| {
        let project = project_id("project");
        assert_eq!(window.find(project.clone()).expanded(), Some(false));
        assert!(window.try_find("session-session-1").is_none());

        let unread = window.find("project-unread").bounds();
        assert!(window.find("current-project").visible());
        window.hover(project_id("project-menu"), cx);
        assert_eq!(window.find("project-unread").bounds(), unread);
        assert!(window.find("project-unread").visible());
        window.click(project_id("project-menu"), cx);
        assert!(window.find("project-unread").visible());
        menu_click("Copy project folder path", window, cx);
        assert_eq!(
            cx.read_from_clipboard().and_then(|item| item.text()),
            Some(PROJECT.into())
        );
        assert_eq!(window.find(project.clone()).expanded(), Some(false));

        window.click(project.clone(), cx);
        assert_eq!(window.find(project.clone()).expanded(), Some(true));
        assert_eq!(window.find(project.clone()).focused(), Some(true));
    });

    visual.update(|window, cx| {
        window.press("shift-f10", cx);
    });
    visual.run_until_parked();
    visual.update(|window, cx| {
        window.render_frame(cx);
        assert!(
            window
                .try_find_by_label("Copy project folder path")
                .is_some_and(|item| item.visible()),
            "Shift+F10 should open the focused project's menu"
        );
        window.press("escape", cx);
    });
    visual.run_until_parked();
    visual.update(|window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find(project_id("project")).focused(), Some(true));
        window.press("tab", cx);
        assert_eq!(
            window.find(project_id("project-menu")).focused(),
            Some(true)
        );
        window.press("enter", cx);
    });
    visual.run_until_parked();
    visual.update(|window, cx| {
        window.render_frame(cx);
        assert!(
            window
                .try_find_by_label("Copy project folder path")
                .is_some_and(|item| item.visible()),
            "Enter on the project menu button should open that menu"
        );
        window.press("escape", cx);
    });
    visual.run_until_parked();
    visual.update(|window, cx| {
        window.render_frame(cx);
        assert_eq!(
            window.find(project_id("project-menu")).focused(),
            Some(true)
        );
        let project = project_id("project");
        window.press("shift-tab", cx);
        assert_eq!(window.find(project.clone()).focused(), Some(true));
        window.key_down("space", false, cx);
        window.key_up("space", cx);
        assert_eq!(window.find(project.clone()).expanded(), Some(false));
        window.press("enter", cx);
        assert_eq!(window.find(project.clone()).expanded(), Some(true));

        let other = ElementId::from("session-session-1");
        let other_menu = (other.clone(), "menu");
        let row = (other.clone(), "row");
        let status = window.within(row.clone()).find("session-status").bounds();
        assert_eq!(window.find(other.clone()).selected(), Some(false));
        assert!(status.right() <= window.find(other_menu.clone()).bounds().left());
        window.hover(other_menu.clone(), cx);
        let hovered = window.within(row).find("session-status");
        assert_eq!(hovered.bounds(), status);
        assert!(hovered.visible());

        window.right_click(other.clone(), cx);
    });
    visual.run_until_parked();
    visual.update(|window, cx| {
        window.render_frame(cx);
        let other = ElementId::from("session-session-1");
        assert!(
            window
                .within((other.clone(), "row"))
                .find("session-status")
                .visible()
        );
        menu_click("Copy session file path", window, cx);
        assert_eq!(
            cx.read_from_clipboard()
                .and_then(|item| item.text())
                .as_deref(),
            Some("/fixtures/history/session-1.jsonl")
        );
        cx.write_to_clipboard(ClipboardItem::new_string(String::new()));
    });
    visual.run_until_parked();
    visual.update(|window, cx| {
        let other = ElementId::from("session-session-1");
        window.click((other.clone(), "menu"), cx);
        menu_click("Copy session file path", window, cx);
        assert_eq!(
            cx.read_from_clipboard()
                .and_then(|item| item.text())
                .as_deref(),
            Some("/fixtures/history/session-1.jsonl")
        );

        let state = home.read(cx).state.clone();
        let conversations = state.read(cx);
        assert_eq!(conversations.selected().as_deref(), Some("session-0"));
        assert!(
            !conversations
                .sessions()
                .values()
                .any(|session| session.has_instance())
        );
        assert_eq!(window.find(project_id("project")).expanded(), Some(true));

        // Keep session loading pending on the test executor when the row is opened.
        state.update(cx, |state, cx| {
            let target = state.sessions_for_test().get_mut("session-1").unwrap();
            *target.core_read_for_test() = CoreRead::CheckingFile {
                _task: cx.spawn(async |_, _| std::future::pending().await),
            };
        });
        window.click(other, cx);
        assert_eq!(
            home.read(cx).state.read(cx).selected().as_deref(),
            Some("session-1")
        );
    });
}

#[gpui_kit::test]
fn sidebar_more_counts_only_hidden_sessions(cx: &mut TestAppContext) {
    let mut preferences = layout::LayoutState::default();
    preferences.set_sidebar_expanded_projects([PathBuf::from(PROJECT)]);
    let (home, visual) = setup_initialized(cx, preferences, false, |home, _, cx| {
        gupi_settings::i18n::apply(AppLanguage::English, cx);
        let state = home.read(cx).state.clone();
        state.update(cx, |state, cx| {
            *state.sessions_for_test() = (0..6).map(session).collect();
            state.select_existing("session-5", cx);
            gupi_conversation::conversation::notify(cx);
        });
    });
    let more = project_id("show-more");
    visual.update(|window, cx| {
        assert!(window.find("session-session-5").visible());
        assert!(window.try_find(more.clone()).is_none());
        let state = home.read(cx).state.clone();
        state.update(cx, |state, cx| {
            let (key, session) = session(6);
            state.sessions_for_test().insert(key, session);
            state.select_existing("session-6", cx);
            gupi_conversation::conversation::notify(cx);
        });
    });
    visual.run_until_parked();
    visual.update(|window, cx| {
        window.render_frame(cx);
        assert!(window.find("session-session-6").visible());
        assert!(window.try_find("session-session-5").is_none());
        let label = window.find(more.clone());
        assert_eq!(
            label.label().unwrap().replace(['\u{2068}', '\u{2069}'], ""),
            "Show 1 more"
        );
        window.click(more.clone(), cx);
        assert!(window.find("session-session-5").visible());
        assert_eq!(window.find(more.clone()).label(), Some("Collapse list"));
        window.click(project_id("project"), cx);
        assert!(window.try_find("session-session-6").is_none());
        window.click(project_id("project"), cx);
        assert_eq!(window.find(more).label(), Some("Collapse list"));
    });
}

#[gpui_kit::test]
fn deleting_the_last_session_in_a_project_returns_focus_to_sidebar_search(cx: &mut TestAppContext) {
    let mut preferences = layout::LayoutState::default();
    preferences.set_sidebar_expanded_projects([PathBuf::from(PROJECT)]);
    let (home, visual) = setup_initialized(cx, preferences, false, |home, _, cx| {
        gupi_settings::i18n::apply(AppLanguage::English, cx);
        let state = home.read(cx).state.clone();
        state.update(cx, |state, cx| {
            let (key, mut draft) = session(0);
            draft.info_for_test().path.clear();
            *state.sessions_for_test() = [(key.clone(), draft)].into();
            state.select_existing(&key, cx);
            gupi_conversation::conversation::notify(cx);
        });
    });
    visual.update(|window, cx| {
        window.click((ElementId::from("session-session-0"), "menu"), cx);
        let item = window.find_by_label("Move to Trash");
        assert!(item.visible());
        assert_eq!(item.disabled(), None);
        menu_click("Move to Trash", window, cx);
        assert_eq!(window.find("search-sessions").focused(), Some(true));
    });
    visual.run_until_parked();
    visual.update(|window, cx| {
        window.render_frame(cx);
        assert!(home.read(cx).state.read(cx).selected().is_none());
        assert!(window.try_find(project_id("project")).is_none());
        assert_eq!(window.find("search-sessions").focused(), Some(true));
    });
}
