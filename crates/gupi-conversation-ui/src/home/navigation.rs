use super::actions::Kind;
use super::actions::Run;
use super::*;
use fluent_bundle::FluentArgs;
use gpui_kit::base::Button as NavigationButton;
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::Collapsible as CollapsibleTrait;
use gpui_kit::component::Icon;
use gpui_kit::component::StyledExt;
use gpui_kit::component::input::Input;
use gpui_kit::component::input::InputState;
use gpui_kit::component::label::Label;
use gpui_kit::component::menu::ContextMenuExt;
use gpui_kit::component::menu::DropdownMenu;
use gpui_kit::component::menu::PopupMenu;
use gpui_kit::component::menu::PopupMenuItem;
use gpui_kit::component::progress::Progress;
use gpui_kit::component::sidebar::Sidebar;
use gpui_kit::component::sidebar::SidebarCollapsible;
use gpui_kit::component::sidebar::SidebarItem;
use gpui_kit::component::spinner::Spinner;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::FluentBuilder as _;
use gupi_conversation::conversation::Activity;
use gupi_conversation::session_catalog::ScanProgress;
use gupi_conversation::session_catalog::SessionInfo;
use gupi_settings::commands as menus;
use gupi_settings::i18n::t_with_args;
use std::path::Path;

type SessionRow = (String, SessionInfo, Activity, bool);

#[derive(Clone)]
enum NavigationItem {
    Project(Entity<ProjectView>),
    Loading {
        progress: Option<ScanProgress>,
    },
    Failed {
        error: String,
        owner: WeakEntity<HomeView>,
        can_retry: bool,
    },
    Empty,
}
impl CollapsibleTrait for NavigationItem {
    fn is_collapsed(&self) -> bool {
        false
    }
    fn collapsed(self, _: bool) -> Self {
        self
    }
}
impl SidebarItem for NavigationItem {
    fn render(
        self,
        id: impl Into<ElementId>,
        _window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        match self {
            Self::Project(project) => project.into_any_element(),
            Self::Loading { progress } => catalog_loading(progress, false, cx),
            Self::Failed {
                error,
                owner,
                can_retry,
            } => v_flex()
                .min_w_0()
                .items_start()
                .gap_1()
                .px_2()
                .pb_2()
                .child(crate::diagnostic::message(
                    "catalog-error",
                    "conversation-scan-failed",
                    &error,
                    cx,
                ))
                .child(
                    Button::new("retry-catalog")
                        .outline()
                        .small()
                        .label(t(cx, "action-retry"))
                        .disabled(!can_retry)
                        .on_click(move |_, window, cx| run(Kind::Scan, &owner, window, cx)),
                )
                .into_any_element(),
            Self::Empty => div()
                .id(id)
                .px_2()
                .py_4()
                .text_sm()
                .text_color(cx.theme().muted_foreground)
                .child(t(cx, "conversation-catalog-empty"))
                .into_any_element(),
        }
    }
}

fn catalog_loading(progress: Option<ScanProgress>, refresh: bool, cx: &App) -> AnyElement {
    let mut args = FluentArgs::new();
    let (label, percent) = match progress {
        None => (t(cx, "conversation-restoring"), None),
        Some(ScanProgress::Discovering { files }) => {
            args.set("count", files as i64);
            (t_with_args(cx, "conversation-discovering", &args), None)
        }
        Some(ScanProgress::Reading { completed, total }) => {
            args.set("completed", completed as i64);
            args.set("total", total as i64);
            (
                t_with_args(
                    cx,
                    if refresh {
                        "conversation-refresh-progress"
                    } else {
                        "conversation-read-progress"
                    },
                    &args,
                ),
                Some(if total == 0 {
                    100.
                } else {
                    completed as f32 / total as f32 * 100.
                }),
            )
        }
    };
    v_flex()
        .id(if refresh {
            "catalog-refresh"
        } else {
            "catalog-loading"
        })
        .w_full()
        .gap_2()
        .px_2()
        .when(!refresh, |row| row.h_24().justify_center())
        .when(refresh, |row| row.py_2())
        .role(Role::Status)
        .aria_label(label.clone())
        .text_sm()
        .text_color(cx.theme().muted_foreground)
        .child(
            h_flex()
                .gap_2()
                .min_w_0()
                .when(percent.is_none(), |row| row.child(Spinner::new().small()))
                .child(Label::new(label).truncate().min_w_0()),
        )
        .when_some(percent, |column, percent| {
            column.child(Progress::new("catalog-progress").value(percent).xsmall())
        })
        .into_any_element()
}

