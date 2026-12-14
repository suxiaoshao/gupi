use super::*;
const SOURCES: [ChangeSource; 3] = [
    ChangeSource::Staged,
    ChangeSource::Unstaged,
    ChangeSource::Untracked,
];
use core::prelude::v1::test;
use gpui_kit::component::{
    Root,
    diff::{DiffLineRange, DiffMode, DiffSide},
};
use gpui_kit::test::{TestQueryExt, TestWindowExt};

fn mount(cx: &mut TestAppContext) -> (Entity<HomeView>, &mut VisualTestContext, tempfile::TempDir) {
    mount_view(cx, GitView::List)
}
fn mount_view(
    cx: &mut TestAppContext,
    view: GitView,
) -> (Entity<HomeView>, &mut VisualTestContext, tempfile::TempDir) {
    let fixture = tempfile::tempdir().unwrap();
    let path = fixture.path().join("state.toml");
    let mut saved = gupi_settings::layout::LayoutState::default();
    saved.git_view = view;
    gupi_settings::layout::save(&path, &saved).unwrap();
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::host::install_headless(cx);
        app_theme::init(cx);
        gupi_settings::theme::init(cx);
        gupi_settings::i18n::apply(Default::default(), cx);
        gupi_pi_runtime::init(cx);
        cx.set_global(gupi_settings::layout::read(&path).unwrap());
        cx.set_global(TestLayoutDirectory(fixture.path().to_owned()));
    });
    let state = cx.new(|cx| ConversationState::new("unused-pi".into(), cx));
    state.update(cx, |state, _| {
        let info = gupi_conversation::session_catalog::SessionInfo::new(
            Default::default(),
            "fixture".into(),
            fixture.path().into(),
        );
        state.sessions_for_test().insert(
            "fixture".into(),
            gupi_conversation::conversation::Session::new(info, String::new()),
        );
        *state.selected_for_test() = Some("fixture".into());
    });
    let mut home = None;
    let (_, visual) = cx.add_window_view(|window, cx| {
        let view = cx.new(|cx| HomeView::with_state(state, window, cx));
        home = Some(view.clone());
        Root::new(view, window, cx)
    });
    visual.simulate_resize(size(px(1600.), px(820.)));
    visual.update(|window, _| window.activate_window());
    visual.run_until_parked();
    let home = home.unwrap();
    visual.update(|window, cx| home.update(cx, |home, cx| home.open_git_changes(window, cx)));
    visual.run_until_parked();
    (home, visual, fixture)
}

fn ready(home: &mut HomeView, window: &mut Window, cx: &mut Context<HomeView>) {
    let tab = home.git_mut().unwrap();
    tab.loading = false;
    tab.apply_files(
        vec![
            (
                ChangeSource::Staged,
                vec![Change::for_test("a.rs".into(), ChangeKind::Modified)],
                None,
            ),
            (
                ChangeSource::Unstaged,
                ["a.rs", "b.rs", "dir/c.rs"]
                    .into_iter()
                    .map(|p| Change::for_test(p.into(), ChangeKind::Modified))
                    .collect(),
                None,
            ),
            (
                ChangeSource::Untracked,
                vec![Change::for_test("new.txt".into(), ChangeKind::Added)],
                None,
            ),
        ],
        window,
        cx,
    );
    display(
        tab,
        ChangeContent::for_test("old\n".into(), "new\n".into()),
        cx,
    );
    home.apply_reader_options(cx);
    cx.notify();
}
fn display(tab: &mut GitTab, content: ChangeContent, cx: &mut App) {
    let id = tab.selected.clone().unwrap();
    let entry = tab.selected_entry().unwrap().clone();
    let comparison = tab.current_body().map(|body| body.normalized.clone());
    let prepared = Prepared::new(entry.path(), content, comparison.as_ref()).unwrap();
    let previous = tab
        .body
        .take()
        .filter(|(old, _)| *old == id)
        .map(|(_, loaded)| loaded);
    tab.body = Some((id, Loaded::new(entry, prepared, previous, cx)));
}

