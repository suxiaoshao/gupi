pub mod actions;
mod attachments;
mod composer;
mod content;
mod editor;
pub use editor::Editor;
mod files;
mod find;
mod git;
mod history;
mod image_preview;
mod input_history;
mod messages;
pub mod navigation;
pub mod palette;
mod panes;
pub mod pickers;
mod progress;
pub(crate) mod quote;
mod resource;
mod session_info;
mod shell;
mod slash;
pub(crate) use slash::FileInsertion;
mod source;
mod titlebar;
mod welcome;
mod workspace;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::Disableable;
use gpui_kit::component::Sizable;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::button::ButtonVariants;
use gpui_kit::component::h_flex;
use gpui_kit::component::input::Enter;
use gpui_kit::component::input::InputEvent;
use gpui_kit::component::input::InputState;
use gpui_kit::component::input::TextareaState;
use gpui_kit::component::list::ListEvent;
use gpui_kit::component::list::ListState;
use gpui_kit::component::message_scroller::MessageScrollerState;
use gpui_kit::component::v_flex;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use gupi_conversation::conversation::ConversationEvent;
use gupi_conversation::conversation::ConversationState;
use gupi_conversation::history::HistoryDetail;
use gupi_conversation::history::HistoryScope;
use gupi_conversation::history::HistoryView;
use gupi_settings::assets::IconName;
use gupi_settings::i18n::t;
use gupi_settings::layout;
use pi_rpc::protocol::StreamingBehavior;
use std::collections::BTreeMap;
use std::collections::HashMap;
use std::collections::HashSet;
use std::path::PathBuf;
use std::rc::Rc;

#[cfg(test)]
struct TestLayoutDirectory(PathBuf);
#[cfg(test)]
impl Global for TestLayoutDirectory {}

struct SessionView {
    files: Entity<files::Files>,
    _files_subscription: Subscription,
    source: Option<Entity<source::Preview>>,
    source_subscription: Option<Subscription>,
    workspace: workspace::Tabs,
    input: Entity<Editor>,
    shell: shell::Input,
    input_browse: Option<input_history::Browse>,
    quote_attachments: Entity<quote::attachments::Attachments>,
    attachment_scroll: ScrollHandle,
    _input_subscriptions: Vec<Subscription>,
    history_canvas: Entity<history::canvas::HistoryCanvas>,
    history_projection: Option<(u64, HistoryDetail)>,
    model_picker: Entity<pickers::Picker>,
    clock: Entity<progress::ProcessClock>,
    list_projection: Option<(u64, HistoryDetail, HistoryScope, Option<String>)>,
    preview: Option<String>,
    process_open: HashMap<String, bool>,
    queue_open: bool,
    notices_open: bool,
    scroller: Entity<MessageScrollerState>,
    navigator: Entity<messages::navigator::Navigator>,
    rows: Rc<Vec<Rc<messages::ChatRow>>>,
    message_rows: HashMap<String, usize>,
    row_positions: Rc<std::cell::RefCell<HashMap<String, usize>>>,
    content_revision: u64,
    markdown: messages::markdown::Registry,
    tools: messages::tools::ToolIndex,
    tool_projection: Option<((u64, u64, bool), Option<String>)>,
    edited_files: messages::edited_files::EditedFiles,
    changes: messages::changes::ChangesState,
}
pub struct HomeView {
    pub(crate) state: Entity<ConversationState>,
    // Handle to the selected session editor; SessionView owns its lifetime and subscriptions.
    pub(crate) input: Entity<Editor>,
    extension_input: Entity<TextareaState>,
    extension_line: Entity<InputState>,
    input_questionnaire: Option<Entity<gpui_kit::component::questionnaire::QuestionnaireState>>,
    questionnaire_subscriptions: Vec<Subscription>,
    shown_key: Option<String>,
    git: git::CurrentRepository,
    message_frame: Rc<std::cell::Cell<u64>>,
    quote_tools: quote::toolbar::State,
    notification_visible: bool,
    shown_request: Option<(String, String)>,
    views: BTreeMap<String, SessionView>,
    history_list: Entity<ListState<history::HistoryDelegate>>,
    history_view: HistoryView,
    history_detail: HistoryDetail,
    history_scope: HistoryScope,
    show_sidebar: bool,
    history_button_focus: FocusHandle,
    workspace_button_focus: FocusHandle,
    panel_button_bounds: [Rc<std::cell::Cell<Option<Bounds<Pixels>>>>; 2],
    workspace_region: FocusHandle,
    history_region: FocusHandle,
    navigation: navigation::Navigation,
    projects_with_more: HashSet<PathBuf>,
    open_projects: HashSet<PathBuf>,
    layout_save: Option<Task<()>>,
    resource_open: Option<Task<()>>,
    resource_owner: WeakEntity<Self>,
    progress: Entity<progress::RetryView>,
    pane_layout: panes::PaneLayout,
    workspace_layout: workspace::layout::Layout,
    pane_drag: Option<panes::Drag>,
    palette: Option<Entity<palette::Palette>>,
    find: Option<Entity<find::FindBar>>,
    find_subscription: Option<Subscription>,
    image_preview: Entity<image_preview::PreviewHost>,
    slash: slash::Completion,
    command_panel: Option<Entity<super::command_palette::CommandPalette>>,
    focus_handle: FocusHandle,
    messages_focus: FocusHandle,
    extension_focus: FocusHandle,
    _subscriptions: Vec<Subscription>,
}
impl HomeView {
    fn layout_directory(cx: &App) -> Result<PathBuf, String> {
        #[cfg(not(test))]
        let _ = cx;
        #[cfg(test)]
        if let Some(directory) = cx.try_global::<TestLayoutDirectory>() {
            return Ok(directory.0.clone());
        }
        gupi_resources::paths::config_dir().map_err(|error| error.to_string())
    }

    pub fn state(&self) -> &Entity<ConversationState> {
        &self.state
    }
    pub fn input(&self) -> &Entity<Editor> {
        &self.input
    }
    fn sync_commands(&self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.notification_visible {
            return;
        }
        let commands = gupi_settings::commands::CONVERSATION_COMMANDS.map(|kind| {
            !window.has_active_dialog(cx)
                && !self.has_image_preview(cx)
                && self.action_enabled(kind, cx)
        });
        gupi_settings::commands::conversation_commands(commands, window, cx);
    }