// The body and menu controls are siblings. Within the body only the title
// shrinks, leaving the disclosure and status marks visible.
fn navigation_row(
    id: impl Into<ElementId>,
    label: String,
    icon: Option<IconName>,
    active: bool,
    cx: &App,
    action: impl Fn(&mut Window, &mut App) + 'static,
) -> NavigationButton {
    NavigationButton::new(id)
        .flex_1()
        .min_w_0()
        .h_7()
        .px_2()
        .items_center()
        .gap_x_2()
        .overflow_hidden()
        .rounded(cx.theme().radius)
        .border_1()
        .border_color(gpui_kit::transparent_black())
        .text_sm()
        .text_color(cx.theme().sidebar_foreground.opacity(0.7))
        .accessibility_label(label.clone())
        .cursor_pointer()
        .when(active, |row| {
            row.font_medium()
                .bg(cx.theme().tokens.sidebar_accent.background)
                .text_color(cx.theme().sidebar_accent_foreground)
        })
        .hover(|row| {
            row.bg(cx.theme().tokens.sidebar_accent.background.opacity(0.8))
                .text_color(cx.theme().sidebar_accent_foreground)
        })
        .focus_visible(|row| row.border_color(cx.theme().ring))
        .on_click(move |_, window, cx| action(window, cx))
        .when_some(icon, |row, icon| {
            row.child(Icon::new(icon).size_4().flex_none())
        })
        .child(Label::new(label).text_sm().truncate().flex_1().min_w_0())
}
fn row_shell(id: impl Into<ElementId>, selected: bool, cx: &App) -> Stateful<Div> {
    h_flex()
        .id(id)
        .w_full()
        .min_w_0()
        .h_7()
        .flex_none()
        .pr_1()
        .rounded(cx.theme().radius)
        .when(selected, |row| {
            row.bg(cx.theme().tokens.sidebar_accent.background)
        })
}

fn row_menu_button(id: impl Into<ElementId>, label: String) -> Button {
    Button::new(id)
        .ghost()
        .xsmall()
        .icon(IconName::Ellipsis)
        .tooltip(label.clone())
        .accessibility_label(label)
}

struct ProjectItem {
    cwd: PathBuf,
    label: String,
    rows: Vec<SessionRow>,
    selected: Option<String>,
    closed: bool,
    more: bool,
    state: Entity<ConversationState>,
    owner: WeakEntity<HomeView>,
}
impl ProjectItem {
    fn render(&self, focus: &FocusHandle, cx: &App) -> impl IntoElement + use<> {
        let activity = if self.closed {
            self.rows
                .iter()
                .map(|(_, _, activity, _)| *activity)
                .max()
                .unwrap_or(Activity::Idle)
        } else {
            Activity::Idle
        };
        let unread = self.rows.iter().filter(|(_, _, _, unread)| *unread).count();
        let current_project = self.closed && self.selected.is_some();
        let path = self.cwd.clone();
        let owner = self.owner.clone();
        let tooltip = path.to_string_lossy().into_owned();
        let project_id = ElementId::from(std::sync::Arc::<Path>::from(self.cwd.as_path()));
        let header = navigation_row(
            (project_id.clone(), "project"),
            self.label.clone(),
            Some(if self.closed {
                IconName::ChevronRight
            } else {
                IconName::ChevronDown
            }),
            false,
            cx,
            move |window, cx| {
                let _ = owner.update(cx, |this, cx| this.toggle_project(&path, window, cx));
            },
        )
        .track_focus(focus)
        .aria_expanded(!self.closed)
        .tooltip(move |window, cx| Tooltip::new(tooltip.clone()).build(window, cx))
        .children(current_project.then(|| current_project_mark(cx)))
        .children((unread > 0).then(|| {
            let label = counted(cx, "conversation-sidebar-project-unread", unread);
            div()
                .id("project-unread")
                .role(Role::Status)
                .aria_label(label.clone())
                .tooltip(move |window, cx| Tooltip::new(label.clone()).build(window, cx))
                .flex_none()
                .text_xs()
                .text_color(cx.theme().primary)
                .child(unread.to_string())
                .test_support()
        }))
        .children(
            (activity != Activity::Idle)
                .then(|| div().flex_none().child(activity_mark(activity, cx))),
        );
        let menu_label = for_object(
            cx,
            "conversation-sidebar-project-actions",
            "project",
            &self.label,
        );
        let menu_cwd = self.cwd.clone();
        let menu_owner = self.owner.clone();
        let available_label = menu_label.clone();
        let title = self.label.clone();
        let build_menu = move |menu, _: &mut Window, cx: &mut Context<PopupMenu>| {
            project_menu(
                titled_menu(menu, title.clone(), available_label.clone()),
                &menu_cwd,
                &menu_owner,
                cx,
            )
        };
        let header = row_shell((project_id.clone(), "project-row"), false, cx)
            .child(header)
            .child(
                row_menu_button((project_id.clone(), "project-menu"), menu_label)
                    .dropdown_menu(build_menu.clone()),
            )
            .context_menu(build_menu);
        let mut content = v_flex()
            .id((project_id.clone(), "project-group"))
            .w_full()
            .min_w_0()
            .pb_1()
            .child(header);
        if self.closed {
            return content;
        }

        let mut children = v_flex()
            .min_w_0()
            .border_l_1()
            .border_color(cx.theme().sidebar_border)
            .gap_1()
            .ml_3()
            .pl_2()
            .py_0p5();
        let mut overflow = 0;
        // Also show the selected session at its normal position if it is
        // beyond the preview limit.
        const PREVIEW_ROWS: usize = 5;
        for (index, (key, info, activity, unread)) in self.rows.iter().enumerate() {
            let selected = self.selected.as_ref() == Some(key);
            if index >= PREVIEW_ROWS && !selected {
                overflow += 1;
                if !self.more {
                    continue;
                }
            }
            let title = display_title(info, cx);
            let tooltip = title.clone();
            let open_key = key.clone();
            let state = self.state.clone();
            let row_id = ElementId::from(format!("session-{key}"));
            let body = navigation_row(
                row_id.clone(),
                title.clone(),
                None,
                selected,
                cx,
                move |_, cx| state.update(cx, |s, cx| s.open(&open_key, cx)),
            )
            .aria_selected(selected)
            .tooltip(move |window, cx| Tooltip::new(tooltip.clone()).build(window, cx))
            .when(*unread || *activity != Activity::Idle, |row| {
                row.child(
                    h_flex()
                        .id("session-status")
                        .test_support()
                        .flex_none()
                        .gap_1()
                        .children(unread.then(|| unread_mark(cx)))
                        .children(
                            (*activity != Activity::Idle).then(|| activity_mark(*activity, cx)),
                        ),
                )
            });
            let menu_label = for_object(
                cx,
                "conversation-sidebar-session-actions",
                "session",
                &title,
            );
            let menu_key = key.clone();
            let menu_state = self.state.clone();
            let menu_owner = self.owner.clone();
            let fallback = if self.rows.len() > 1 {
                Some(focus.clone())
            } else {
                self.owner
                    .upgrade()
                    .and_then(|home| home.read(cx).navigation.search_focus.clone())
            };
            let build_menu = move |menu, _: &mut Window, cx: &mut Context<PopupMenu>| {
                session_menu_with_focus(
                    menu,
                    menu_key.clone(),
                    menu_state.clone(),
                    menu_owner.clone(),
                    fallback.clone(),
                    cx,
                )
            };
            children = children.child(
                row_shell((row_id.clone(), "row"), selected, cx)
                    .child(body)
                    .child(
                        row_menu_button((row_id, "menu"), menu_label)
                            .dropdown_menu(build_menu.clone()),
                    )
                    .context_menu(build_menu),
            );
        }
        content = content.child(children);
        if overflow > 0 {
            let owner = self.owner.clone();
            let path = self.cwd.clone();
            content = content.child(
                h_flex().ml_7().mt_1().h_7().min_w_0().child(
                    Button::new((project_id, "show-more"))
                        .ghost()
                        .small()
                        .max_w_full()
                        .label(if self.more {
                            t(cx, "conversation-show-less")
                        } else {
                            counted(cx, "conversation-show-more", overflow)
                        })
                        .on_click(move |_, _, cx| {
                            let _ = owner.update(cx, |this, cx| {
                                if !this.projects_with_more.remove(&path) {
                                    this.projects_with_more.insert(path.clone());
                                }
                                this.sync_navigation_selection(cx);
                            });
                        }),
                ),
            );
        }
        content
    }
}