#[gpui_kit::test]
fn grouped_git_search_navigation_and_empty_sections(cx: &mut TestAppContext) {
    let (home, visual, _fixture) = mount(cx);
    visual.update(|window, cx| {
        home.update(cx, |home, cx| {
            assert!(home.active_git().unwrap().loading);
            ready(home, window, cx);
            let tab = home.active_git().unwrap();
            assert_eq!(tab.rows.len(), 5);
            assert_ne!(tab.rows[0].path, tab.rows[1].path);
            assert!(tab.list_task.is_none() && tab.body_task.is_none() && tab.poll.is_none());
        })
    });
    visual.run_until_parked();
    visual.update(|window, cx| {
        window.draw(cx).clear(cx);
        assert_ne!(window.find("diff-next-file").disabled(), Some(true));
        window.click("diff-next-file", cx);
    });
    visual.run_until_parked();
    visual.update(|window, cx| {
        home.update(cx, |home, cx| {
            assert_eq!(
                home.active_git().unwrap().selected_source(),
                Some(ChangeSource::Unstaged)
            );
            let tab = home.git_mut().unwrap();
            tab.filter
                .update(cx, |input, cx| input.set_value("new", window, cx));
            home.filter_git(window, cx);
            assert_eq!(home.active_git().unwrap().rows.len(), 1);
            assert_eq!(
                home.active_git().unwrap().selected_source(),
                Some(ChangeSource::Untracked)
            );
            home.toggle_git_group(Group::Staged, window, cx);
            let tab = home.active_git().unwrap();
            assert!(
                tab.list
                    .read(cx)
                    .delegate()
                    .items
                    .iter()
                    .any(|item| matches!(item, Item::Group(Group::Staged, 0, _)))
            );
        })
    });
}
#[gpui_kit::test]
fn reader_preferences_preserve_selection_and_collapse_only_current_file(cx: &mut TestAppContext) {
    let (home, visual, _fixture) = mount(cx);
    visual.update(|window, cx| {
        home.update(cx, |home, cx| {
            ready(home, window, cx);
            let tab = home.active_git().unwrap();
            let id = tab.selected.clone().unwrap();
            let state = tab
                .current_body()
                .unwrap()
                .block
                .as_ref()
                .unwrap()
                .state()
                .unwrap()
                .clone();
            state.update(cx, |s, cx| {
                s.set_selected_lines(
                    Some(DiffLineRange::new("file", DiffSide::Modified, 1, 1)),
                    cx,
                )
            });
            home.workspace_layout.main_width = 1000.;
            home.reader_command(reader::Command::Split, window, cx);
            assert_eq!(state.read(cx).mode(), DiffMode::Split);
            home.workspace_layout.main_width = 300.;
            home.apply_reader_options(cx);
            assert_eq!(state.read(cx).mode(), DiffMode::Unified);
            assert!(home.active_git().unwrap().options.split);
            home.workspace_layout.main_width = 1000.;
            home.apply_reader_options(cx);
            assert_eq!(state.read(cx).mode(), DiffMode::Split);
            let selected = state.read(cx).selected_lines();
            home.reader_command(reader::Command::Wrap, window, cx);
            home.reader_command(reader::Command::Word, window, cx);
            assert_eq!(state.read(cx).selected_lines(), selected);
            home.reader_command(reader::Command::ToggleFile, window, cx);
            assert!(state.read(cx).is_file_collapsed("file"));
            home.select_git_file(
                identity(ChangeSource::Unstaged, std::path::Path::new("b.rs")),
                window,
                cx,
            );
            let tab = home.git_mut().unwrap();
            display(
                tab,
                ChangeContent::for_test("old\n".into(), "new\n".into()),
                cx,
            );
            let block = tab.current_body().unwrap().block.as_ref().unwrap();
            assert!(!block.state().unwrap().read(cx).is_file_collapsed("file"));
            home.select_git_file(id.clone(), window, cx);
            assert!(home.active_git().unwrap().collapsed.contains(&id));
        })
    });
}
#[gpui_kit::test]
fn filter_discards_failed_body_on_selection_change(cx: &mut TestAppContext) {
    let (home, visual, _fixture) = mount(cx);
    visual.update(|window, cx| {
        home.update(cx, |home, cx| {
            ready(home, window, cx);
            let tab = home.git_mut().unwrap();
            tab.body_error = Some("error a".into());
            let generation = tab.body_generation;
            tab.filter
                .update(cx, |input, cx| input.set_value("b.rs", window, cx));
            home.filter_git(window, cx);
            let tab = home.active_git().unwrap();
            assert_eq!(
                tab.selected_entry().unwrap().path(),
                std::path::Path::new("b.rs")
            );
            assert!(tab.body_error.is_none());
            assert!(tab.body_generation > generation);
            let tab = home.git_mut().unwrap();
            tab.filter
                .update(cx, |input, cx| input.set_value("missing", window, cx));
            home.filter_git(window, cx);
            assert!(home.active_git().unwrap().selected.is_none());
        })
    });
}
fn recover_empty_git_filter(cx: &mut TestAppContext, lose_match_on_refresh: bool) {
    use gpui_kit::test::TestEventExt as _;

    fn focus_filter(window: &mut Window, cx: &mut App) {
        let placeholder = t(cx, "diff-filter");
        let filter = window
            .elements()
            .into_iter()
            .find(|item| item.visible() && item.placeholder() == Some(placeholder.as_str()))
            .expect("the Git filter should be reachable");
        let center = filter.bounds().center();
        window.pointer_move(center, None, cx);
        window.pointer_down(center, MouseButton::Left, cx);
        window.pointer_up(center, MouseButton::Left, cx);
    }

    let (home, visual, _fixture) = mount(cx);
    visual.update(|window, cx| home.update(cx, |home, cx| ready(home, window, cx)));
    visual.run_until_parked();
    visual.update(|window, cx| {
        window.render_frame(cx);
        focus_filter(window, cx);
        window.input(
            if lose_match_on_refresh {
                "new.txt"
            } else {
                "no-match"
            },
            cx,
        );
    });
    visual.run_until_parked();
    if !lose_match_on_refresh {
        visual.update(|window, cx| {
            window.render_frame(cx);
            assert!(home.read(cx).active_git().unwrap().selected.is_none());
            assert!(window.find("git-body").visible());
            assert!(window.find("git-refresh").visible());
            assert!(window.try_find("workspace-navigator").is_none());
        });
    }

    visual.simulate_resize(size(px(740.), px(820.)));
    visual.run_until_parked();
    if lose_match_on_refresh {
        visual.update(|window, cx| {
            window.render_frame(cx);
            assert!(window.find("git-body").visible());
            assert!(home.read(cx).workspace_layout.compact);
            home.update(cx, |home, cx| {
                let tab = home.git_mut().unwrap();
                assert_eq!(
                    tab.selected_entry().unwrap().path(),
                    std::path::Path::new("new.txt")
                );
                // Refresh applies its per-source results here. The test
                // supplies that snapshot because Git I/O is disabled.
                tab.apply_files(vec![(ChangeSource::Untracked, vec![], None)], window, cx);
                cx.notify();
            });
        });
        visual.run_until_parked();
    }
    visual.update(|window, cx| {
        window.render_frame(cx);
        assert!(home.read(cx).active_git().unwrap().selected.is_none());
        assert!(
            window.find("git-body").visible(),
            "the empty result must remain visible until the user opens the list"
        );
        let show = window.find("workspace-navigator");
        assert!(show.visible());
        assert_eq!(show.label(), Some(t(cx, "diff-show-git-list").as_str()));
        window.click("workspace-navigator", cx);
        assert!(window.try_find("git-body").is_none());
        focus_filter(window, cx);
        window.press("secondary-a", cx);
        window.press("backspace", cx);
    });
    visual.run_until_parked();
    let file = visual.update(|window, cx| {
        window.render_frame(cx);
        let file = identity(ChangeSource::Unstaged, std::path::Path::new("b.rs"));
        let row = format!("git-file-{file}");
        assert!(
            window.find(row.clone()).visible(),
            "clearing the filter must restore the file list"
        );
        window.click(row, cx);
        file
    });
    visual.run_until_parked();
    visual.update(|window, cx| {
        window.render_frame(cx);
        assert!(window.find("git-body").visible());
        assert_eq!(
            home.read(cx).active_git().unwrap().selected.as_deref(),
            Some(file.as_str())
        );
    });
}

#[gpui_kit::test]
fn compact_git_empty_filter_can_reopen_the_list(cx: &mut TestAppContext) {
    recover_empty_git_filter(cx, false);
}

#[gpui_kit::test]
fn compact_git_filter_can_reopen_the_list_after_refresh_removes_the_last_match(
    cx: &mut TestAppContext,
) {
    recover_empty_git_filter(cx, true);
}