    fn sync_message_navigation(&self, window: &mut Window, cx: &mut Context<Self>) {
        let temporary = self.state.read(cx).is_temporary();
        let navigator_enabled = self.notification_visible
            && (temporary || self.pane_layout.conversation > 0.)
            && !self.pane_layout.history_overlay
            && !window.has_active_dialog(cx)
            && !self.has_image_preview(cx);
        for (key, view) in &self.views {
            let ready = self
                .state
                .read(cx)
                .sessions()
                .get(key)
                .is_some_and(|session| {
                    matches!(
                        session.body_state(),
                        gupi_conversation::conversation::BodyState::Ready
                            | gupi_conversation::conversation::BodyState::Refreshing(_)
                            | gupi_conversation::conversation::BodyState::RefreshFailed(_)
                    )
                });
            view.navigator.update(cx, |navigator, cx| {
                navigator.set_enabled(
                    navigator_enabled && ready && self.shown_key.as_ref() == Some(key),
                    window,
                    cx,
                )
            });
        }
    }

    fn sync_messages(
        &mut self,
        key: &str,
        force: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        #[cfg(feature = "performance")]
        let _span = tracing::debug_span!(target: "gupi::performance", "home.sync_messages", force)
            .entered();
        let Some(session) = self.state.read(cx).sessions().get(key) else {
            return;
        };
        let tool_revision = session.tool_projection_revision();
        let Some(view) = self.views.get_mut(key) else {
            return;
        };
        let stale_preview = view
            .preview
            .as_ref()
            .is_some_and(|id| session.history().entry(id).is_none());
        if stale_preview {
            view.preview = None;
        }
        view.workspace.reconcile_records(session, window, cx);
        view.changes.sync_scope(session, view.preview.as_deref());
        let tool_snapshot = (view.tool_projection.as_ref()
            != Some(&(tool_revision, view.preview.clone())))
        .then(|| {
            (
                if view
                    .preview
                    .as_deref()
                    .is_none_or(|id| session.history().on_current_path(id))
                {
                    session.tools().clone()
                } else {
                    Vec::new()
                },
                session.info().cwd.to_string_lossy().into_owned(),
            )
        });
        if force || stale_preview || view.content_revision != session.content_revision() {
            if !force
                && !stale_preview
                && view.preview.is_none()
                && let Some(message) = session.message_update_since(view.content_revision)
                && let Some(&index) = view.message_rows.get(&message.id)
                && let Some(row) = Rc::make_mut(&mut view.rows).get_mut(index)
                && Rc::make_mut(row).update_message(message)
            {
                view.content_revision = session.content_revision();
                if !view.scroller.read(cx).is_following_tail() {
                    view.changes.capture_anchors();
                }
                view.scroller.update(cx, |state, cx| {
                    #[cfg(feature = "performance")]
                    let _span = tracing::debug_span!(target: "gupi::performance", "messages.diff_rows", changed_rows = 1).entered();
                    state.remeasure_items(index..index + 1, cx);
                });
                view.navigator.update(cx, |navigator, cx| {
                    navigator.update_row(view.rows.clone(), index, cx)
                });
                Self::sync_edited_files(view, tool_snapshot.as_ref(), tool_revision, window, cx);
                if let Some(find) = &self.find {
                    let sources = view
                        .rows
                        .iter()
                        .flat_map(|row| row.find_sources())
                        .collect();
                    find.update(cx, |find, cx| find.sync(sources, cx));
                }
                return;
            }
            view.changes.sync_scope(session, view.preview.as_deref());
            let rows = messages::project(session, view.preview.as_deref());
            let old = view.rows.clone();
            view.rows = Rc::new(rows.into_iter().map(Rc::new).collect());
            let new = view.rows.clone();
            view.message_rows = new
                .iter()
                .enumerate()
                .flat_map(|(index, row)| row.message_ids().map(move |id| (id.to_owned(), index)))
                .collect();
            *view.row_positions.borrow_mut() = new
                .iter()
                .enumerate()
                .map(|(i, row)| (row.id.clone(), i))
                .collect();
            view.content_revision = session.content_revision();
            view.navigator.update(cx, |navigator, cx| {
                navigator.sync(new.clone(), view.preview.clone(), cx)
            });
            if !view.scroller.read(cx).is_following_tail() {
                view.changes.capture_anchors();
            }
            view.scroller.update(cx, |state, cx| {
                #[cfg(feature = "performance")]
                let _span = tracing::debug_span!(target: "gupi::performance", "messages.diff_rows", old_rows = old.len(), new_rows = new.len()).entered();
                messages::row_sync::sync(
                    state,
                    &old.iter().map(|row| row.id.as_str()).collect::<Vec<_>>(),
                    &new.iter().map(|row| row.id.as_str()).collect::<Vec<_>>(),
                    cx,
                );
                for (index, row) in new.iter().enumerate() {
                    if old.get(index) != Some(row) || row.active() {
                        state.remeasure_items(index..index + 1, cx);
                    }
                }
            });
            Self::sync_edited_files(view, tool_snapshot.as_ref(), tool_revision, window, cx);
            if let Some(find) = &self.find {
                let sources = new.iter().flat_map(|row| row.find_sources()).collect();
                find.update(cx, |find, cx| find.sync(sources, cx));
            }
        } else {
            Self::sync_edited_files(view, tool_snapshot.as_ref(), tool_revision, window, cx);
        }
    }
    fn sync_edited_files(
        view: &mut SessionView,
        snapshot: Option<&(
            Vec<std::sync::Arc<gupi_conversation::conversation::ToolActivity>>,
            String,
        )>,
        revision: (u64, u64, bool),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((live_tools, cwd)) = snapshot else {
            return;
        };
        #[cfg(feature = "performance")]
        let _span = tracing::debug_span!(target: "gupi::performance", "messages.tools_sync", rows = view.rows.len(), live_tools = live_tools.len()).entered();
        let same_history = view
            .tool_projection
            .as_ref()
            .is_some_and(|(old, preview)| old.0 == revision.0 && preview == &view.preview);
        let next = messages::tools::ToolIndex::project_reusing(
            view.rows.iter().map(Rc::as_ref),
            live_tools,
            same_history.then_some(&view.tools),
        );
        let changed: Vec<_> = view
            .rows
            .iter()
            .enumerate()
            .filter_map(|(index, row)| (!view.tools.same_run(&next, &row.id)).then_some(index))
            .collect();
        if !changed.is_empty() && !view.scroller.read(cx).is_following_tail() {
            view.changes.capture_anchors();
        }
        view.edited_files.sync(&next, cwd);
        for tab in &mut view.workspace.changes {
            tab.sync(&view.edited_files, &next, window, cx);
        }
        if view.changes.sync(&view.edited_files, &next, window, cx) {
            view.input.update(cx, |input, cx| input.focus(window, cx));
        }
        view.tools = next;
        view.tool_projection = Some((revision, view.preview.clone()));
        if !changed.is_empty() {
            view.scroller.update(cx, |scroller, cx| {
                for index in changed {
                    scroller.remeasure_items(index..index + 1, cx);
                }
            });
        }
    }
    pub fn has_image_preview(&self, cx: &App) -> bool {
        self.image_preview.read(cx).is_open()
    }
    pub fn submit_or_paste(
        &mut self,
        secondary: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.input.read(cx).is_composing() {
            return;
        }
        if window.has_active_dialog(cx) || self.has_image_preview(cx) {
            return;
        }
        let Some(key) = self.state.read(cx).selected().clone() else {
            return;
        };
        let state = self.state.read(cx);
        if state.is_temporary() && state.current().is_some_and(|s| s.composer_empty()) {
            if !secondary
                && gupi_settings::keybindings::uses_enter(actions::Kind::PasteAnswer, cx)
                && let Some(text) = state.current().and_then(|s| s.completed_answer())
            {
                crate::host::paste_answer(text, window, cx);
            }
            return;
        }
        let preview = self.views.get(&key).and_then(|v| v.preview.as_deref());
        let allowed = self.state.read(cx).current().is_some_and(|s| {
            self.state.read(cx).can_submit(&key, cx)
                && preview.is_none_or(|id| s.history().on_current_path(id))
        });
        if allowed {
            self.state.update(cx, |s, cx| {
                s.send(
                    &key,
                    if secondary {
                        StreamingBehavior::FollowUp
                    } else {
                        StreamingBehavior::Steer
                    },
                    cx,
                )
            });
        }
    }
    pub fn new(command: PathBuf, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let state = cx.new(|cx| ConversationState::new(command, cx));
        Self::with_state(state, window, cx)
    }
    pub fn with_state(
        state: Entity<ConversationState>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        actions::init(cx);
        editor::init(cx);
        shell::init(cx);
        input_history::init(cx);
        quote::attachments::init(cx);
        messages::navigator::init(cx);
        files::init(cx);
        for context in [
            "GupiComposer > Input && ComposerDocument",
            "GupiPalette > Input",
        ] {
            cx.bind_keys([
                KeyBinding::new(
                    "alt-enter",
                    Enter {
                        secondary: true,
                        shift: false,
                    },
                    Some(context),
                ),
                KeyBinding::new(
                    "super-enter",
                    Enter {
                        secondary: false,
                        shift: true,
                    },
                    Some(context),
                ),
            ]);
        }
        let input = cx.new(|cx| Editor::new(state.clone(), None, window, cx));
        let extension_input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(2, 10)
                .searchable(true)
                .submit_on_enter(true)
        });
        let extension_line = cx.new(|cx| InputState::new(window, cx));
        let owner = cx.entity().downgrade();
        let history_list = cx.new(|cx| {
            ListState::new(history::HistoryDelegate::new(owner), window, cx).searchable(false)
        });
        crate::host::present(&state, window, true, cx);
        let subscriptions = vec![
            cx.observe_global_in::<layout::LayoutState>(window, |home, window, cx| {
                home.sync_git_view(window, cx)
            }),
            cx.observe_window_activation(window, |this, window, cx| {
                crate::host::present(&this.state, window, this.notification_visible, cx);
                if !window.is_window_active() {
                    if this.quote_tools.dismiss() {
                        cx.notify();
                    }
                    this.end_workspace_tab_drag(window, cx);
                    for view in this.views.values() {
                        view.navigator
                            .update(cx, |navigator, cx| navigator.dismiss(cx));
                    }
                }
                this.sync_git(window, cx);
                this.sync_worktree(window, cx);
                this.sync_commands(window, cx);
            }),
            cx.observe_window_bounds(window, |home, window, cx| {
                home.fit_layout(window, cx);
                home.sync_worktree(window, cx);
            }),
            cx.observe(&history_list, |_, _, cx| cx.notify()),
            cx.subscribe_in(
                &state,
                window,
                |this, _, event: &ConversationEvent, window, cx| match event {
                    ConversationEvent::Changed(changes) => {
                        if changes.catalog {
                            this.sync_navigation(None, cx);
                        } else {
                            for (key, navigation) in &changes.sessions {
                                if *navigation {
                                    this.sync_navigation(Some(key), cx);
                                }
                            }
                        }
                        if changes.selection {
                            this.sync_navigation_selection(cx);
                        }
                        if changes.catalog
                            || changes.affects(this.state.read(cx).selected().as_ref())
                        {
                            this.sync(false, window, cx);
                        } else if let Some(key) = this.state.read(cx).selected().clone()
                            && changes.bodies.contains(&key)
                        {
                            this.sync_messages(&key, false, window, cx);
                        }
                        for key in changes.sessions.keys() {
                            if !this.state.read(cx).sessions().contains_key(key) {
                                this.views.remove(key);
                            }
                        }
                        if changes.progress {
                            cx.notify();
                        }
                    }
                    ConversationEvent::Notify { .. } | ConversationEvent::Attention(_) => {}
                },
            ),
            cx.subscribe_in(&extension_input, window, |this, input, event, _, cx| {
                let Some((key, id)) = this.shown_request.clone() else {
                    return;
                };
                if matches!(event, InputEvent::Change) {
                    let text = input.read(cx).value().to_string();
                    this.state.update(cx, |state, _| {
                        state.edit_extension_text(&key, &id, text);
                    });
                }
                if matches!(event, InputEvent::PressEnter { shift: false, .. }) {
                    this.submit_extension(cx);
                }
            }),
            cx.subscribe_in(&extension_line, window, |this, input, event, _, cx| {
                let Some((key, id)) = this.shown_request.clone() else {
                    return;
                };
                if matches!(event, InputEvent::Change) {
                    let text = input.read(cx).value().to_string();
                    this.state.update(cx, |state, _| {
                        state.edit_extension_text(&key, &id, text);
                    });
                }
                if matches!(event, InputEvent::PressEnter { shift: false, .. }) {
                    this.submit_extension(cx);
                }
            }),
            cx.subscribe_in(&history_list, window, |this, list, event, window, cx| {
                if let ListEvent::Confirm(ix) = event
                    && let Some(row) = list.read(cx).delegate().rows.get(ix.row)
                {
                    this.preview_node(row.id.clone(), window, cx);
                }
            }),
        ];
        if state.read(cx).selected().is_none() {
            state.update(cx, |state, cx| state.load(cx));
        }
        let mut view = Self {
            state,
            input,
            extension_input,
            extension_line,
            input_questionnaire: None,
            questionnaire_subscriptions: vec![],
            shown_key: None,
            git: Default::default(),
            message_frame: Rc::default(),
            quote_tools: quote::toolbar::State::new(cx),
            notification_visible: true,
            shown_request: None,
            views: BTreeMap::new(),
            history_list,
            history_view: Default::default(),
            history_detail: Default::default(),
            history_scope: Default::default(),
            show_sidebar: cx.global::<layout::LayoutState>().sidebar_visible,
            history_button_focus: cx.focus_handle(),
            workspace_button_focus: cx.focus_handle(),
            panel_button_bounds: [Rc::default(), Rc::default()],
            workspace_region: cx.focus_handle(),
            history_region: cx.focus_handle(),
            navigation: Default::default(),
            projects_with_more: HashSet::new(),
            open_projects: HashSet::new(),
            layout_save: None,
            resource_open: None,
            resource_owner: cx.weak_entity(),
            progress: cx.new(progress::RetryView::new),
            pane_layout: panes::PaneLayout::default(),
            workspace_layout: workspace::layout::Layout::default(),
            pane_drag: None,
            palette: None,
            find: None,
            find_subscription: None,
            image_preview: cx.new(image_preview::PreviewHost::new),
            slash: Default::default(),
            command_panel: None,
            focus_handle: cx.focus_handle(),
            messages_focus: cx.focus_handle().tab_stop(true),
            extension_focus: cx.focus_handle(),
            _subscriptions: subscriptions,
        };
        view.sync_navigation(None, cx);
        view.sync(false, window, cx);
        view.focus_composer(window, cx);
        view._subscriptions
            .push(cx.observe_in(&cx.entity(), window, |this, _, window, cx| {
                this.sync_commands(window, cx);
            }));
        view._subscriptions.push(cx.observe_in(
            &view.image_preview,
            window,
            |this, _, window, cx| {
                this.sync_commands(window, cx);
                this.sync_message_navigation(window, cx);
            },
        ));
        view._subscriptions.push(
            cx.on_focus_in(&view.focus_handle, window, |this, window, cx| {
                this.sync_commands(window, cx);
            }),
        );
        view._subscriptions.push(cx.on_focus_out(
            &view.focus_handle,
            window,
            |_, _, window, cx| {
                // Dialog focus restoration is applied at the end of the effect cycle.
                cx.defer_in(window, |this, window, cx| this.sync_commands(window, cx));
            },
        ));
        let resize_window = window.window_handle();
        let resize_owner = cx.weak_entity();
        view._subscriptions
            .push(cx.intercept_keystrokes(move |event, window, cx| {
                if window.window_handle() != resize_window || event.keystroke.key != "escape" {
                    return;
                }
                let _ = resize_owner.update(cx, |this, cx| {
                    if this.workspace_tab_drag_active() {
                        this.end_workspace_tab_drag(window, cx);
                        cx.stop_propagation();
                    } else if this.pane_drag.is_some() {
                        this.finish_pane_drag(window, cx);
                        cx.stop_active_drag(window);
                        cx.stop_propagation();
                    }
                });
            }));
        view._subscriptions
            .push(cx.on_focus_lost(window, |this, window, cx| {
                let focus = window
                    .focus_lost_restore_target(cx)
                    .unwrap_or_else(|| this.focus_handle.clone());
                focus.focus(window, cx);
                cx.defer_in(window, |this, window, cx| this.sync_commands(window, cx));
            }));
        cx.defer_in(window, |this, window, cx| {
            if let Some(root) = window.root::<gpui_kit::component::Root>().flatten() {
                // Root forwards its presentation plugins' notifications, including dialogs.
                this._subscriptions
                    .push(cx.observe_in(&root, window, |this, _, window, cx| {
                        this.sync_commands(window, cx);
                        this.sync_message_navigation(window, cx);
                    }));
            }
            this.sync_commands(window, cx);
        });
        view
    }
    pub fn set_notification_visible(
        &mut self,
        visible: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        if self.notification_visible != visible {
            self.notification_visible = visible;
            if !visible {
                self.resource_open = None;
            }
            self.sync_git(window, cx);
            self.sync_worktree(window, cx);
            crate::host::present(&self.state, window, visible, cx);
            cx.notify();
        }
    }
    fn sync(&mut self, force: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.sync_git(window, cx);
        let key = self.state.read(cx).selected().clone();
        let shell_focused = self
            .shown_key
            .as_ref()
            .and_then(|key| self.views.get(key))
            .is_some_and(|view| {
                view.shell
                    .editor
                    .focus_handle(cx)
                    .contains_focused(window, cx)
            });
        let changed = self.shown_key != key;
        if changed {
            self.resource_open = None;
        }
        if changed {
            self.quote_tools.dismiss();
            self.stop_shown_git_tasks();
            if let Some(view) = self.shown_key.as_ref().and_then(|key| self.views.get(key)) {
                view.navigator
                    .update(cx, |navigator, cx| navigator.set_enabled(false, window, cx));
            }
            self.end_workspace_tab_drag(window, cx);
            self.close_find(false, window, cx);
            self.slash = Default::default();
        }
        if changed && let Some(view) = self.shown_key.as_ref().and_then(|key| self.views.get(key)) {
            view.clock.update(cx, |clock, cx| clock.sync(None, cx));
            view.history_canvas
                .update(cx, |canvas, cx| canvas.clear_pointer(cx));
            view.model_picker
                .update(cx, |picker, cx| picker.close(window, cx));
        }
        if self.shown_key != key {
            self.pane_layout.maximized = false;
            self.pane_layout.invalidate();
        }
        self.shown_key = key.clone();
        let Some(key) = key else {
            if changed {
                self.shown_request = None;
                self.questionnaire_subscriptions.clear();
                self.input_questionnaire = None;
                self.extension_input
                    .update(cx, |input, cx| input.set_value("", window, cx));
                let owner = cx.weak_entity();
                self.history_list.update(cx, |list, cx| {
                    *list.delegate_mut() = history::HistoryDelegate::new(owner);
                    list.set_selected_index(None, window, cx);
                    cx.notify();
                });
                self.focus_handle.focus(window, cx);
            }
            self.progress
                .update(cx, |progress, cx| progress.sync(None, None, cx));
            cx.notify();
            return;
        };
        if !self.views.contains_key(&key) {
            let history_canvas = cx.new(history::canvas::HistoryCanvas::new);
            self._subscriptions
                .push(cx.observe(&history_canvas, |_, _, cx| cx.notify()));
            let canvas_key = key.clone();
            self._subscriptions.push(cx.subscribe_in(
                &history_canvas,
                window,
                move |this, _, event: &history::canvas::CanvasEvent, window, cx| {
                    match event {
                        history::canvas::CanvasEvent::Preview(id)
                            if this.shown_key.as_ref() == Some(&canvas_key) =>
                        {
                            this.preview_node(id.clone(), window, cx)
                        }
                        history::canvas::CanvasEvent::Navigate(id) => {
                            this.continue_from(&canvas_key, id.clone(), window, cx);
                        }
                        history::canvas::CanvasEvent::Fork(id) => this
                            .state
                            .update(cx, |state, cx| state.fork(&canvas_key, id.clone(), cx)),
                        _ => {}
                    }
                },
            ));
            let scroller = cx.new(|cx| MessageScrollerState::new(0, cx));
            self._subscriptions
                .push(cx.observe(&scroller, |_, _, cx| cx.notify()));
            let navigator_owner = cx.weak_entity();
            let navigator = cx.new(|nav_cx| {
                messages::navigator::Navigator::new(
                    navigator_owner,
                    key.clone(),
                    scroller.clone(),
                    window,
                    nav_cx,
                )
            });
            let picker_state = self.state.clone();
            let source_key = key.clone();
            let model_picker = cx.new(|cx| {
                pickers::Picker::new(
                    move |cx| {
                        picker_state
                            .read(cx)
                            .sessions()
                            .get(&source_key)
                            .map(pickers::Projection::from_session)
                            .unwrap_or_default()
                    },
                    window,
                    cx,
                )
            });
            self._subscriptions
                .push(cx.observe(&model_picker, |_, _, cx| cx.notify()));
            let picker_key = key.clone();
            self._subscriptions.push(cx.subscribe_in(
                &model_picker,
                window,
                move |this, _, event: &pickers::PickerEvent, window, cx| {
                    let owner = this.state.clone();
                    let key = picker_key.clone();
                    let event = event.clone();
                    window.defer(cx, move |_, cx| {
                        owner.update(cx, |state, cx| {
                            if state.selected().as_ref() != Some(&key) {
                                return;
                            }
                            match event {
                                pickers::PickerEvent::Model(selected) => {
                                    let model = state
                                        .sessions()
                                        .get(&key)
                                        .and_then(|s| {
                                            s.model_options().iter().find(|m| {
                                                m.provider == selected.provider
                                                    && m.id == selected.id
                                            })
                                        })
                                        .cloned();
                                    if let Some(model) = model {
                                        state.set_model(&key, model, cx);
                                    }
                                }
                                pickers::PickerEvent::Thinking(level) => {
                                    state.set_thinking(&key, level, cx)
                                }
                                pickers::PickerEvent::ResetModel
                                | pickers::PickerEvent::ResetThinking => {}
                                pickers::PickerEvent::Load => state.refresh_models(&key, cx),
                                pickers::PickerEvent::Refresh => {
                                    state.refresh_models(&key, cx);
                                }
                            }
                        })
                    });
                },
            ));
            let input = cx.new(|cx| Editor::new(self.state.clone(), Some(key.clone()), window, cx));
            let input_key = key.clone();
            let mut input_subscriptions =
                vec![
                    cx.observe(&input, |_, _, cx| cx.notify()),
                    cx.subscribe_in(&input, window, move |this, input, event, window, cx| {
                        match event {
                            InputEvent::Change => {
                                let editor = input.read(cx);
                                let value = editor.value(cx);
                                let markdown = editor.document(cx).map_or_else(
                                    String::new,
                                    gupi_conversation::draft::Draft::markdown,
                                );
                                this.input_edited(&input_key, &markdown);
                                if this.shown_key.as_ref() == Some(&input_key) {
                                    let owner = cx.weak_entity();
                                    let session = input_key.clone();
                                    window.on_next_frame(move |window, cx| {
                                        _ = owner.update(cx, |this, cx| {
                                            if this.shown_key.as_ref() == Some(&session)
                                                && this.input.read(cx).value(cx) == value
                                            {
                                                this.open_slash_if_needed(&value, window, cx);
                                            }
                                        });
                                    });
                                }
                            }
                            InputEvent::PressEnter {
                                secondary,
                                shift: false,
                            } if this.shown_key.as_ref() == Some(&input_key) => {
                                this.submit_or_paste(*secondary, window, cx);
                            }
                            _ => {}
                        }
                    }),
                ];
            let shell = shell::Input::new(window, cx);
            let shell_key = key.clone();
            input_subscriptions.push(cx.observe(&shell.editor, |_, _, cx| cx.notify()));
            input_subscriptions.push(cx.subscribe_in(
                &shell.editor,
                window,
                move |this, _, event, window, cx| {
                    if let Some(view) = this.views.get_mut(&shell_key)
                        && matches!(event, InputEvent::Change | InputEvent::Blur)
                    {
                        view.shell.second_bang = false;
                    }
                    if this.shown_key.as_ref() == Some(&shell_key)
                        && matches!(event, InputEvent::PressEnter { shift: false, .. })
                    {
                        this.run_shell_input(window, cx);
                    }
                },
            ));
            let root = self.state.read(cx).sessions()[&key].info().cwd.clone();
            let files = cx.new(|cx| files::Files::new(root, window, cx));
            let files_key = key.clone();
            let files_subscription = cx.subscribe_in(
                &files,
                window,
                move |this, _, event: &files::OpenFile, window, cx| {
                    if this.shown_key.as_ref() == Some(&files_key) {
                        this.open_source(event.0.clone(), event.1, window, cx);
                    }
                },
            );
            let quote_attachments = cx.new(|cx| {
                quote::attachments::Attachments::new(
                    self.state.clone(),
                    key.clone(),
                    input.clone(),
                    cx,
                )
            });
            self._subscriptions
                .push(cx.observe(&quote_attachments, |_, _, cx| cx.notify()));
            self.views.insert(
                key.clone(),
                SessionView {
                    files,
                    _files_subscription: files_subscription,
                    source: None,
                    source_subscription: None,
                    workspace: workspace::Tabs::new(cx),
                    quote_attachments,
                    attachment_scroll: ScrollHandle::new(),
                    input,
                    input_browse: None,
                    shell,
                    _input_subscriptions: input_subscriptions,
                    history_canvas,
                    history_projection: None,
                    model_picker,
                    clock: cx.new(progress::ProcessClock::new),
                    list_projection: None,
                    preview: None,
                    process_open: HashMap::new(),
                    queue_open: false,
                    notices_open: false,
                    scroller,
                    navigator,
                    rows: Rc::new(vec![]),
                    message_rows: HashMap::new(),
                    row_positions: Rc::default(),
                    content_revision: u64::MAX,
                    markdown: Default::default(),
                    tools: Default::default(),
                    tool_projection: None,
                    edited_files: Default::default(),
                    changes: Default::default(),
                },
            );
        }
        self.reconcile_git_tab_for_session(&key, window, cx);
        if self.pane_layout.visible(panes::Panel::Workspace) {
            self.views[&key]
                .files
                .update(cx, |files, cx| files.ensure_loaded(window, cx));
        }
        // The page selects the session's retained editor; switching never resets it.
        let input = self.views[&key].input.clone();
        if self.input.entity_id() != input.entity_id() {
            let focused = shell_focused || self.input.read(cx).focus_handle(cx).is_focused(window);
            self.input = input;
            if focused {
                self.focus_composer(window, cx);
            }
        }
        let view = self.views.get_mut(&key).unwrap();
        view.model_picker
            .update(cx, |picker, cx| picker.sync_controls(window, cx));
        let Some(session) = self.state.read(cx).sessions().get(&key) else {
            return;
        };
        let retry = session.retry().clone();
        let summary_retry = session.summary_retry().clone();
        let started_at = session.run_started_at();
        self.progress
            .update(cx, |progress, cx| progress.sync(retry, summary_retry, cx));
        self.views[&key]
            .clock
            .update(cx, |clock, cx| clock.sync(started_at, cx));
        let Some(session) = self.state.read(cx).sessions().get(&key) else {
            return;
        };
        let draft = session.document().clone();
        let request = session.pending_ui().front().map(|p| {
            (
                p.request.id.clone(),
                p.text.clone(),
                p.request.method.clone(),
                p.selection.clone(),
            )
        });
        self.sync_messages(&key, changed || force, window, cx);
        let view = self.views.get_mut(&key).unwrap();
        let Some(session) = self.state.read(cx).sessions().get(&key) else {
            return;
        };
        let history_key = (
            session.history().revision,
            self.history_detail,
            self.history_scope,
            view.preview.clone(),
        );
        let forkable: HashSet<_> = session
            .fork_options()
            .iter()
            .map(|m| m.entry_id.clone())
            .collect();
        let can_fork = !session.settings_busy() && !session.model_change().unconfirmed();
        let can_navigate = session.can_navigate();
        let history_changed =
            changed || force || view.list_projection.as_ref() != Some(&history_key);
        let controls_changed = self.history_list.read(cx).delegate().forkable != forkable
            || self.history_list.read(cx).delegate().can_fork != can_fork
            || self.history_list.read(cx).delegate().can_navigate != can_navigate;
        if history_changed || controls_changed {
            view.list_projection = Some(history_key);
            let history_rows = if history_changed {
                Rc::new(session.history().list_rows(
                    self.history_detail,
                    self.history_scope,
                    view.preview.as_deref(),
                ))
            } else {
                self.history_list.read(cx).delegate().rows.clone()
            };
            let target = view
                .preview
                .clone()
                .or_else(|| session.history().leaf.clone());
            let selected = self
                .history_list
                .read(cx)
                .delegate()
                .selected_id
                .clone()
                .filter(|_| !changed)
                .or(target)
                .and_then(|id| session.history().visible_ancestor(&id, self.history_detail))
                .filter(|id| history_rows.iter().any(|row| &row.id == id))
                .or_else(|| {
                    view.preview
                        .as_deref()
                        .and_then(|id| session.history().visible_ancestor(id, self.history_detail))
                        .filter(|id| history_rows.iter().any(|row| &row.id == id))
                })
                .or_else(|| {
                    history_rows
                        .iter()
                        .find(|row| row.current)
                        .or_else(|| history_rows.last())
                        .map(|row| row.id.clone())
                });
            let projection = (session.history().revision, self.history_detail);
            let canvas_rows = if view.history_projection != Some(projection) {
                let rows = session.history().tree_rows(self.history_detail);
                view.history_projection = Some(projection);
                Some((
                    rows,
                    session
                        .history()
                        .entries
                        .iter()
                        .map(|entry| entry.id.clone())
                        .collect(),
                ))
            } else {
                None
            };
            let canvas_preview = view
                .preview
                .as_deref()
                .and_then(|id| session.history().visible_ancestor(id, self.history_detail));
            let history_preview = view
                .preview
                .as_deref()
                .and_then(|id| session.history().visible_ancestor(id, self.history_detail));
            view.history_canvas.update(cx, |canvas, cx| {
                canvas.sync(
                    canvas_rows,
                    canvas_preview,
                    forkable.clone(),
                    can_fork,
                    can_navigate,
                    cx,
                )
            });
            self.history_list.update(cx, |list, cx| {
                let old_selected = list.delegate().selected_id.clone();
                let old_lane_offset = list.delegate().lane_offset;
                let delegate = list.delegate_mut();
                if history_changed {
                    delegate.graph =
                        Rc::new(gupi_conversation::history::HistoryGraph::new(&history_rows));
                }
                delegate.preview_id = history_preview;
                if changed {
                    delegate.lane_offset = 0;
                }
                delegate.rows = history_rows;
                delegate.session = key.clone();
                delegate.forkable = forkable;
                delegate.can_fork = can_fork;
                delegate.can_navigate = can_navigate;
                let ix = selected
                    .as_ref()
                    .and_then(|id| delegate.rows.iter().position(|r| &r.id == id))
                    .map(gpui_kit::component::IndexPath::new);
                list.set_selected_index(ix, window, cx);
                if changed {
                    list.scroll_to_selected_item(window, cx);
                }
                if !changed && selected == old_selected {
                    // Incoming content must not undo deliberate horizontal browsing.
                    let delegate = list.delegate_mut();
                    delegate.lane_offset = old_lane_offset;
                    delegate.pan(0);
                }
                cx.notify();
            });
        }
        if self.pane_layout.visible(panes::Panel::History) {
            self.state
                .update(cx, |state, cx| state.read_visible_history(&key, cx));
        }
        let view = self.views.get_mut(&key).unwrap();
        let readonly = !self.state.read(cx).sessions()[&key].can_edit_draft()
            || view.preview.as_ref().is_some_and(|preview| {
                !self.state.read(cx).sessions()[&key]
                    .history()
                    .on_current_path(preview)
            });
        if view.input.update(cx, |input, cx| {
            input.set_readonly(readonly, window, cx);
            input.sync_external(draft, window, cx)
        }) {
            view.input_browse = None;
        }
        if let Some((id, text, method, selection)) = request {
            let request_key = (key, id);
            if self.shown_request.as_ref() != Some(&request_key) {
                self.shown_request = Some(request_key.clone());
                self.questionnaire_subscriptions.clear();
                match method {
                    pi_rpc::protocol::UiMethod::Select { options, .. } => {
                        if let Some(selection) = selection {
                            let (key, id) = request_key;
                            self.questionnaire_subscriptions
                                .push(cx.observe(&selection, |_, _, cx| cx.notify()));
                            use gpui_kit::component::questionnaire::QuestionnaireEvent;
                            self.questionnaire_subscriptions.push(cx.subscribe(
                                &selection,
                                move |this, _, event: &QuestionnaireEvent, cx| {
                                    if let QuestionnaireEvent::Submit(submission) = event
                                        && let Some(value) = submission
                                            .answer("answer")
                                            .and_then(|a| a.choices().first())
                                        && let Ok(ix) = value.parse::<usize>()
                                        && let Some(value) = options.get(ix)
                                    {
                                        this.state.update(cx, |state, cx| {
                                            state.reply(
                                                &key,
                                                &id,
                                                pi_rpc::protocol::UiReply::Value {
                                                    value: value.clone(),
                                                },
                                                cx,
                                            );
                                        });
                                    }
                                },
                            ));
                            selection.update(cx, |selection, cx| {
                                if !window.has_active_dialog(cx) {
                                    selection.focus_current_item(window, cx);
                                }
                            });
                        }
                    }
                    pi_rpc::protocol::UiMethod::Input {
                        title, placeholder, ..
                    } => {
                        self.extension_line.update(cx, |input, cx| {
                            input.set_value(text, window, cx);
                            input.set_placeholder(placeholder.unwrap_or_default(), window, cx);
                            if !window.has_active_dialog(cx) {
                                input.focus(window, cx);
                            }
                        });
                        use gpui_kit::component::questionnaire::QuestionnaireEvent;
                        use gpui_kit::component::questionnaire::QuestionnaireInputDefinition;
                        use gpui_kit::component::questionnaire::QuestionnaireItemDefinition;
                        use gpui_kit::component::questionnaire::QuestionnaireState;
                        let item = QuestionnaireItemDefinition::new("answer", title.clone())
                            .with_input(QuestionnaireInputDefinition::new(
                                self.extension_line.clone(),
                                title,
                            ));
                        let questionnaire = cx.new(|cx| {
                            QuestionnaireState::new(vec![item], cx).expect("one input question")
                        });
                        self.questionnaire_subscriptions
                            .push(cx.observe(&questionnaire, |_, _, cx| cx.notify()));
                        let (key, id) = request_key;
                        let input = self.extension_line.clone();
                        self.questionnaire_subscriptions.push(cx.subscribe(
                            &questionnaire,
                            move |this, _, event: &QuestionnaireEvent, cx| {
                                if matches!(event, QuestionnaireEvent::Submit(_)) {
                                    // Pi accepts the original input, including surrounding whitespace.
                                    let value = input.read(cx).value().to_string();
                                    this.state.update(cx, |state, cx| {
                                        state.reply(
                                            &key,
                                            &id,
                                            pi_rpc::protocol::UiReply::Value { value },
                                            cx,
                                        )
                                    });
                                }
                            },
                        ));
                        self.input_questionnaire = Some(questionnaire);
                    }
                    pi_rpc::protocol::UiMethod::Editor { .. } => {
                        self.extension_input.update(cx, |input, cx| {
                            input.set_value(text, window, cx);
                            input.set_submit_on_enter(true, cx);
                            if !window.has_active_dialog(cx) {
                                input.focus(window, cx);
                            }
                        });
                    }
                    _ => {
                        if !window.has_active_dialog(cx) {
                            self.extension_focus.focus(window, cx);
                        }
                    }
                }
            }
        } else if self.shown_request.take().is_some() {
            self.questionnaire_subscriptions.clear();
            self.input_questionnaire = None;
            if !window.has_active_dialog(cx) {
                let shell = &self.views[&key].shell;
                if shell.open {
                    shell.editor.focus_handle(cx).focus(window, cx);
                } else {
                    self.input.update(cx, |input, cx| input.focus(window, cx));
                }
            }
        }
        self.fit_layout(window, cx);
        self.sync_worktree(window, cx);
        cx.notify();
    }
    fn preview_node(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
        self.close_find(false, window, cx);
        let Some(key) = self.shown_key.clone() else {
            return;
        };
        if let Some(view) = self.views.get_mut(&key) {
            view.preview = Some(id.clone());
            view.history_canvas
                .update(cx, |canvas, cx| canvas.reveal(id.clone(), cx));
        }
        self.sync(true, window, cx);
        if let Some(view) = self.views.get_mut(&key)
            && let Some(index) = messages::reveal_entry(
                view.rows.iter().map(Rc::as_ref),
                &view.tools,
                &id,
                &mut view.process_open,
            )
        {
            view.scroller.update(cx, |s, cx| {
                s.remeasure_items(index..index + 1, cx);
                s.scroll_to_item(index, cx);
            });
        }
    }
    fn continue_from(
        &mut self,
        key: &str,
        entry: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self
            .state
            .read(cx)
            .sessions()
            .get(key)
            .is_some_and(|session| session.can_navigate())
        {
            return;
        }
        self.state
            .update(cx, |state, cx| state.navigate(key, entry, cx));
        self.return_current(window, cx);
        self.input.update(cx, |input, cx| input.focus(window, cx));
    }

    fn return_current(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close_find(false, window, cx);
        if let Some(key) = &self.shown_key
            && let Some(view) = self.views.get_mut(key)
        {
            view.preview = None;
            view.scroller.update(cx, |s, cx| s.scroll_to_end(cx));
        }
        self.sync(true, window, cx);
    }
    fn pick_directory(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let prompt = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some(t(cx, "conversation-project").into()),
        });
        cx.spawn_in(window, async move |owner, cx| {
            if let Ok(Ok(Some(paths))) = prompt.await
                && let Some(path) = paths.into_iter().next()
            {
                let _ = owner.update_in(cx, |this, window, cx| {
                    this.state
                        .update(cx, |s, cx| s.new_or_reuse(Some(path), cx));
                    this.focus_composer(window, cx);
                });
            }
        })
        .detach();
    }
    fn save_layout(
        &mut self,
        left: Option<f32>,
        right: Option<f32>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.state.read(cx).is_temporary() {
            return;
        }
        let mut layout = layout::capture(window, cx.global::<layout::LayoutState>());
        layout.sidebar_visible = self.show_sidebar;
        if let Some(width) = left {
            layout.sidebar_width_rem = width / f32::from(window.rem_size());
        }
        if let Some(width) = right {
            layout.navigator_width_rem = width / f32::from(window.rem_size());
        }
        cx.set_global(layout.clone());
        let previous = self.layout_save.take();
        let directory = Self::layout_directory(cx);
        self.layout_save = Some(cx.spawn(async move |_, cx| {
            if let Some(previous) = previous {
                previous.await;
            }
            let result = cx
                .background_spawn(async move {
                    directory.and_then(|dir| layout::save(&dir.join("state.toml"), &layout))
                })
                .await;
            if let Err(error) = result {
                tracing::warn!(%error,"panel layout save failed");
            }
        }));
    }
    pub fn flush(&mut self, cx: &mut Context<Self>) -> Task<()> {
        let save = self.state.update(cx, |s, cx| s.flush(cx));
        let layout = self.layout_save.take();
        cx.spawn(async move |_, _| {
            save.await;
            if let Some(layout) = layout {
                layout.await;
            }
        })
    }
}
impl HomeView {
    fn render_workspace_recovery(&self, cx: &App) -> Option<impl IntoElement + use<>> {
        let owner = self.state.clone();
        let state = owner.read(cx);
        let error = state.workspace_recovery_error()?;
        Some(
            h_flex()
                .items_start()
                .gap_2()
                .px_3()
                .py_2()
                .border_b_1()
                .border_color(cx.theme().border)
                .child(crate::diagnostic::message(
                    "workspace-recovery-details",
                    "conversation-storage-failed",
                    error,
                    cx,
                ))
                .child(
                    Button::new("backup-and-reset-workspace")
                        .small()
                        .flex_none()
                        .label(format!("{}…", t(cx, "conversation-workspace-recover")))
                        .disabled(!state.can_recover_workspace())
                        .on_click(move |_, window, cx| {
                            if window.has_active_dialog(cx) {
                                return;
                            }
                            let owner = owner.clone();
                            window.open_alert_dialog(cx, move |dialog, _, cx| {
                                let owner = owner.clone();
                                dialog
                                    .confirm()
                                    .title(t(cx, "conversation-workspace-recover"))
                                    .description(t(
                                        cx,
                                        "conversation-workspace-recover-description",
                                    ))
                                    .ok_text(t(cx, "conversation-workspace-recover"))
                                    .ok_variant(gpui_kit::component::button::ButtonVariant::Danger)
                                    .cancel_text(t(cx, "action-cancel"))
                                    .on_ok(move |_, _, cx| {
                                        owner.update(cx, |state, cx| {
                                            state.backup_and_reset_workspace(cx)
                                        });
                                        true
                                    })
                            });
                        }),
                ),
        )
    }
}