fn current_project_mark(cx: &App) -> impl IntoElement + use<> {
    let label = t(cx, "conversation-sidebar-current-project");
    div()
        .id("current-project")
        .flex_none()
        .w_1()
        .h_3()
        .rounded_full()
        .bg(cx.theme().primary)
        .role(Role::Status)
        .aria_label(label.clone())
        .tooltip(move |window, cx| Tooltip::new(label.clone()).build(window, cx))
        .test_support()
}

fn for_object(cx: &App, message: &str, parameter: &str, name: &str) -> String {
    let mut args = FluentArgs::new();
    args.set(parameter, name);
    t_with_args(cx, message, &args)
}

fn counted(cx: &App, key: &str, count: usize) -> String {
    let mut args = FluentArgs::new();
    args.set("count", count as i64);
    t_with_args(cx, key, &args)
}

fn titled_menu(menu: PopupMenu, title: String, label: String) -> PopupMenu {
    menu.accessibility_label(label).item(
        PopupMenuItem::element(move |_, cx| {
            Label::new(title.clone())
                .truncate()
                .min_w_0()
                .text_color(cx.theme().muted_foreground)
        })
        .disabled(true),
    )
}

fn project_menu(menu: PopupMenu, cwd: &Path, owner: &WeakEntity<HomeView>, cx: &App) -> PopupMenu {
    let new_owner = owner.clone();
    let new_cwd = cwd.to_owned();
    let settings_owner = owner.clone();
    let settings = cwd.to_owned();
    let reveal_owner = owner.clone();
    let reveal = cwd.to_owned();
    let copy_owner = owner.clone();
    let copy = cwd.to_owned();
    let has_path = !cwd.as_os_str().is_empty();
    menu.item(
        PopupMenuItem::new(t(cx, "conversation-sidebar-project-new"))
            .disabled(
                !has_path
                    || !owner
                        .upgrade()
                        .is_some_and(|home| home.read(cx).action_enabled(Kind::New, cx)),
            )
            .on_click(move |_, window, cx| {
                let _ = new_owner.update(cx, |home, cx| {
                    if home.action_enabled(Kind::New, cx)
                        && home.navigation.groups.contains_key(&new_cwd)
                    {
                        home.state.update(cx, |state, cx| {
                            state.new_or_reuse(Some(new_cwd.clone()), cx)
                        });
                        home.focus_composer(window, cx);
                    }
                });
            }),
    )
    .item(
        PopupMenuItem::new(t(cx, "pi-project-settings"))
            .disabled(!has_path)
            .on_click(move |_, window, cx| {
                if has_project(&settings_owner, &settings, cx) {
                    window.dispatch_action(
                        Box::new(menus::ShowProjectPiSettings::new(settings.clone())),
                        cx,
                    );
                }
            }),
    )
    .separator()
    .item(
        PopupMenuItem::new(t(cx, "conversation-sidebar-show-project"))
            .disabled(!has_path)
            .on_click(move |_, _, cx| {
                if has_project(&reveal_owner, &reveal, cx) {
                    cx.reveal_path(&reveal);
                }
            }),
    )
    .item(
        PopupMenuItem::new(t(cx, "conversation-sidebar-copy-project-path"))
            .disabled(!has_path)
            .on_click(move |_, _, cx| {
                if has_project(&copy_owner, &copy, cx) {
                    cx.write_to_clipboard(ClipboardItem::new_string(
                        copy.to_string_lossy().into_owned(),
                    ));
                }
            }),
    )
}