#[gpui_kit::test]
fn static_refresh_keeps_geometry_scroll_selection_and_pending_body(cx: &mut TestAppContext) {
    let (home, visual, _fixture) = mount(cx);
    let state = visual.update(|window, cx| {
        home.update(cx, |home, cx| {
            ready(home, window, cx);
            let tab = home.git_mut().unwrap();
            let extra = (0..100)
                .map(|i| Change::for_test(format!("file-{i:03}.rs").into(), ChangeKind::Modified))
                .collect();
            tab.apply_files(vec![(ChangeSource::Untracked, extra, None)], window, cx);
            let old = (0..300)
                .map(|i| format!("old row {i}\n"))
                .collect::<String>();
            let new = (0..300)
                .map(|i| format!("new row {i}\n"))
                .collect::<String>();
            display(tab, ChangeContent::for_test(old, new), cx);
            let loaded = tab.current_body().unwrap();
            let state = loaded.block.as_ref().unwrap().state().unwrap().clone();
            state.update(cx, |s, cx| {
                s.set_selected_lines(
                    Some(DiffLineRange::new("file", DiffSide::Modified, 1, 1)),
                    cx,
                )
            });
            tab.list
                .read(cx)
                .scroll_handle()
                .base_handle()
                .set_offset(point(px(0.), px(-120.)));
            state
        })
    });
    visual.run_until_parked();
    let (header, body) = visual.update(|window, cx| {
        window.draw(cx).clear(cx);
        (
            window.find("git-file-header").bounds(),
            window.find("git-body").bounds(),
        )
    });
    // Kit exposes the source text as the accessibility value of each line.
    let source_lines = |window: &mut Window| {
        window
            .within("git-body")
            .find_all("source")
            .into_iter()
            .filter_map(|e| e.value().map(|text| (text.to_owned(), e.bounds())))
            .collect::<Vec<_>>()
    };
    let before_scroll = visual.update(|window, _| source_lines(window));
    visual.simulate_event(ScrollEvent {
        position: body.center(),
        delta: ScrollDelta::Pixels(point(px(0.), px(-180.))),
        ..Default::default()
    });
    visual.run_until_parked();
    let painted = visual.update(|window, cx| {
        window.draw(cx).clear(cx);
        source_lines(window)
    });
    assert!(!painted.is_empty());
    assert_ne!(
        painted, before_scroll,
        "the fixture must actually scroll before asserting retention"
    );
    let (rows, list_offset, selected, generation) = visual.update(|_, cx| {
        let tab = home.read(cx).active_git().unwrap();
        (
            tab.rows.clone(),
            tab.list.read(cx).scroll_handle().base_handle().offset(),
            state.read(cx).selected_lines(),
            tab.body_generation,
        )
    });
    for _ in 0..2 {
        visual.update(|window, cx| {
            home.update(cx, |home, cx| {
                home.git_mut().unwrap().refreshing = true;
                cx.notify();
            });
            window.draw(cx).clear(cx);
            assert_eq!(window.find("git-file-header").bounds(), header);
            assert_eq!(window.find("git-body").bounds(), body);
            home.update(cx, |home, cx| {
                let tab = home.git_mut().unwrap();
                let results = SOURCES
                    .into_iter()
                    .map(|s| {
                        (
                            s,
                            tab.all
                                .iter()
                                .filter(|e| e.source == s)
                                .map(|e| e.file.clone())
                                .collect(),
                            None,
                        )
                    })
                    .collect();
                tab.body_task = Some(Task::ready(()));
                assert!(!tab.apply_files(results, window, cx));
                assert!(tab.body_task.is_some());
                let same = tab.current_body().unwrap().content.clone();
                let crlf = ChangeContent::for_test(
                    same.original()
                        .unwrap()
                        .replace("\r\n", "\n")
                        .replace('\n', "\r\n"),
                    same.modified()
                        .unwrap()
                        .replace("\r\n", "\n")
                        .replace('\n', "\r\n"),
                );
                display(tab, crlf, cx);
                assert!(
                    tab.current_body()
                        .unwrap()
                        .content
                        .modified()
                        .unwrap()
                        .contains("\r\n")
                );
                tab.refreshing = false;
                cx.notify();
            })
        });
        visual.run_until_parked();
        visual.update(|window, cx| {
            window.draw(cx).clear(cx);
            let tab = home.read(cx).active_git().unwrap();
            assert!(Rc::ptr_eq(&rows, &tab.rows));
            assert_eq!(tab.body_generation, generation);
            assert_eq!(
                tab.current_body()
                    .unwrap()
                    .block
                    .as_ref()
                    .unwrap()
                    .state()
                    .unwrap()
                    .entity_id(),
                state.entity_id()
            );
            assert_eq!(state.read(cx).selected_lines(), selected);
            assert_eq!(
                tab.list.read(cx).scroll_handle().base_handle().offset(),
                list_offset
            );
            assert_eq!(window.find("git-file-header").bounds(), header);
            assert_eq!(window.find("git-body").bounds(), body);
            assert_eq!(source_lines(window), painted);
        });
    }
}
#[gpui_kit::test]
fn changed_and_failed_snapshots_retain_current_body_until_ready(cx: &mut TestAppContext) {
    let (home, visual, _fixture) = mount(cx);
    visual.update(|window, cx| {
        home.update(cx, |home, cx| {
            ready(home, window, cx);
            let tab = home.git_mut().unwrap();
            let state = tab
                .current_body()
                .unwrap()
                .block
                .as_ref()
                .unwrap()
                .state()
                .unwrap()
                .entity_id();
            tab.apply_files(
                vec![
                    (
                        ChangeSource::Staged,
                        vec![Change::for_test("a.rs".into(), ChangeKind::Added)],
                        Some(Failure::Query("numstat failed".into())),
                    ),
                    (
                        ChangeSource::Untracked,
                        vec![Change::for_test("new.txt".into(), ChangeKind::Added)],
                        None,
                    ),
                ],
                window,
                cx,
            );
            assert_eq!(
                tab.current_body()
                    .unwrap()
                    .block
                    .as_ref()
                    .unwrap()
                    .state()
                    .unwrap()
                    .entity_id(),
                state
            );
            assert_ne!(
                Some(&tab.current_body().unwrap().entry),
                tab.selected_entry()
            );
            assert!(tab.all.iter().any(|e| e.source == ChangeSource::Untracked));
            assert!(tab.group_errors.contains_key(&ChangeSource::Staged));
        })
    });
}

#[gpui_kit::test]
fn redesign_collapsing_filtered_group_preserves_body_request(cx: &mut TestAppContext) {
    let (home, visual, _fixture) = mount(cx);
    visual.update(|window, cx| {
        home.update(cx, |home, cx| {
            ready(home, window, cx);
            let tab = home.git_mut().unwrap();
            tab.filter
                .update(cx, |input, cx| input.set_value("a.rs", window, cx));
            home.filter_git(window, cx);
            let tab = home.git_mut().unwrap();
            let id = tab.selected.clone().unwrap();
            tab.body_task = Some(Task::ready(()));
            let generation = tab.body_generation;
            home.toggle_git_group(Group::Staged, window, cx);
            let tab = home.active_git().unwrap();
            assert_eq!(tab.selected.as_ref(), Some(&id));
            assert!(tab.body_task.is_some());
            assert_eq!(tab.body_generation, generation);
            assert_eq!(tab.body.as_ref().map(|(id, _)| id), Some(&id));
        })
    });
}
#[gpui_kit::test]
fn redesign_copy_uses_displayed_snapshot_while_deletion_updates(cx: &mut TestAppContext) {
    let (home, visual, _fixture) = mount(cx);
    visual.update(|window, cx| {
        home.update(cx, |home, cx| {
            ready(home, window, cx);
            let tab = home.git_mut().unwrap();
            tab.body.as_mut().unwrap().1.content =
                ChangeContent::for_test("old original\n".into(), "displayed modified\n".into());
            tab.apply_files(
                vec![(
                    ChangeSource::Staged,
                    vec![Change::for_test("a.rs".into(), ChangeKind::Deleted)],
                    None,
                )],
                window,
                cx,
            );
            tab.body_error = Some("replacement failed".into());
            home.reader_command(reader::Command::CopyContent, window, cx);
            assert_eq!(
                cx.read_from_clipboard().unwrap().text().as_deref(),
                Some("displayed modified\n")
            );
        })
    });
}