impl Render for HomeView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(feature = "performance")]
        let _span = tracing::debug_span!(target: "gupi::performance", "home.render", view = ?cx.entity_id()).entered();
        let temporary = self.state.read(cx).is_temporary();
        if !temporary {
            self.validate_workspace_tab_drag(window, cx);
            self.fit_layout(window, cx);
        }
        self.sync_message_navigation(window, cx);
        for (key, view) in &self.views {
            let shown = self.shown_key.as_ref() == Some(key)
                && self.state.read(cx).selected().as_ref() == Some(key);
            let conversation = shown && (temporary || self.pane_layout.conversation > 0.);
            let file = shown
                && self.pane_layout.visible(panes::Panel::Workspace)
                && view.workspace.active.is_none()
                && self.workspace_layout.main_width > 0.;
            view.quote_attachments.update(cx, |cards, cx| {
                cards.paint_source(
                    |source| {
                        source.visible(
                            view,
                            conversation,
                            file,
                            shown
                                && self.pane_layout.visible(panes::Panel::Workspace)
                                && self.workspace_layout.main_width > 0.,
                        )
                    },
                    cx,
                )
            });
        }
        let quote_tools = self.render_quote_tools(window, cx);
        if temporary {
            let empty =
                self.state.read(cx).current().is_some_and(|s| {
                    s.empty_conversation() && !s.busy() && s.pending_ui().is_empty()
                });
            let content = if empty {
                v_flex()
                    .size_full()
                    .justify_center()
                    .items_center()
                    .px_8()
                    .py_12()
                    .child(div().w_full().max_w(px(780.)).child(self.render_composer(
                        px(820.),
                        window,
                        cx,
                    )))
            } else {
                v_flex()
                    .size_full()
                    .min_w_0()
                    .children(self.find.clone())
                    .child(self.render_messages(px(820.), window, cx))
                    .child(self.render_composer(px(820.), window, cx))
            };
            let content = v_flex()
                .relative()
                .size_full()
                .when(empty, |view| view.children(self.find.clone()))
                .child(content)
                .child(quote::toolbar::events(cx.weak_entity()))
                .child(quote_tools)
                .children(self.render_completion(cx))
                .child(self.image_preview.clone())
                .key_context("Gupi")
                .on_action(cx.listener(Self::quote))
                .track_focus(&self.focus_handle)
                .into_any_element();
            #[cfg(feature = "performance")]
            let content = crate::performance::measure("home", false, content);
            return content;
        }
        let titlebar = self.render_titlebar(window, cx);
        let window_titlebar = crate::chrome::window_title_bar(window, cx);
        let center = self.render_workspace(window, cx);
        let mut center_panel = div()
            .id("conversation-center")
            .debug_selector(|| "conversation-center".into())
            .relative()
            .flex_1()
            .min_w_0()
            .h_full()
            .child(center);
        if self.show_sidebar {
            center_panel = center_panel.child(self.pane_handle(panes::Side::Left, cx));
        }
        let columns = h_flex()
            .items_stretch()
            .size_full()
            .child(self.render_sidebar(window, cx))
            .child(center_panel);
        let mut shell = div().relative().flex_1().min_h_0().w_full().child(columns);
        if self.pane_layout.history_overlay && self.pane_layout.conversation > 0. {
            let right = if self.pane_layout.workspace_docked {
                self.pane_layout.workspace_width + panes::geometry::DIVIDER
            } else {
                0.
            };
            shell = shell.child(
                div()
                    .id("panel-overlay")
                    .occlude()
                    .absolute()
                    .right(px(right))
                    .top_0()
                    .bottom_0()
                    .w(px(self.pane_layout.history_width))
                    .key_context("GupiNavigatorOverlay")
                    .on_action(
                        cx.listener(|this, _: &actions::CloseNavigator, window, cx| {
                            this.close_navigator(window, cx)
                        }),
                    )
                    .on_mouse_down_out(cx.listener(|this, event: &MouseDownEvent, window, cx| {
                        if !this.panel_button_bounds.iter().any(|bounds| {
                            bounds
                                .get()
                                .is_some_and(|bounds| bounds.contains(&event.position))
                        }) {
                            this.close_navigator(window, cx);
                        }
                    }))
                    .child(
                        div()
                            .size_full()
                            .track_focus(&self.history_region)
                            .child(self.render_history_card(true, cx)),
                    ),
            );
        }
        shell = shell
            .child(panes::ResizeEvents(cx.weak_entity()))
            .child(workspace::strip_events(cx.weak_entity()));
        let content = v_flex()
            .key_context("Gupi")
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(Self::run_action))
            .on_action(cx.listener(Self::quote))
            .on_action(cx.listener(
                |this, _: &gupi_settings::commands::ShowCommandPalette, window, cx| {
                    this.run_action(&actions::Run::new(actions::Kind::Palette), window, cx)
                },
            ))
            .size_full()
            .relative()
            .children(window_titlebar)
            .child(titlebar)
            .children(self.render_workspace_recovery(cx))
            .child(shell)
            .child(quote::toolbar::events(cx.weak_entity()))
            .child(quote_tools)
            .children(self.render_session_search(window, cx))
            .children(self.render_completion(cx))
            .child(self.image_preview.clone())
            .into_any_element();
        #[cfg(feature = "performance")]
        let content = crate::performance::measure("home", false, content);
        content
    }
}