fn has_project(owner: &WeakEntity<HomeView>, cwd: &Path, cx: &App) -> bool {
    owner
        .upgrade()
        .is_some_and(|home| home.read(cx).navigation.groups.contains_key(cwd))
}

pub fn session_menu(
    menu: PopupMenu,
    key: String,
    state: Entity<ConversationState>,
    owner: WeakEntity<HomeView>,
    cx: &App,
) -> PopupMenu {
    session_menu_with_focus(menu, key, state, owner, None, cx)
}

fn session_info_for_key<'a>(state: &'a ConversationState, key: &str) -> Option<&'a SessionInfo> {
    state.sessions().get(key).map(|s| s.info()).or_else(|| {
        state
            .catalog()
            .data()?
            .sessions
            .iter()
            .find(|info| info.key() == key)
    })
}

fn session_menu_with_focus(
    menu: PopupMenu,
    key: String,
    state: Entity<ConversationState>,
    owner: WeakEntity<HomeView>,
    fallback: Option<FocusHandle>,
    cx: &App,
) -> PopupMenu {
    if state.read(cx).is_temporary() {
        let can_delete = state.read(cx).can_delete(&key);
        let reveal_state = state.clone();
        let reveal_key = key.clone();
        let info_owner = owner.clone();
        let info_key = key.clone();
        return menu
            .item(
                PopupMenuItem::new(t(cx, "conversation-session-info-command")).on_click(
                    move |_, window, cx| {
                        let _ = info_owner.update(cx, |this, cx| {
                            this.open_session_info(info_key.clone(), window, cx)
                        });
                    },
                ),
            )
            .separator()
            .item(
                PopupMenuItem::new(t(cx, "temporary-reveal-workspace")).on_click(
                    move |_, _, cx| {
                        if let Some(path) = reveal_state.read(cx).temporary_workspace(&reveal_key) {
                            cx.reveal_path(&path);
                        }
                    },
                ),
            )
            .item(
                PopupMenuItem::new(t(cx, "conversation-delete"))
                    .disabled(!can_delete)
                    .on_click(move |_, _, cx| {
                        state.update(cx, |s, cx| s.delete(&key, cx));
                    }),
            );
    }

    let conversations = state.read(cx);
    let target = session_info_for_key(conversations, &key);
    let menu = menu.when_some(target, |menu, info| {
        let title = display_title(info, cx);
        let label = for_object(
            cx,
            "conversation-sidebar-session-actions",
            "session",
            &title,
        );
        titled_menu(menu, title, label)
    });
    let current = conversations.sessions().get(&key);
    let busy = current.is_some_and(|s| s.busy());
    let connected = current.is_some_and(|s| s.has_instance());
    let has_path = target.is_some_and(|info| !info.path.as_os_str().is_empty());
    let has_cwd = target.is_some_and(|info| !info.cwd.as_os_str().is_empty());
    let rename_key = key.clone();
    let reveal_key = key.clone();
    let reveal_state = state.clone();
    let copy_key = key.clone();
    let copy_state = state.clone();
    let settings_key = key.clone();
    let settings_state = state.clone();
    let delete_key = key.clone();
    let delete_state = state.clone();
    let can_delete = state.read(cx).can_delete(&key);
    let can_rename = state.read(cx).can_rename(&key, cx);
    let can_clone = state.read(cx).can_clone(&key, cx);
    let clone_key = key.clone();
    let clone_state = state.clone();
    let info_owner = owner.clone();
    let info_key = key.clone();
    let export_state = state.clone();
    let export_key = key.clone();
    let reconnect_state = state.clone();
    let reconnect_key = key.clone();
    let can_export = state.read(cx).can_export(&key, cx);
    let can_reconnect = state.read(cx).can_reconnect(&key, cx);
    let mut menu = menu
        .item(
            PopupMenuItem::new(t(cx, "conversation-session-info-command"))
                .disabled(target.is_none())
                .on_click(move |_, window, cx| {
                    let _ = info_owner.update(cx, |this, cx| {
                        if session_info_for_key(this.state.read(cx), &info_key).is_some() {
                            this.open_session_info(info_key.clone(), window, cx);
                        }
                    });
                }),
        )
        .item(
            PopupMenuItem::new(t(cx, "conversation-export"))
                .disabled(!can_export)
                .on_click(move |_, _, cx| {
                    export_state.update(cx, |s, cx| s.export_html(&export_key, cx));
                }),
        )
        .separator()
        .item(
            PopupMenuItem::new(t(cx, "conversation-reconnect"))
                .disabled(!can_reconnect)
                .on_click(move |_, _, cx| {
                    reconnect_state.update(cx, |s, cx| s.reconnect(&reconnect_key, cx));
                }),
        );
    if connected {
        menu = menu.item(
            PopupMenuItem::new(t(
                cx,
                if busy {
                    "conversation-stop"
                } else {
                    "conversation-close-run"
                },
            ))
            .on_click(move |_, _, cx| {
                state.update(cx, |s, cx| {
                    if !s
                        .sessions()
                        .get(&key)
                        .is_some_and(|session| session.has_instance() && session.busy() == busy)
                    {
                        return;
                    }
                    if busy {
                        s.abort(&key, cx);
                    } else {
                        s.close(&key, cx);
                    }
                });
            }),
        );
    }
    menu.separator()
        .item(
            PopupMenuItem::new(t(cx, "pi-project-settings"))
                .disabled(!has_cwd)
                .on_click(move |_, window, cx| {
                    if let Some(info) = session_info_for_key(settings_state.read(cx), &settings_key)
                        && !info.cwd.as_os_str().is_empty()
                    {
                        window.dispatch_action(
                            Box::new(menus::ShowProjectPiSettings::new(info.cwd.clone())),
                            cx,
                        );
                    }
                }),
        )
        .item(
            PopupMenuItem::new(t(cx, "conversation-sidebar-show-session"))
                .disabled(!has_path)
                .on_click(move |_, _, cx| {
                    if let Some(info) = session_info_for_key(reveal_state.read(cx), &reveal_key)
                        && !info.path.as_os_str().is_empty()
                    {
                        cx.reveal_path(&info.path);
                    }
                }),
        )
        .item(
            PopupMenuItem::new(t(cx, "conversation-sidebar-copy-session-path"))
                .disabled(!has_path)
                .on_click(move |_, _, cx| {
                    if let Some(info) = session_info_for_key(copy_state.read(cx), &copy_key)
                        && !info.path.as_os_str().is_empty()
                    {
                        cx.write_to_clipboard(ClipboardItem::new_string(
                            info.path.to_string_lossy().into_owned(),
                        ));
                    }
                }),
        )
        .separator()
        .item(
            PopupMenuItem::new(t(cx, "conversation-rename"))
                .disabled(!can_rename || !has_path)
                .on_click(move |_, window, cx| {
                    let _ = owner.update(cx, |this, cx| {
                        if this.state.read(cx).can_rename(&rename_key, cx) {
                            this.rename_dialog(rename_key.clone(), window, cx);
                        }
                    });
                }),
        )
        .item(
            PopupMenuItem::new(t(cx, "conversation-clone"))
                .disabled(!can_clone)
                .on_click(move |_, _, cx| {
                    clone_state.update(cx, |s, cx| s.clone_session(&clone_key, cx));
                }),
        )
        .separator()
        .item(
            PopupMenuItem::new(t(cx, "conversation-delete"))
                .disabled(!can_delete)
                .danger()
                .on_click(move |_, window, cx| {
                    if delete_state.read(cx).can_delete(&delete_key) {
                        if let Some(fallback) = &fallback {
                            fallback.focus(window, cx);
                        }
                        delete_state.update(cx, |s, cx| s.delete(&delete_key, cx));
                    }
                }),
        )
}
pub fn display_title(info: &SessionInfo, cx: &App) -> String {
    if info.title().is_empty() {
        t(cx, "conversation-untitled")
    } else {
        info.title().to_owned()
    }
}
pub fn activity_mark(activity: Activity, cx: &App) -> AnyElement {
    let (key, content) = match activity {
        Activity::Idle => return div().into_any_element(),
        Activity::Loading => (
            "conversation-loading",
            Spinner::new().small().into_any_element(),
        ),
        Activity::Running => (
            "conversation-running",
            Spinner::new().small().into_any_element(),
        ),
        Activity::Waiting => (
            "conversation-waiting",
            Icon::new(IconName::MessageCircle)
                .size_4()
                .text_color(cx.theme().warning)
                .into_any_element(),
        ),
        Activity::Failed => (
            "conversation-failed",
            Icon::new(IconName::CircleAlert)
                .size_4()
                .text_color(cx.theme().danger)
                .into_any_element(),
        ),
    };
    let label = t(cx, key);
    div()
        .id("activity")
        .role(Role::Status)
        .aria_label(label.clone())
        .tooltip(move |window, cx| Tooltip::new(label.clone()).build(window, cx))
        .child(content)
        .into_any_element()
}