#[gpui_kit::test]
fn git_rows_expose_button_names_and_only_groups_disclose(cx: &mut TestAppContext) {
    let (home, visual, _fixture) = mount(cx);
    visual.update(|window, cx| {
        home.update(cx, |home, cx| ready(home, window, cx));
        window.draw(cx).clear(cx);
        let group = window.find("git-group-diff-staged");
        assert_eq!(group.role(), Some(Role::Button));
        assert_eq!(group.expanded(), Some(true));
        assert!(group.label().unwrap().contains('1'));
        let file = window.find(format!(
            "git-file-{}",
            identity(ChangeSource::Staged, std::path::Path::new("a.rs"))
        ));
        assert_eq!(file.role(), Some(Role::Button));
        assert!(file.label().unwrap().contains("a.rs"));
        assert!(file.label().unwrap().contains(&t(cx, "diff-modified")));
        assert_eq!(file.expanded(), None);
        window.click("git-group-diff-staged", cx);
    });
    visual.run_until_parked();
    visual.update(|window, cx| {
        window.draw(cx).clear(cx);
        assert_eq!(window.find("git-group-diff-staged").expanded(), Some(false));
    });
}

#[gpui_kit::test]
fn file_header_separates_reading_options_and_actions(cx: &mut TestAppContext) {
    use gpui_kit::test::TestEventExt as _;
    let (home, visual, _fixture) = mount(cx);
    visual.update(|window, cx| {
        home.update(cx, |home, cx| ready(home, window, cx));
    });
    visual.run_until_parked();
    visual.simulate_resize(size(px(1280.), px(820.)));
    visual.run_until_parked();
    visual.update(|window, cx| {
        window.render_frame(cx);
        assert!(window.find("diff-toggle-file").visible());
        assert!(window.try_find("diff-previous-file").is_none());
        assert!(window.try_find("diff-next-file").is_none());
        assert!(window.try_find_by_label(&t(cx, "diff-external")).is_none());
        let reason = t(cx, "diff-reading-options-narrow");
        assert_eq!(
            window.find("diff-reading-options").label(),
            Some(reason.as_str())
        );
        window.click("diff-reading-options", cx);
    });
    visual.run_until_parked();
    visual.update(|window, cx| {
        window.draw(cx).clear(cx);
        assert!(window.try_find_by_label(&t(cx, "diff-split")).is_some());
        assert!(window.try_find_by_label(&t(cx, "diff-unified")).is_some());
        home.update(cx, |view, cx| {
            let owner = cx.entity();
            assert!(matches!(
                view.reader_menu_item(reader::Command::Split, "diff-split", false, &owner, cx),
                PopupMenuItem::Item {
                    disabled: true,
                    checked: false,
                    ..
                }
            ));
            assert!(matches!(
                view.reader_menu_item(reader::Command::Unified, "diff-unified", true, &owner, cx),
                PopupMenuItem::Item {
                    disabled: false,
                    checked: true,
                    ..
                }
            ));
            view.git_mut().unwrap().options.split = true;
            view.reader_command(reader::Command::Split, window, cx);
            assert!(view.active_git().unwrap().options.split);
        });
        for key in ["diff-word", "diff-wrap", "diff-context"] {
            assert!(window.try_find_by_label(&t(cx, key)).is_some());
        }
        assert!(window.try_find_by_label(&t(cx, "diff-copy-path")).is_none());
    });
    visual.simulate_keystrokes("escape");
    visual.run_until_parked();
    visual.update(|window, cx| {
        window.draw(cx).clear(cx);
        window.click("diff-more", cx);
    });
    visual.run_until_parked();
    visual.update(|window, cx| {
        window.draw(cx).clear(cx);
        for key in [
            "diff-previous-file",
            "diff-next-file",
            "diff-copy-path",
            "diff-copy-content",
        ] {
            assert!(window.try_find_by_label(&t(cx, key)).is_some());
        }
        assert!(
            window
                .try_find_by_label(&t(cx, "diff-copy-patch"))
                .is_none()
        );
        assert_eq!(window.find_all_by_label(&t(cx, "diff-external")).len(), 1);
        home.update(cx, |view, cx| {
            assert!(matches!(
                view.reader_menu_item(
                    reader::Command::External,
                    "diff-external",
                    false,
                    &cx.entity(),
                    cx
                ),
                PopupMenuItem::Item { disabled: true, .. }
            ));
        });
        assert!(window.try_find_by_label(&t(cx, "diff-wrap")).is_none());
        let next = home.read(cx).active_git().unwrap().neighbors().1.unwrap();
        let target = window
            .find_by_label(&t(cx, "diff-next-file"))
            .bounds()
            .center();
        window.pointer_move(target, None, cx);
        window.pointer_down(target, MouseButton::Left, cx);
        window.pointer_up(target, MouseButton::Left, cx);
        assert_eq!(
            home.read(cx).active_git().unwrap().selected.as_ref(),
            Some(&next)
        );
    });
}