fn run(kind: Kind, owner: &WeakEntity<HomeView>, window: &mut Window, cx: &mut App) {
    let _ = owner.update(cx, |home, cx| home.run_action(&Run::new(kind), window, cx));
}

fn sidebar_button(id: &'static str, label: String, icon: IconName, kind: Kind) -> Button {
    Button::new(id)
        .ghost()
        .small()
        .w_full()
        .h_7()
        .min_w_0()
        .accessibility_label(label.clone())
        .tooltip_with_action(label.clone(), &Run::new(kind), Some("Gupi"))
        .child(
            h_flex()
                .w_full()
                .min_w_0()
                .gap_2()
                .child(Icon::new(icon).size_4().flex_none())
                .child(Label::new(label).text_sm().truncate().min_w_0()),
        )
}

impl HomeView {
    pub(super) fn new_conversation(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.state.read(cx).is_temporary() {
            self.state
                .update(cx, |state, cx| state.new_or_reuse(None, cx));
            self.focus_composer(window, cx);
        } else {
            self.open_projects(window, cx);
        }
    }

    pub(super) fn render_sidebar(&self, _window: &Window, cx: &mut Context<Self>) -> AnyElement {
        #[cfg(feature = "performance")]
        let _span = tracing::debug_span!(target: "gupi::performance", "sidebar.render").entered();
        let state = self.state.read(cx);
        let groups = self
            .navigation
            .order
            .iter()
            .filter_map(|cwd| self.navigation.groups.get(cwd))
            .cloned()
            .collect::<Vec<_>>();
        let owner = cx.weak_entity();
        let can_scan = self.action_enabled(Kind::Scan, cx);
        let refreshing = state.catalog().running() && state.catalog().data().is_some();
        let mut items = Vec::new();
        if state.scanning() && !refreshing {
            items.push(NavigationItem::Loading {
                progress: state.catalog().progress(),
            });
        }
        if let Some(error) = state.catalog().error() {
            items.push(NavigationItem::Failed {
                error: error.to_owned(),
                owner: owner.clone(),
                can_retry: can_scan,
            });
        } else if groups.is_empty() && state.catalog().data().is_some() && !state.scanning() {
            items.push(NavigationItem::Empty);
        }
        items.extend(groups.into_iter().map(NavigationItem::Project));
        let new_owner = owner.clone();
        let search_owner = owner.clone();
        let refresh_label = t(cx, "conversation-sidebar-refresh");
        let header = v_flex()
            .w_full()
            .min_w_0()
            .gap_1()
            .child(
                sidebar_button(
                    "new-conversation",
                    t(cx, "conversation-sidebar-new"),
                    IconName::SquarePen,
                    Kind::New,
                )
                .disabled(!self.action_enabled(Kind::New, cx))
                .on_click(move |_, window, cx| run(Kind::New, &new_owner, window, cx)),
            )
            .child(
                sidebar_button(
                    "search-sessions",
                    t(cx, "conversation-search"),
                    IconName::Search,
                    Kind::QuickOpen,
                )
                .when_some(self.navigation.search_focus.as_ref(), |button, focus| {
                    button.track_focus(focus)
                })
                .on_click(move |_, window, cx| run(Kind::QuickOpen, &search_owner, window, cx)),
            )
            .child(
                h_flex()
                    .min_w_0()
                    .h_7()
                    .mt_2()
                    .pl_2()
                    .pr_1()
                    .gap_2()
                    .child(
                        Label::new(t(cx, "conversation-sidebar-projects"))
                            .truncate()
                            .min_w_0()
                            .flex_1()
                            .text_xs()
                            .font_medium()
                            .text_color(cx.theme().muted_foreground),
                    )
                    .child(
                        Button::new("refresh-sessions")
                            .ghost()
                            .xsmall()
                            .icon(IconName::RotateCw)
                            .accessibility_label(refresh_label.clone())
                            .tooltip_with_action(refresh_label, &Run::new(Kind::Scan), Some("Gupi"))
                            .disabled(!can_scan)
                            .on_click(move |_, window, cx| run(Kind::Scan, &owner, window, cx)),
                    ),
            )
            .when(refreshing, |header| {
                header.child(catalog_loading(state.catalog().progress(), true, cx))
            });
        let footer = sidebar_button(
            "sidebar-settings",
            t(cx, "menu-settings"),
            IconName::Settings,
            Kind::Settings,
        )
        .on_click(|_, window, cx| window.dispatch_action(Box::new(menus::ShowSettings), cx));
        Sidebar::new("sessions-sidebar")
            // The collapse transition animates clip-width, which must not lag
            // behind the content width during a pointer-driven resize.
            .collapsible(if self.resizing_sidebar() {
                SidebarCollapsible::None
            } else {
                SidebarCollapsible::Offcanvas
            })
            .collapsed(!self.show_sidebar)
            .border_r_0()
            .header(header)
            .children(items)
            .footer(footer)
            .w(px(self.pane_layout.left))
            .h_full()
            .into_any_element()
    }

    fn toggle_project(&mut self, cwd: &Path, window: &mut Window, cx: &mut Context<Self>) {
        if !self.open_projects.remove(cwd) {
            self.open_projects.insert(cwd.to_owned());
        }
        self.sync_navigation_selection(cx);
        self.save_layout(None, None, window, cx);
    }

    pub(super) fn sidebar_has_focus(&self, window: &Window, cx: &App) -> bool {
        let Some(focus) = window.focused(cx) else {
            return false;
        };
        self.show_sidebar
            && self.focus_handle.contains(&focus, window)
            && (self.navigation.search_focus.as_ref() == Some(&focus)
                || self
                    .navigation
                    .groups
                    .values()
                    .any(|project| project.read(cx).1 == focus))
    }

    pub(super) fn rename_dialog(
        &mut self,
        key: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let title = self
            .state
            .read(cx)
            .infos()
            .into_iter()
            .find(|(target, _)| target == &key)
            .map(|(_, info)| info.title().to_owned())
            .unwrap_or_default();
        let input = cx.new(|cx| {
            let mut s = InputState::new(window, cx);
            s.set_value(title, window, cx);
            s
        });
        let state = self.state.clone();
        window.open_dialog(cx, move |dialog, _, cx| {
            let input2 = input.clone();
            let state = state.clone();
            let key = key.clone();
            dialog
                .title(t(cx, "conversation-rename"))
                .child(Input::new(&input))
                .on_ok(move |_, _, cx| {
                    let name = input2.read(cx).value().to_string();
                    if name.trim().is_empty() {
                        return false;
                    }
                    state.update(cx, |s, cx| s.rename(&key, name.trim().into(), cx))
                })
        });
    }
}