#[gpui_kit::test]
fn tree_first_projection_keyboard_search_and_hidden_file_neighbors(cx: &mut TestAppContext) {
    let (home, visual, fixture) = mount_view(cx, GitView::Tree);
    let directory = Directory {
        group: Group::Unstaged,
        path: "dir".into(),
    };
    let file = identity(ChangeSource::Unstaged, std::path::Path::new("dir/c.rs"));
    let body = visual.update(|window, cx| {
        home.update(cx, |home, cx| {
            ready(home, window, cx);
            assert_eq!(home.active_git().unwrap().projection_view, GitView::Tree);
            assert!(
                home.active_git()
                    .unwrap()
                    .list
                    .read(cx)
                    .delegate()
                    .items
                    .iter()
                    .any(|i| matches!(i, Item::Directory(..)))
            );
            home.select_git_file(file.clone(), window, cx);
            display(
                home.git_mut().unwrap(),
                ChangeContent::for_test("old\n".into(), "new\n".into()),
                cx,
            );
            home.active_git().unwrap().focus_list(window, cx);
            home.active_git()
                .unwrap()
                .current_body()
                .unwrap()
                .block
                .as_ref()
                .unwrap()
                .state()
                .unwrap()
                .clone()
        })
    });
    visual.run_until_parked();
    visual.simulate_keystrokes("left");
    visual.run_until_parked();
    visual.update(|window, cx| {
        window.draw(cx).clear(cx);
        assert_eq!(window.find(directory.id()).expanded(), Some(true));
        assert_eq!(
            home.read(cx)
                .active_git()
                .unwrap()
                .list
                .read(cx)
                .delegate()
                .items[home
                .read(cx)
                .active_git()
                .unwrap()
                .list
                .read(cx)
                .delegate()
                .index
                .unwrap()]
            .id(),
            directory.id()
        );
    });
    visual.simulate_keystrokes("left");
    visual.run_until_parked();
    visual.update(|window, cx| {
        window.draw(cx).clear(cx);
        assert_eq!(window.find(directory.id()).expanded(), Some(false));
        home.update(cx, |home, cx| {
            let tab = home.active_git().unwrap();
            assert_eq!(tab.selected.as_ref(), Some(&file));
            assert_eq!(
                tab.current_body()
                    .unwrap()
                    .block
                    .as_ref()
                    .unwrap()
                    .state()
                    .unwrap(),
                &body
            );
            assert!(!tab.rows.iter().any(|row| row.path == file));
            let (previous, next) = tab.neighbors();
            assert_eq!(
                previous,
                Some(identity(ChangeSource::Staged, std::path::Path::new("a.rs")))
            );
            assert_eq!(
                next,
                Some(identity(
                    ChangeSource::Unstaged,
                    std::path::Path::new("a.rs")
                ))
            );
            let tab = home.git_mut().unwrap();
            tab.filter
                .update(cx, |input, cx| input.set_value("c.rs", window, cx));
            home.filter_git(window, cx);
            assert!(
                home.active_git()
                    .unwrap()
                    .rows
                    .iter()
                    .any(|row| row.path == file)
            );
            home.toggle_git_directory(directory.clone(), window, cx);
            assert!(
                home.active_git()
                    .unwrap()
                    .directories_closed
                    .contains(&directory)
            );
            home.git_mut()
                .unwrap()
                .filter
                .update(cx, |input, cx| input.set_value("", window, cx));
            home.filter_git(window, cx);
            assert!(
                !home
                    .active_git()
                    .unwrap()
                    .rows
                    .iter()
                    .any(|row| row.path == file)
            );
            home.set_git_view(GitView::List, window, cx);
            assert_eq!(
                home.active_git()
                    .unwrap()
                    .current_body()
                    .unwrap()
                    .block
                    .as_ref()
                    .unwrap()
                    .state()
                    .unwrap(),
                &body
            );
            home.set_git_view(GitView::Tree, window, cx);
            assert!(
                !home
                    .active_git()
                    .unwrap()
                    .directories_closed
                    .contains(&directory)
            );
            assert!(
                home.active_git()
                    .unwrap()
                    .rows
                    .iter()
                    .any(|row| row.path == file)
            );
            assert!(home.active_git().unwrap().list_task.is_none());
        });
    });
    visual.run_until_parked();
    assert_eq!(
        gupi_settings::layout::read(&fixture.path().join("state.toml"))
            .unwrap()
            .git_view,
        GitView::Tree
    );
}

#[gpui_kit::test]
fn tree_unchanged_refresh_preserves_projection_scroll_and_prunes_removed_directories(
    cx: &mut TestAppContext,
) {
    let (home, visual, _fixture) = mount_view(cx, GitView::Tree);
    visual.update(|window, cx| {
        home.update(cx, |home, cx| {
            ready(home, window, cx);
            let directory = Directory {
                group: Group::Unstaged,
                path: "dir".into(),
            };
            home.toggle_git_directory(directory.clone(), window, cx);
            let tab = home.git_mut().unwrap();
            let rows = tab.rows.clone();
            let generation = tab.body_generation;
            let selected = tab.selected.clone();
            let offset = point(px(0.), px(-20.));
            tab.list
                .read(cx)
                .scroll_handle()
                .base_handle()
                .set_offset(offset);
            let results = SOURCES
                .into_iter()
                .map(|source| {
                    (
                        source,
                        tab.all
                            .iter()
                            .filter(|entry| entry.source == source)
                            .map(|entry| entry.file.clone())
                            .collect(),
                        None,
                    )
                })
                .collect();
            assert!(!tab.apply_files(results, window, cx));
            assert!(Rc::ptr_eq(&rows, &tab.rows));
            assert_eq!(tab.selected, selected);
            assert_eq!(tab.body_generation, generation);
            assert!(tab.directories_closed.contains(&directory));
            assert_eq!(
                tab.list.read(cx).scroll_handle().base_handle().offset(),
                offset
            );
            tab.apply_files(vec![(ChangeSource::Unstaged, vec![], None)], window, cx);
            assert!(!tab.directories_closed.contains(&directory));
        })
    });
}

#[gpui_kit::test]
fn equal_text_body_has_localized_state_without_git_patch_action(cx: &mut TestAppContext) {
    let (home, visual, _fixture) = mount(cx);
    for source in [ChangeSource::Unstaged, ChangeSource::Staged] {
        visual.update(|window, cx| {
            home.update(cx, |home, cx| {
                let file = Change::for_test("mode.sh".into(), ChangeKind::Modified);
                let tab = home.git_mut().unwrap();
                tab.loading = false;
                tab.all.clear();
                tab.apply_files(vec![(source, vec![file.clone()], None)], window, cx);
                let id = identity(source, file.path());
                tab.selected = Some(id.clone());
                let body = ChangeContent::for_test("same\n".into(), "same\n".into());
                let prepared = Prepared::new(file.path(), body, None).unwrap();
                let loaded = Loaded::new(file, prepared, None, cx);
                assert!(loaded.block.is_none());
                tab.body = Some((id, loaded));
                assert!(!home.reader_command_available(reader::Command::CopyPatch, cx));
                assert!(home.reader_command_available(reader::Command::CopyContent, cx));
                cx.notify();
            })
        });
        visual.run_until_parked();
        visual.update(|window, cx| {
            window.draw(cx).clear(cx);
            assert_eq!(
                window.find("git-content-state").label(),
                Some(t(cx, "diff-no-text-changes").as_str())
            );
        });
    }
}