/// Retained presentation cache: only changed projects invalidate their view.
#[derive(Default)]
pub(super) struct Navigation {
    rows: BTreeMap<String, SessionRow>,
    groups: BTreeMap<PathBuf, Entity<ProjectView>>,
    order: Vec<PathBuf>,
    search_focus: Option<FocusHandle>,
}
struct ProjectView(ProjectItem, FocusHandle);
impl Render for ProjectView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.0.render(&self.1, cx)
    }
}
impl HomeView {
    pub(super) fn sync_navigation(&mut self, source: Option<&str>, cx: &mut Context<Self>) {
        if self.state.read(cx).is_temporary() {
            return;
        }
        self.navigation
            .search_focus
            .get_or_insert_with(|| cx.focus_handle());
        let state = self.state.read(cx);
        let mut affected = HashSet::new();
        match source {
            Some(key) => {
                if let Some(session) = state.sessions().get(key) {
                    let row = (
                        key.to_owned(),
                        session.info().clone(),
                        session.activity(),
                        session.unread(),
                    );
                    if self.navigation.rows.get(key) != Some(&row) {
                        if let Some(old) = self.navigation.rows.insert(key.to_owned(), row) {
                            affected.insert(old.1.cwd);
                        }
                        affected.insert(session.info().cwd.clone());
                    }
                    // The catalog alias disappears when a local draft gains a file.
                    let alias = session.info().key();
                    if alias != key
                        && !alias.is_empty()
                        && let Some(old) = self.navigation.rows.remove(&alias)
                    {
                        affected.insert(old.1.cwd);
                    }
                } else if let Some(old) = self.navigation.rows.remove(key) {
                    affected.insert(old.1.cwd);
                }
            }
            None => {
                let rows: BTreeMap<_, _> = state
                    .infos()
                    .into_iter()
                    .map(|(key, info)| {
                        let activity = state
                            .sessions()
                            .get(&key)
                            .map(|s| s.activity())
                            .unwrap_or(Activity::Idle);
                        {
                            let unread = state.sessions().get(&key).is_some_and(|s| s.unread());
                            (key.clone(), (key, info, activity, unread))
                        }
                    })
                    .collect();
                for (key, row) in self.navigation.rows.iter().chain(rows.iter()) {
                    if self.navigation.rows.get(key) != rows.get(key) {
                        affected.insert(row.1.cwd.clone());
                    }
                }
                self.navigation.rows = rows;
            }
        }
        if source.is_some() && affected.is_empty() {
            return;
        }
        self.refresh_navigation(affected, cx);
    }
    pub(super) fn sync_navigation_selection(&mut self, cx: &mut Context<Self>) {
        self.refresh_navigation(HashSet::new(), cx);
    }
    fn refresh_navigation(&mut self, affected: HashSet<PathBuf>, cx: &mut Context<Self>) {
        let selected_key = self.state.read(cx).selected().clone();
        let mut changed = false;
        for cwd in affected {
            let mut rows = self
                .navigation
                .rows
                .values()
                .filter(|(_, info, _, _)| info.cwd == cwd)
                .cloned()
                .collect::<Vec<_>>();
            rows.sort_by(|(ak, a, _, _), (bk, b, _, _)| {
                b.activity.cmp(&a.activity).then(ak.cmp(bk))
            });
            if rows.is_empty() {
                changed |= self.navigation.groups.remove(&cwd).is_some();
                continue;
            }
            let selected = selected_key
                .as_ref()
                .filter(|key| rows.iter().any(|(k, _, _, _)| k == *key))
                .cloned();
            let item = ProjectItem {
                closed: !self.open_projects.contains(&cwd),
                more: self.projects_with_more.contains(&cwd),
                label: String::new(),
                cwd: cwd.clone(),
                rows,
                selected,
                state: self.state.clone(),
                owner: cx.weak_entity(),
            };
            if let Some(group) = self.navigation.groups.get(&cwd) {
                group.update(cx, |group, cx| {
                    let label = group.0.label.clone();
                    group.0 = item;
                    group.0.label = label;
                    cx.notify();
                });
            } else {
                self.navigation
                    .groups
                    .insert(cwd, cx.new(|cx| ProjectView(item, cx.focus_handle())));
            }
            changed = true;
        }
        let selected = self.state.read(cx).selected().clone();
        let basename = |path: &PathBuf| {
            path.file_name()
                .unwrap_or(path.as_os_str())
                .to_string_lossy()
                .into_owned()
        };
        let names = self
            .navigation
            .groups
            .keys()
            .map(basename)
            .collect::<Vec<_>>();
        for (cwd, group) in &self.navigation.groups {
            let name = basename(cwd);
            let label = if names.iter().filter(|other| **other == name).count() > 1 {
                cwd.parent()
                    .and_then(|p| p.file_name())
                    .map(|p| format!("{}/{}", p.to_string_lossy(), name))
                    .unwrap_or(name)
            } else {
                name
            };
            let current = group.read(cx);
            let selected = selected
                .as_ref()
                .filter(|key| current.0.rows.iter().any(|(k, _, _, _)| k == *key))
                .cloned();
            let closed = !self.open_projects.contains(cwd);
            let more = self.projects_with_more.contains(cwd);
            if current.0.selected != selected
                || current.0.closed != closed
                || current.0.more != more
                || current.0.label != label
            {
                group.update(cx, |group, cx| {
                    group.0.selected = selected;
                    group.0.closed = closed;
                    group.0.more = more;
                    group.0.label = label;
                    cx.notify();
                });
                changed = true;
            }
        }
        if changed {
            let mut order = self.navigation.groups.keys().cloned().collect::<Vec<_>>();
            order.sort_by(|a, b| {
                let a_row = &self.navigation.groups[a].read(cx).0.rows[0];
                let b_row = &self.navigation.groups[b].read(cx).0.rows[0];
                b_row
                    .1
                    .activity
                    .cmp(&a_row.1.activity)
                    .then(a_row.0.cmp(&b_row.0))
            });
            self.navigation.order = order;
            cx.notify();
        }
    }
}