#[cfg(unix)]
#[gpui_kit::test]
fn non_unicode_rows_keep_byte_identity_show_localized_state_and_disable_copy(
    cx: &mut TestAppContext,
) {
    use std::os::unix::ffi::OsStringExt;
    let (home, visual, _fixture) = mount(cx);
    let raw = PathBuf::from(std::ffi::OsString::from_vec(b"bad-\xff.txt".to_vec()));
    let displayed = PathBuf::from("bad-\u{fffd}.txt");
    assert_ne!(
        identity(ChangeSource::Untracked, &raw),
        identity(ChangeSource::Untracked, &displayed)
    );
    visual.update(|window, cx| {
        home.update(cx, |home, cx| {
            let file = Change::for_test(raw.clone(), ChangeKind::Added);
            let tab = home.git_mut().unwrap();
            tab.loading = false;
            tab.apply_files(
                vec![(
                    ChangeSource::Untracked,
                    vec![file.clone(), Change::for_test(displayed, ChangeKind::Added)],
                    None,
                )],
                window,
                cx,
            );
            assert_eq!(tab.rows.len(), 2);
            let id = identity(ChangeSource::Untracked, &raw);
            tab.selected = Some(id.clone());
            tab.sync_rows(window, cx);
            let body = ChangeContent::unavailable_for_test(ContentState::InvalidPath);
            let prepared = Prepared::new(file.path(), body, None).unwrap();
            let loaded = Loaded::new(file, prepared, None, cx);
            assert!(loaded.block.is_none());
            tab.body = Some((id, loaded));
            for command in [
                reader::Command::CopyPath,
                reader::Command::CopyPatch,
                reader::Command::CopyContent,
                reader::Command::External,
            ] {
                assert!(!home.reader_command_available(command, cx));
            }
            cx.notify();
        })
    });
    visual.run_until_parked();
    visual.update(|window, cx| {
        window.draw(cx).clear(cx);
        assert_eq!(
            window.find("git-content-state").label(),
            Some(t(cx, "diff-invalid-path").as_str())
        );
    });
}

#[test]
fn header_totals_follow_zed_nonzero_known_text_rule() {
    assert_eq!(total_stats([None, None]), None);
    assert_eq!(
        total_stats([Some((3, 2)), None, Some((1, 0))]),
        Some((4, 2))
    );
    assert_eq!(total_stats([Some((0, 0)), Some((0, 0))]), None);
}

#[gpui_kit::test]
fn non_diff_bodies_disable_fold_even_with_retained_collapse_intent(cx: &mut TestAppContext) {
    let (home, visual, _fixture) = mount(cx);
    visual.update(|window, cx| {
        home.update(cx, |home, cx| {
            ready(home, window, cx);
            for state in [
                ContentState::Binary,
                ContentState::Text,
                ContentState::NoTextChanges,
                ContentState::Conflict,
                ContentState::Special,
                ContentState::TooLarge,
                ContentState::InvalidPath,
            ] {
                let tab = home.git_mut().unwrap();
                display(tab, ChangeContent::unavailable_for_test(state), cx);
                assert!(!tab.can_fold(), "{state:?}");
            }
            // Render a representative unavailable body, including retained intent.
            let tab = home.git_mut().unwrap();
            let id = tab.selected.clone().unwrap();
            tab.collapsed.insert(id.clone());
            assert!(!home.reader_command_available(reader::Command::ToggleFile, cx));
            home.reader_command(reader::Command::ToggleFile, window, cx);
            assert!(home.active_git().unwrap().collapsed.contains(&id));
            cx.notify();
        })
    });
    visual.run_until_parked();
    visual.update(|window, cx| {
        window.draw(cx).clear(cx);
        let fold = window.find("diff-toggle-file");
        assert_eq!(fold.disabled(), Some(true));
        assert_eq!(fold.label(), Some(t(cx, "diff-collapse-file").as_str()));
        assert_eq!(fold.expanded(), None);
    });
}

#[gpui_kit::test]
fn fold_tracks_displayed_snapshot_during_updates_and_errors(cx: &mut TestAppContext) {
    let (home, visual, _fixture) = mount(cx);
    visual.update(|window, cx| {
        home.update(cx, |home, cx| {
            ready(home, window, cx);
            let tab = home.git_mut().unwrap();
            tab.apply_files(
                vec![(
                    ChangeSource::Staged,
                    vec![Change::for_test("a.rs".into(), ChangeKind::Special)],
                    None,
                )],
                window,
                cx,
            );
            assert_ne!(
                Some(&tab.current_body().unwrap().entry),
                tab.selected_entry()
            );
            assert!(home.reader_command_available(reader::Command::ToggleFile, cx));
            cx.notify();
        })
    });
    visual.run_until_parked();
    visual.update(|window, cx| {
        window.draw(cx).clear(cx);
        assert_ne!(window.find("diff-toggle-file").disabled(), Some(true));
        home.update(cx, |home, cx| {
            home.git_mut().unwrap().body_error = Some("replacement failed".into());
            assert!(home.reader_command_available(reader::Command::ToggleFile, cx));
            cx.notify();
        });
    });
    visual.run_until_parked();
    visual.update(|window, cx| {
        window.draw(cx).clear(cx);
        assert_ne!(window.find("diff-toggle-file").disabled(), Some(true));
        window.click("diff-toggle-file", cx);
    });
    visual.run_until_parked();
    visual.update(|window, cx| {
        window.draw(cx).clear(cx);
        assert_eq!(
            window.find("diff-toggle-file").label(),
            Some(t(cx, "diff-expand-file").as_str())
        );
        home.update(cx, |home, cx| {
            let tab = home.active_git().unwrap();
            let id = tab.selected.as_ref().unwrap();
            assert!(tab.collapsed.contains(id));
            assert!(
                tab.current_body()
                    .unwrap()
                    .block
                    .as_ref()
                    .unwrap()
                    .state()
                    .unwrap()
                    .read(cx)
                    .is_file_collapsed("file")
            );
            let tab = home.git_mut().unwrap();
            tab.body = None;
            assert!(!home.reader_command_available(reader::Command::ToggleFile, cx));
            cx.notify();
        });
    });
    visual.run_until_parked();
    visual.update(|window, cx| {
        window.draw(cx).clear(cx);
        assert_eq!(window.find("diff-toggle-file").disabled(), Some(true));
        assert_eq!(
            window.find("diff-toggle-file").label(),
            Some(t(cx, "diff-collapse-file").as_str())
        );
    });
}

#[gpui_kit::test]
fn conflict_header_identifies_conflict_instead_of_staged_comparison(cx: &mut TestAppContext) {
    let (home, visual, _fixture) = mount(cx);
    visual.update(|_, cx| {
        gupi_settings::i18n::apply(gupi_settings::config::AppLanguage::Chinese, cx);
    });
    visual.update(|window, cx| {
        home.update(cx, |home, cx| {
            let tab = home.git_mut().unwrap();
            tab.loading = false;
            let file = Change::for_test("conflict.rs".into(), ChangeKind::Conflict);
            tab.apply_files(
                vec![
                    (ChangeSource::Staged, vec![], None),
                    (ChangeSource::Unstaged, vec![file], None),
                ],
                window,
                cx,
            );
            assert_eq!(tab.selected_source(), Some(ChangeSource::Unstaged));
            cx.notify();
        });
    });
    visual.run_until_parked();
    visual.update(|window, cx| {
        window.draw(cx).clear(cx);
        assert_eq!(window.find("git-file-comparison").label(), Some("冲突"));
    });
}

#[gpui_kit::test]
fn uncached_read_error_shows_localized_failure_and_retry(cx: &mut TestAppContext) {
    let (home, visual, _fixture) = mount(cx);
    visual.update(|_, cx| {
        gupi_settings::i18n::apply(gupi_settings::config::AppLanguage::Chinese, cx);
    });
    visual.update(|window, cx| {
        home.update(cx, |home, cx| {
            ready(home, window, cx);
            let tab = home.git_mut().unwrap();
            tab.body = None;
            tab.body_error = Some("Git query timed out".into());
            cx.notify();
        });
    });
    visual.run_until_parked();
    visual.update(|window, cx| {
        window.draw(cx).clear(cx);
        assert_eq!(
            window.find("git-read-error").label(),
            Some("读取失败，请重试。")
        );
        assert_ne!(window.find("git-retry").disabled(), Some(true));
    });
}

#[gpui_kit::test]
fn status_failure_preserves_complete_list_selection_and_body(cx: &mut TestAppContext) {
    let (home, visual, _fixture) = mount(cx);
    visual.update(|window, cx| {
        home.update(cx, |home, cx| {
            ready(home, window, cx);
            let tab = home.git_mut().unwrap();
            let all = tab.all.clone();
            let selected = tab.selected.clone();
            let rows = tab.rows.clone();
            let body = tab
                .current_body()
                .unwrap()
                .block
                .as_ref()
                .unwrap()
                .state()
                .unwrap()
                .entity_id();
            let generation = tab.body_generation;
            tab.refreshing = true;
            tab.apply_refresh(Err(gupi_resources::git::Error::Timeout), window, cx);
            assert_eq!(tab.all, all);
            assert_eq!(tab.selected, selected);
            assert!(Rc::ptr_eq(&tab.rows, &rows));
            assert_eq!(tab.body_generation, generation);
            assert_eq!(
                tab.current_body()
                    .unwrap()
                    .block
                    .as_ref()
                    .unwrap()
                    .state()
                    .unwrap()
                    .entity_id(),
                body
            );
            assert!(tab.error.is_some());
            assert!(!tab.refreshing);
            tab.apply_refresh(Ok(None), window, cx);
            assert!(tab.error.is_none());
            assert!(tab.not_repository);
            assert!(tab.all.is_empty() && tab.body.is_none());
        })
    });
}

#[gpui_kit::test]
fn statistics_failure_marks_group_without_retaining_obsolete_membership(cx: &mut TestAppContext) {
    let (home, visual, _fixture) = mount(cx);
    visual.update(|window, cx| {
        home.update(cx, |home, cx| {
            ready(home, window, cx);
            let tab = home.git_mut().unwrap();
            tab.apply_files(
                vec![
                    (
                        ChangeSource::Staged,
                        vec![Change::for_test("moved.rs".into(), ChangeKind::Added)],
                        Some(Failure::Query("numstat failed".into())),
                    ),
                    (
                        ChangeSource::Unstaged,
                        vec![],
                        Some(Failure::Query("numstat failed".into())),
                    ),
                    (ChangeSource::Untracked, vec![], None),
                ],
                window,
                cx,
            );
            assert_eq!(tab.all.len(), 1);
            assert_eq!(tab.all[0].source, ChangeSource::Staged);
            assert_eq!(tab.all[0].file.path(), std::path::Path::new("moved.rs"));
            assert_eq!(tab.group_errors.len(), 2);
            assert!(tab.known_sources.contains(&ChangeSource::Unstaged));
        })
    });
}

#[gpui_kit::test]
fn session_switch_retains_git_body_and_cwd_rebuild_is_owner_scoped(cx: &mut TestAppContext) {
    let (home, visual, fixture) = mount(cx);
    visual.update(|window, cx| {
        window.render_frame(cx);
        // The mount opened Git temporarily. Remember the workspace explicitly
        // before testing focus restoration across conversations.
        window.click("toggle-workspace", cx);
        window.click("toggle-workspace", cx);
        assert!(
            cx.global::<gupi_settings::layout::LayoutState>()
                .workspace_pinned
        );
    });
    visual.run_until_parked();
    visual.update(|window, cx| {
        home.update(cx, |home, cx| {
            ready(home, window, cx);
            let tab = home.git_mut().unwrap();
            tab.groups_closed.insert(Group::Unstaged);
            let selected = tab.selected.clone();
            let body = tab
                .current_body()
                .unwrap()
                .block
                .as_ref()
                .unwrap()
                .state()
                .unwrap()
                .entity_id();
            let a_list = tab.list.entity_id();
            let state = home.state.clone();
            state.update(cx, |state, _| {
                let info = gupi_conversation::session_catalog::SessionInfo::new(
                    Default::default(),
                    "b".into(),
                    fixture.path().join("b"),
                );
                state.sessions_for_test().insert(
                    "b".into(),
                    gupi_conversation::conversation::Session::new(info, String::new()),
                );
                *state.selected_for_test() = Some("b".into());
            });
            home.sync(false, window, cx);
            home.open_git_changes(window, cx);
            let b_list = home.git_mut().unwrap().list.entity_id();
            state.update(cx, |state, _| {
                *state.selected_for_test() = Some("fixture".into())
            });
            home.sync(false, window, cx);
            let tab = home.git_mut().unwrap();
            assert_eq!(tab.cwd, fixture.path());
            assert_eq!(tab.selected, selected);
            assert!(tab.groups_closed.contains(&Group::Unstaged));
            assert_eq!(tab.list.entity_id(), a_list);
            assert_eq!(
                tab.current_body()
                    .unwrap()
                    .block
                    .as_ref()
                    .unwrap()
                    .state()
                    .unwrap()
                    .entity_id(),
                body
            );
            tab.header_focus.focus(window, cx);
            state.update(cx, |state, _| {
                state
                    .sessions_for_test()
                    .get_mut("fixture")
                    .unwrap()
                    .info_for_test()
                    .cwd = fixture.path().join("changed");
            });
            home.sync(false, window, cx);
            let tab = home.active_git().unwrap();
            assert_eq!(tab.cwd, fixture.path().join("changed"));
            assert_ne!(tab.list.entity_id(), a_list);
            assert!(tab.body.is_none());
            assert_eq!(
                home.views["b"]
                    .workspace
                    .git
                    .as_ref()
                    .unwrap()
                    .list
                    .entity_id(),
                b_list
            );
            let header = &home.views["fixture"].workspace.headers[&Some(GIT_TAB.into())];
            assert_eq!(header, &tab.header_focus);
            assert!(
                tab.focus.contains_focused(window, cx)
                    || tab.main_focus.contains_focused(window, cx)
            );
        });
    });
}