pub fn unread_mark(cx: &App) -> impl IntoElement + use<> {
    div()
        .id("session-unread")
        .size_1p5()
        .rounded_full()
        .bg(cx.theme().primary)
        .role(Role::Status)
        .aria_label(t(cx, "notification-unread"))
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod sync_tests {
    use super::HomeView;
    use gpui_kit::AppContext;
    use gpui_kit::TestAppContext;
    use gpui_kit::component::Root;
    use gpui_kit::px;
    use gpui_kit::size;
    use gupi_conversation::conversation::ConversationState;
    use gupi_conversation::conversation::Session;
    use gupi_conversation::conversation::notify;
    use gupi_conversation::conversation::test_support::notify_session;
    use gupi_settings::config::AppLanguage;
    use std::path::PathBuf;
    use std::rc::Rc;

    fn session(name: &str, cwd: &str) -> Session {
        let mut session = Session::from_rpc_messages(&[]);
        session.info_for_test().cwd = cwd.into();
        session.info_for_test().name = Some(name.into());
        *session.state_for_test() = Some(
            serde_json::from_value(serde_json::json!({
                "sessionId": name, "isStreaming": false, "isCompacting": false
            }))
            .unwrap(),
        );
        session
    }

    #[gpui_kit::test]
    fn inserting_a_session_preserves_other_project_views_and_background_updates_preserve_body(
        cx: &mut TestAppContext,
    ) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::host::install_headless(cx);
            app_theme::init(cx);
            gupi_settings::theme::init(cx);
            gupi_settings::i18n::apply(AppLanguage::Chinese, cx);
            gupi_pi_runtime::init(cx);
            cx.set_global(gupi_settings::layout::LayoutState::default());
        });
        let state = cx.new(|cx| ConversationState::new("unused".into(), cx));
        state.update(cx, |s, _| {
            s.sessions_for_test()
                .insert("a".into(), session("Alpha", "/tmp/project-a"));
            s.sessions_for_test()
                .insert("b".into(), session("Beta", "/tmp/project-b"));
            *s.selected_for_test() = Some("a".into());
        });
        let mut home = None;
        let (_, visual) = cx.add_window_view(|window, cx| {
            let view = cx.new(|cx| HomeView::with_state(state.clone(), window, cx));
            home = Some(view.clone());
            Root::new(view, window, cx)
        });
        let home = home.unwrap();
        visual.simulate_resize(size(px(1200.), px(800.)));
        visual.run_until_parked();
        let (a, b, body, history) = visual.update(|_, cx| {
            let home = home.read(cx);
            (
                home.navigation.groups[&PathBuf::from("/tmp/project-a")].clone(),
                home.navigation.groups[&PathBuf::from("/tmp/project-b")].clone(),
                home.views["a"].rows.clone(),
                home.history_list.read(cx).delegate().rows.clone(),
            )
        });
        let notifications = Rc::new(std::cell::Cell::new(0));
        let captured = notifications.clone();
        let _subscription =
            visual.update(|_, cx| cx.observe(&b, move |_, _| captured.set(captured.get() + 1)));
        visual.update(|_, cx| {
            state.update(cx, |s, cx| {
                s.sessions_for_test()
                    .insert("new".into(), session("New", "/tmp/project-a"));
                notify(cx);
            })
        });
        visual.run_until_parked();
        visual.update(|_, cx| {
            let home = home.read(cx);
            assert_eq!(home.navigation.groups[&PathBuf::from("/tmp/project-a")], a);
            assert_eq!(home.navigation.groups[&PathBuf::from("/tmp/project-b")], b);
            assert_eq!(a.read(cx).0.rows.len(), 2);
            assert!(Rc::ptr_eq(&home.views["a"].rows, &body));
            assert!(Rc::ptr_eq(
                &home.history_list.read(cx).delegate().rows,
                &history
            ));
        });
        assert_eq!(
            notifications.get(),
            0,
            "adding in A must not invalidate project B"
        );
        visual.update(|_, cx| {
            state.update(cx, |s, cx| {
                *s.sessions_for_test()
                    .get_mut("b")
                    .unwrap()
                    .content_revision_for_test() += 1;
                notify_session("b", cx);
            })
        });
        visual.run_until_parked();
        visual.update(|_, cx| {
            let home = home.read(cx);
            assert!(Rc::ptr_eq(&home.views["a"].rows, &body));
            assert!(Rc::ptr_eq(
                &home.history_list.read(cx).delegate().rows,
                &history
            ));
        });
        assert_eq!(
            notifications.get(),
            0,
            "body changes must not invalidate unchanged navigation metadata"
        );
        // Disclosure state remains on the owner while the retained project updates.
        visual.update(|_, cx| {
            home.update(cx, |home, cx| {
                home.open_projects.insert("/tmp/project-b".into());
                home.projects_with_more.insert("/tmp/project-b".into());
                home.sync_navigation(None, cx);
            })
        });
        visual.run_until_parked();
        visual.update(|_, cx| {
            assert!(!b.read(cx).0.closed);
            assert!(b.read(cx).0.more);
        });
    }
}