#[gpui_kit::test]
fn modified_file_becoming_conflict_selects_projected_row(cx: &mut TestAppContext) {
    let (home, visual, _fixture) = mount(cx);
    visual.update(|window, cx| {
        home.update(cx, |home, cx| {
            ready(home, window, cx);
            let tab = home.git_mut().unwrap();
            tab.apply_files(
                vec![
                    (ChangeSource::Staged, vec![], None),
                    (
                        ChangeSource::Unstaged,
                        vec![Change::for_test("a.rs".into(), ChangeKind::Conflict)],
                        None,
                    ),
                ],
                window,
                cx,
            );
            let conflict = tab
                .all
                .iter()
                .find(|entry| entry.file.kind() == ChangeKind::Conflict)
                .unwrap()
                .id();
            assert!(tab.order.contains(&conflict));
            assert!(tab.rows.iter().any(|row| row.path == conflict));
            assert_eq!(tab.selected.as_ref(), Some(&conflict));
        })
    });
}

#[gpui_kit::test]
fn diff_comment_highlight_ends_with_editing_or_source_owner(cx: &mut TestAppContext) {
    let (home, visual, fixture) = mount(cx);
    assert!(
        std::process::Command::new("git")
            .args(["init", "--quiet"])
            .arg(fixture.path())
            .status()
            .unwrap()
            .success()
    );
    let repository = smol::block_on(gupi_resources::git::discover(fixture.path()))
        .unwrap()
        .unwrap();
    visual.update(|window, cx| {
        home.update(cx, |home, cx| {
            home.state.update(cx, |state, cx| {
                let session = state.sessions_for_test().get_mut("fixture").unwrap();
                *session.state_for_test() = Some(
                    serde_json::from_value(serde_json::json!({
                        "sessionId":"diff-comment","isStreaming":false,"isCompacting":false
                    }))
                    .unwrap(),
                );
                gupi_conversation::conversation::test_support::notify_session("fixture", cx);
            });
            home.git_mut().unwrap().repository = Some(repository);
            ready(home, window, cx);
        })
    });
    visual.run_until_parked();
    let (state, source, id, selection) = visual.update(|window, cx| {
        home.update(cx, |home, cx| {
            let block = home
                .active_git()
                .unwrap()
                .current_body()
                .unwrap()
                .block
                .as_ref()
                .unwrap();
            let state = block.state().unwrap().clone();
            let path = state.read(cx).files()[0].path().clone();
            let selection = DiffLineRange::new(path, DiffSide::Modified, 1, 1);
            state.update(cx, |state, cx| {
                state.set_selected_lines(Some(selection.clone()), cx)
            });
            state.read(cx).focus_handle(cx).focus(window, cx);
            let source = block.quote_source(cx).unwrap();
            assert!(home.quote_allowed(cx));
            assert!(
                home.workspace_quote(window, cx).is_some(),
                "Git reader must capture focused Diff; visible={}, width={}, focused={}",
                home.pane_layout.visible(Panel::Workspace),
                home.workspace_layout.main_width,
                state.read(cx).focus_handle(cx).contains_focused(window, cx)
            );
            let capture = home.capture_quote(window, cx).unwrap();
            home.quote(&quote::Quote(Some(capture)), window, cx);
            let id = home.state.read(cx).current().unwrap().quotes()[0]
                .id
                .clone();
            let cards = home.views["fixture"].quote_attachments.clone();
            cards.update(cx, |cards, cx| cards.open(&id, window, cx));
            (state, source, id, selection)
        })
    });
    visual.run_until_parked();
    visual.update(|window, cx| {
        window.render_frame(cx);
        let block = home
            .read(cx)
            .active_git()
            .unwrap()
            .current_body()
            .unwrap()
            .block
            .as_ref()
            .unwrap();
        assert_eq!(block.quote_highlight(), Some(selection.clone()));
        assert_eq!(state.read(cx).selected_lines(), Some(selection.clone()));
        assert_eq!(state.read(cx).selected_text(cx), "new\n");
        window.press("escape", cx);
    });
    visual.run_until_parked();
    visual.update(|_, cx| {
        let block = home
            .read(cx)
            .active_git()
            .unwrap()
            .current_body()
            .unwrap()
            .block
            .as_ref()
            .unwrap();
        assert!(block.quote_highlight().is_none());
        assert!(source.valid(cx));
    });
    visual.update(|window, cx| {
        home.read(cx).views["fixture"]
            .quote_attachments
            .clone()
            .update(cx, |cards, cx| cards.open(&id, window, cx));
    });
    visual.run_until_parked();
    visual.update(|window, cx| {
        window.render_frame(cx);
        assert!(
            home.read(cx)
                .active_git()
                .unwrap()
                .current_body()
                .unwrap()
                .block
                .as_ref()
                .unwrap()
                .quote_highlight()
                .is_some()
        );
        window.click("quote-comment-save", cx);
    });
    visual.run_until_parked();
    visual.update(|window, cx| {
        assert!(
            home.read(cx)
                .active_git()
                .unwrap()
                .current_body()
                .unwrap()
                .block
                .as_ref()
                .unwrap()
                .quote_highlight()
                .is_none()
        );
        home.read(cx).views["fixture"]
            .quote_attachments
            .clone()
            .update(cx, |cards, cx| cards.open(&id, window, cx));
    });
    visual.run_until_parked();
    visual.update(|window, cx| {
        window.render_frame(cx);
        home.update(cx, |home, cx| {
            // Same path, new authoritative contents: keep the quote snapshot and editor.
            display(
                home.git_mut().unwrap(),
                ChangeContent::for_test("old\n".into(), "changed\n".into()),
                cx,
            );
            cx.notify();
        });
    });
    visual.run_until_parked();
    visual.update(|window, cx| {
        window.render_frame(cx);
        assert!(!source.valid(cx));
        assert!(
            home.read(cx)
                .active_git()
                .unwrap()
                .current_body()
                .unwrap()
                .block
                .as_ref()
                .unwrap()
                .quote_highlight()
                .is_none()
        );
        assert!(
            window.try_find("quote-comment-save").is_some(),
            "source loss preserves comment editing"
        );
        assert_eq!(
            home.read(cx).state.read(cx).current().unwrap().quotes()[0]
                .selection
                .text,
            "new\n"
        );
        window.click("quote-comment-cancel", cx);
    });
    visual.run_until_parked();
}
