use super::*;
use crate::features::settings::composition::{PageLayout, SettingsRow, SettingsSection, control};
use gpui_kit::component::Sizable;
use gpui_kit::component::WindowExt;
use gpui_kit::component::kbd::Kbd;
use gpui_kit::component::tag::Tag;
use gpui_kit::component::{FocusableExt, Selectable};
use gpui_kit::prelude::FluentBuilder;
use gupi_settings::commands::Kind;
use gupi_settings::keybindings;
use gupi_settings::keybindings::COMMANDS;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Group {
    Application,
    Conversation,
    Workspace,
    Files,
    Temporary,
}
impl Group {
    pub const ALL: [Self; 5] = [
        Self::Application,
        Self::Conversation,
        Self::Workspace,
        Self::Files,
        Self::Temporary,
    ];
    pub fn of(kind: Kind) -> Self {
        match kind {
            Kind::Palette
            | Kind::QuickOpen
            | Kind::New
            | Kind::Settings
            | Kind::Sidebar
            | Kind::Scan
            | Kind::ShowMain
            | Kind::Quit => Self::Application,
            Kind::PreviousShellCommand
            | Kind::NextShellCommand
            | Kind::FocusInput
            | Kind::Model
            | Kind::Stop
            | Kind::Find
            | Kind::CopyLastAnswer
            | Kind::Compact
            | Kind::Reconnect
            | Kind::Rename
            | Kind::Clone
            | Kind::Close
            | Kind::SessionInfo => Self::Conversation,
            Kind::History
            | Kind::OpenHistory
            | Kind::ProjectFiles
            | Kind::CloseSource
            | Kind::FocusSource => Self::Workspace,
            Kind::Export | Kind::Reveal | Kind::CopyPath | Kind::Delete => Self::Files,
            Kind::TemporaryActions
            | Kind::PasteAnswer
            | Kind::CopyTemporaryAnswer
            | Kind::RevealWorkspace
            | Kind::HideTemporary
            | Kind::TrashTemporary
            | Kind::TemporarySession(_) => Self::Temporary,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Application => "settings-key-group-app",
            Self::Conversation => "settings-key-group-conversation",
            Self::Workspace => "settings-key-group-workspace",
            Self::Files => "settings-key-group-files",
            Self::Temporary => "temporary-title",
        }
    }
}

/// Where a command's binding is active, following the key contexts in
/// `gupi_settings::keybindings`.
pub(super) fn scope_key(kind: Kind) -> &'static str {
    match kind {
        Kind::Settings | Kind::ShowMain | Kind::Quit => "settings-key-scope-any-window",
        Kind::Palette => "settings-key-scope-palette",
        Kind::Find => "settings-key-scope-messages",
        Kind::Stop => "settings-key-scope-stop",
        Kind::PasteAnswer => "settings-key-scope-temporary-paste",
        kind if kind.temporary_only() => "settings-key-scope-temporary",
        _ => "settings-key-scope-conversation",
    }
}

/// Keycaps for a stored binding; `None` when nothing is bound or it does not parse.
pub(super) fn keycaps(value: &str, cx: &App) -> Option<AnyElement> {
    let strokes = value
        .split_whitespace()
        .map(|text| Keystroke::parse_with_os(text, cx.platform_info().os))
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    (!strokes.is_empty()).then(|| {
        h_flex()
            .gap_1()
            .children(strokes.into_iter().map(Kbd::new))
            .into_any_element()
    })
}

/// The focusable key area that shows the binding and receives recording.
pub(super) fn key_area(
    id: impl Into<ElementId>,
    focus: &FocusHandle,
    value: &str,
    command: &str,
    recording: bool,
    cx: &App,
) -> Button {
    Button::new(id)
        .small()
        .ghost()
        .focus_ring(false)
        .track_focus(focus)
        .accessibility_label({
            let mut args = fluent_bundle::FluentArgs::new();
            args.set("command", command);
            args.set(
                "binding",
                if value.is_empty() {
                    t(cx, "settings-key-unbound")
                } else {
                    value.to_owned()
                },
            );
            args.set("state", t(cx, "settings-key-recording"));
            gupi_settings::i18n::t_with_args(
                cx,
                if recording {
                    "settings-key-control-recording"
                } else {
                    "settings-key-control-label"
                },
                &args,
            )
        })
        .h_auto()
        .min_h_7()
        .max_w_full()
        .min_w_0()
        .flex_wrap()
        .justify_start()
        .px_1()
        .gap_1()
        .bg(cx.theme().transparent)
        .child(if recording {
            div()
                .whitespace_normal()
                .text_sm()
                .text_color(cx.theme().muted_foreground)
                .child(t(cx, "settings-key-recording"))
                .into_any_element()
        } else {
            keycaps(value, cx).unwrap_or_else(|| {
                div()
                    .text_sm()
                    .text_color(cx.theme().muted_foreground)
                    .child(if value.is_empty() {
                        t(cx, "settings-key-unbound")
                    } else {
                        value.to_owned()
                    })
                    .into_any_element()
            })
        })
}

/// One pointer/focus region; the two buttons keep their own Kit activation behavior.
pub(super) fn binding_capsule(
    id: impl Into<ElementId>,
    group: SharedString,
    focus: &FocusHandle,
    area: Button,
    clear: Option<Button>,
    window: &Window,
    cx: &App,
) -> AnyElement {
    let focused = focus.contains_focused(window, cx);
    let selector = group.clone();
    h_flex()
        .id(id)
        .debug_selector(move || selector.to_string())
        .group(group.clone())
        .track_focus(focus)
        .min_w_0()
        .max_w_full()
        .p_1()
        .gap_0p5()
        .rounded_full()
        .border_1()
        .border_color(cx.theme().border)
        .bg(cx.theme().muted.opacity(0.3))
        .hover(|style| {
            style.border_color(if focused {
                cx.theme().ring
            } else {
                cx.theme().ring.opacity(0.6)
            })
        })
        .when(focused, |capsule| capsule.border_color(cx.theme().ring))
        .child(area)
        .children(clear.map(|clear| {
            clear
                .rounded_full()
                .flex_shrink_0()
                .opacity(0.)
                .group_hover(group, |style| style.opacity(1.))
                .when(focused, |slot| slot.opacity(1.))
        }))
        .into_any_element()
}

struct KeyError {
    message: String,
    /// Another application command that already uses the recorded key.
    conflict: Option<usize>,
}

pub(super) struct KeysView {
    controller: Entity<ConfigController>,
    /// The shown value of each command: the saved binding, or the draft while editing.
    drafts: Vec<SharedString>,
    focus: Vec<FocusHandle>,
    regions: Vec<FocusHandle>,
    editing: Option<usize>,
    error: Option<KeyError>,
    capture: Option<Subscription>,
    search: Entity<InputState>,
    customized_only: bool,
    key_query: Option<Keystroke>,
    key_capture: Option<Subscription>,
    sessions_open: bool,
    _subscriptions: Vec<Subscription>,
}
impl KeysView {
    pub fn actions(owner: &Entity<Self>) -> SettingsSection {
        let owner = owner.clone();
        SettingsSection::new().item(
            SettingsRow::content(move |_, _, cx| Self::render_actions(&owner, cx))
                .keywords(["快捷键 keys keyboard shortcut 恢复默认 reset defaults global template task 全局快捷任务 模板 系统级 system-wide"]),
        )
    }

    fn render_actions(owner: &Entity<Self>, cx: &mut App) -> AnyElement {
        let this = owner.read(cx);
        let preferences = this.controller.read(cx).preferences(cx);
        let busy = this.controller.read(cx).busy(cx);
        let disabled =
            busy || preferences.keybindings.is_empty() && !preferences.shortcuts.has_bindings();
        let customized_only = this.customized_only;
        let key_query = this.key_query.clone();
        let key_capturing = this.key_capture.is_some();
        let search = this.search.clone();
        let weak = owner.downgrade();
        let toggle = owner.downgrade();
        let capture = owner.downgrade();
        let actions = h_flex()
            .w_full()
            .flex_wrap()
            .gap_2()
            .child(
                div().flex_1().min_w(rems(12.5)).child(
                    Input::new(&search)
                        .prefix(gpui_kit::component::Icon::new(IconName::Search))
                        .when_some(key_query.as_ref(), |input, key| {
                            input.suffix(Kbd::new(key.clone()))
                        }),
                ),
            )
            .child(
                Button::new("key-search-keystroke")
                    .small()
                    .outline()
                    .flex_shrink_0()
                    .icon(IconName::Keyboard)
                    .selected(key_capturing || key_query.is_some())
                    .label(t(
                        cx,
                        if key_capturing {
                            "settings-key-recording"
                        } else if key_query.is_some() {
                            "settings-key-search-clear"
                        } else {
                            "settings-key-search-keystroke"
                        },
                    ))
                    .on_click(move |_, window, cx| {
                        capture
                            .update(cx, |this, cx| this.toggle_key_search(window, cx))
                            .ok();
                    }),
            );
        let secondary = h_flex()
            .w_full()
            .min_w_0()
            .flex_wrap()
            .justify_between()
            .gap_3()
            .child(
                gpui_kit::component::checkbox::Checkbox::new("key-customized-only")
                    .label(t(cx, "settings-key-customized-only"))
                    .checked(customized_only)
                    .on_click(move |checked, _, cx| {
                        toggle
                            .update(cx, |this, cx| {
                                this.customized_only = *checked;
                                cx.notify();
                            })
                            .ok();
                    }),
            )
            .child(
                Button::new("key-reset-all")
                    .ghost()
                    .small()
                    .flex_shrink_0()
                    .icon(IconName::RotateCcw)
                    .label(t(cx, "settings-key-reset-all-ellipsis"))
                    .disabled(disabled)
                    .debug_selector(|| "key-reset-all".into())
                    .on_click(move |_, window, cx| {
                        let owner = weak.clone();
                        window.open_alert_dialog(cx, move |dialog, _, cx| {
                            let owner = owner.clone();
                            dialog
                                .title(t(cx, "settings-key-reset-all"))
                                .description(t(cx, "settings-key-reset-all-confirm"))
                                .confirm()
                                .cancel_text(t(cx, "action-cancel"))
                                .ok_text(t(cx, "settings-key-reset-all"))
                                .ok_variant(gpui_kit::component::button::ButtonVariant::Danger)
                                .on_ok(move |_, window, cx| {
                                    owner
                                        .update(cx, |this, cx| this.reset_all(window, cx))
                                        .unwrap_or(false)
                                })
                        });
                    }),
            );
        v_flex()
            .gap_2()
            .child(actions)
            .child(secondary)
            .children(
                cx.try_global::<crate::app::shortcuts::ShortcutsRuntime>()
                    .and_then(|rt| rt.error.clone())
                    .map(|error| div().text_color(cx.theme().danger).child(error)),
            )
            .into_any_element()
    }

    fn reset_all(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.controller.read(cx).busy(cx) {
            return false;
        }
        self.cancel(window, cx);
        self.controller.update(cx, |controller, cx| {
            controller.set_preference(PreferenceChange::ResetKeybindings, cx);
        });
        self.sync(window, cx);
        true
    }

    /// Page-level search, keystroke search and the customized filter.
    pub fn matches(&self, index: usize, cx: &App) -> bool {
        if self.editing == Some(index) {
            return true;
        }
        let command = &COMMANDS[index];
        let config = self.controller.read(cx).preferences(cx);
        self.matches_binding(
            command.value(&config.keybindings),
            config.keybindings.contains_key(command.id),
            &[
                t(cx, command.label),
                t(cx, scope_key(command.kind)),
                command.id.to_owned(),
                command.kind.search_terms().to_owned(),
            ],
            cx,
        )
    }

    pub(super) fn matches_binding(
        &self,
        value: &str,
        customized: bool,
        terms: &[String],
        cx: &App,
    ) -> bool {
        if self.customized_only && !customized {
            return false;
        }
        if let Some(key) = &self.key_query {
            let first = value
                .split_whitespace()
                .next()
                .and_then(|text| Keystroke::parse_with_os(text, cx.platform_info().os).ok());
            if first.as_ref() != Some(key) {
                return false;
            }
        }
        let query = self.search.read(cx).value().trim().to_lowercase();
        query.is_empty()
            || terms
                .iter()
                .any(|text| text.to_lowercase().contains(&query))
    }

    pub fn filtering(&self, cx: &App) -> bool {
        self.customized_only
            || self.key_query.is_some()
            || !self.search.read(cx).value().trim().is_empty()
    }

    pub fn sessions_open(&self) -> bool {
        self.sessions_open
    }

    fn toggle_key_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.key_capture.take().is_some() || self.key_query.take().is_some() {
            cx.notify();
            return;
        }
        self.cancel(window, cx);
        let listener = cx.listener(|this, event: &KeystrokeEvent, _, cx| {
            cx.stop_propagation();
            if event.keystroke.key != "escape" {
                this.key_query = Some(event.keystroke.clone());
            }
            this.key_capture = None;
            cx.notify();
        });
        self.key_capture = Some(cx.intercept_keystrokes(listener));
        cx.notify();
    }

    /// One row per command; the scope is the row description.
    pub fn item(owner: &Entity<Self>, index: usize, cx: &App) -> SettingsRow {
        let command = &COMMANDS[index];
        let owner = owner.downgrade();
        SettingsRow::new(
            command.id,
            t(cx, command.label),
            control(move |options, window, cx| {
                owner
                    .update(cx, |this, cx| {
                        this.render_binding(index, options, window, cx)
                    })
                    .unwrap_or_else(|_| div().into_any_element())
            }),
        )
        .framed(false)
        .description(t(cx, scope_key(command.kind)))
        .keywords([command.id, "快捷键 keys keyboard shortcut"])
    }

    /// Disclosure row for the nine temporary conversation shortcuts.
    pub fn sessions_item(owner: &Entity<Self>, cx: &App) -> SettingsRow {
        let owner = owner.downgrade();
        SettingsRow::new(
            "settings-key-sessions",
            t(cx, "settings-key-sessions"),
            control(move |_, _, cx| {
                owner
                    .update(cx, |this, cx| this.render_sessions(cx))
                    .unwrap_or_else(|_| div().into_any_element())
            }),
        )
        .framed(false)
        .description(t(cx, "settings-key-scope-temporary"))
        .keywords(["temporary session switch 临时会话 切换 1 9"])
    }

    fn render_sessions(&self, cx: &mut Context<Self>) -> AnyElement {
        let config = self.controller.read(cx).preferences(cx);
        let sessions: Vec<_> = COMMANDS
            .iter()
            .filter(|command| matches!(command.kind, Kind::TemporarySession(_)))
            .collect();
        let first = sessions
            .first()
            .and_then(|c| keycaps(c.value(&config.keybindings), cx));
        let last = sessions
            .last()
            .and_then(|c| keycaps(c.value(&config.keybindings), cx));
        let open = self.sessions_open;
        h_flex()
            .gap_2()
            .items_center()
            .children(first)
            .child(
                div()
                    .text_sm()
                    .text_color(cx.theme().muted_foreground)
                    .child("…"),
            )
            .children(last)
            .child(
                Button::new("key-sessions-toggle")
                    .ghost()
                    .small()
                    .icon(if open {
                        IconName::ChevronUp
                    } else {
                        IconName::ChevronDown
                    })
                    .label(t(
                        cx,
                        if open {
                            "settings-key-sessions-collapse"
                        } else {
                            "settings-key-sessions-expand"
                        },
                    ))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.sessions_open = !this.sessions_open;
                        cx.notify();
                    })),
            )
            .into_any_element()
    }

    pub fn new(
        controller: Entity<ConfigController>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let config = controller.read(cx).preferences(cx);
        let drafts = COMMANDS
            .iter()
            .map(|command| SharedString::from(command.value(&config.keybindings).to_owned()))
            .collect();
        let focus: Vec<_> = COMMANDS
            .iter()
            .map(|_| cx.focus_handle().tab_stop(true))
            .collect();
        let regions: Vec<_> = COMMANDS.iter().map(|_| cx.focus_handle()).collect();
        let search =
            cx.new(|cx| InputState::new(window, cx).placeholder(t(cx, "settings-key-search")));
        let mut subscriptions = vec![cx.subscribe(&search, |_, _, _: &InputEvent, cx| cx.notify())];
        for (index, focus) in focus.iter().enumerate() {
            subscriptions.push(cx.on_focus_in(focus, window, |_, _, cx| {
                cx.notify();
            }));
            subscriptions.push(cx.on_focus_out(focus, window, move |this, _, _, cx| {
                if this.editing == Some(index) {
                    this.capture = None;
                    cx.notify();
                }
            }));
        }
        for region in &regions {
            subscriptions.push(cx.on_focus_in(region, window, |_, _, cx| cx.notify()));
            subscriptions.push(cx.on_focus_out(region, window, |_, _, _, cx| cx.notify()));
        }
        let configuration = controller.read(cx).configuration();
        subscriptions.push(
            configuration.observe_in(cx, window, |this, _, window, cx| this.sync(window, cx)),
        );
        subscriptions.push(cx.observe_global_in::<gupi_settings::i18n::I18n>(
            window,
            |this, window, cx| {
                let placeholder = t(cx, "settings-key-search");
                this.search.update(cx, |input, cx| {
                    input.set_placeholder(placeholder, window, cx)
                });
                cx.notify();
            },
        ));
        Self {
            controller,
            drafts,
            focus,
            regions,
            editing: None,
            error: None,
            capture: None,
            search,
            customized_only: false,
            key_query: None,
            key_capture: None,
            sessions_open: false,
            _subscriptions: subscriptions,
        }
    }

    fn saved(&self, index: usize, cx: &App) -> String {
        let config = self.controller.read(cx).preferences(cx);
        COMMANDS[index].value(&config.keybindings).to_owned()
    }

    fn set_draft(&mut self, index: usize, value: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.drafts[index] = value.into();
        if self.editing == Some(index) {
            self.error = None;
        }
        cx.notify();
    }

    fn sync(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        if self.controller.read(cx).busy(cx) {
            return;
        }
        for index in 0..COMMANDS.len() {
            if self.editing != Some(index) {
                let value = self.saved(index, cx);
                if self.drafts[index].as_ref() != value {
                    self.drafts[index] = value.into();
                }
            }
        }
        cx.notify();
    }

    fn activate(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.editing != Some(index) {
            self.cancel(window, cx);
            self.editing = Some(index);
        }
    }

    fn cancel(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        self.capture = None;
        self.error = None;
        if let Some(index) = self.editing.take() {
            self.drafts[index] = self.saved(index, cx).into();
        }
        cx.notify();
    }

    /// Clears the editing draft; confirmation keeps the existing write boundary.
    fn clear(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.controller.read(cx).busy(cx) {
            return;
        }
        self.activate(index, window, cx);
        self.capture = None;
        self.set_draft(index, "", cx);
        self.focus[index].focus(window, cx);
    }

    fn save(
        &mut self,
        index: usize,
        value: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.controller.read(cx).busy(cx) || self.capture.is_some() {
            return false;
        }
        self.activate(index, window, cx);
        let command = &COMMANDS[index];
        let config = self.controller.read(cx).preferences(cx);
        let text = value.as_deref().unwrap_or(command.default);
        match keybindings::validate(command.id, text, &config.keybindings, cx) {
            Ok(()) => {
                self.editing = None;
                self.error = None;
                self.controller.update(cx, |owner, cx| {
                    owner.set_preference(PreferenceChange::Keybinding(command.id.into(), value), cx)
                });
                self.sync(window, cx);
                true
            }
            Err(error) => {
                let conflict = Keystroke::parse_with_os(text, cx.platform_info().os)
                    .ok()
                    .and_then(|key| {
                        let other = keybindings::conflicting_command(
                            command.id,
                            &key,
                            &config.keybindings,
                            cx,
                        )?;
                        COMMANDS.iter().position(|c| c.id == other.id)
                    });
                let message = if let Some(other) = conflict {
                    let mut args = fluent_bundle::FluentArgs::new();
                    args.set("command", t(cx, COMMANDS[other].label));
                    args.set("scope", t(cx, scope_key(COMMANDS[other].kind)));
                    gupi_settings::i18n::t_with_args(cx, "settings-key-used-by", &args)
                } else {
                    format!("{}: {}", t(cx, "settings-key-conflict"), t(cx, &error))
                };
                self.error = Some(KeyError { message, conflict });
                cx.notify();
                false
            }
        }
    }

    fn confirm(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.capture.is_some() || self.controller.read(cx).busy(cx) {
            return false;
        }
        let value = self.drafts[index].trim().to_owned();
        if value == self.saved(index, cx) {
            self.cancel(window, cx);
            return true;
        }
        self.save(index, Some(value), window, cx)
    }

    /// Leaves the current draft and shows the command that holds the key.
    fn show_conflict(&mut self, other: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.cancel(window, cx);
        self.customized_only = false;
        self.key_query = None;
        let label = t(cx, COMMANDS[other].label);
        self.search
            .update(cx, |input, cx| input.set_value(label, window, cx));
        if matches!(COMMANDS[other].kind, Kind::TemporarySession(_)) {
            self.sessions_open = true;
        }
        self.activate(other, window, cx);
        self.focus[other].focus(window, cx);
        cx.notify();
    }

    fn start_recording(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.controller.read(cx).busy(cx) {
            return;
        }
        self.activate(index, window, cx);
        self.focus[index].focus(window, cx);
        self.error = None;
        let listener = cx.listener(move |this, event: &KeystrokeEvent, window, cx| {
            if !this.focus[index].is_focused(window) || this.controller.read(cx).busy(cx) {
                this.capture = None;
                cx.notify();
                return;
            }
            cx.stop_propagation();
            // Escape ends recording without becoming the binding.
            if event.keystroke.key != "escape" {
                this.set_draft(index, event.keystroke.unparse(cx.platform_info().os), cx);
            }
            this.capture = None;
            cx.notify();
        });
        self.capture = Some(cx.intercept_keystrokes(listener));
        cx.notify();
    }

    fn render_binding(
        &self,
        index: usize,
        options: &PageLayout,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let command = &COMMANDS[index];
        let config = self.controller.read(cx).preferences(cx);
        let busy = self.controller.read(cx).busy(cx);
        let editing = self.editing == Some(index);
        let recording = editing && self.capture.is_some();
        let value = self.drafts[index].clone();
        let dirty = value.as_ref() != command.value(&config.keybindings);
        let customized = config.keybindings.contains_key(command.id);
        let area = key_area(
            ("key-area", index),
            &self.focus[index],
            &value,
            &t(cx, command.label),
            recording,
            cx,
        )
        .debug_selector(move || format!("key-record-{}", command.id))
        .disabled(busy)
        .on_click(cx.listener(move |this, event, window, cx| {
            if this.capture.is_some() {
                return;
            }
            if matches!(event, ClickEvent::Keyboard(event) if event.button == KeyboardButton::Enter)
                && this.drafts[index].as_ref() != this.saved(index, cx)
            {
                this.confirm(index, window, cx);
            } else {
                this.start_recording(index, window, cx);
            }
        }))
        .on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
            if event.keystroke.key == "escape"
                && this.capture.is_none()
                && this.editing == Some(index)
            {
                this.cancel(window, cx);
                cx.stop_propagation();
            }
        }));
        let group: SharedString = format!("key-region-{}", command.id).into();
        let clear = Button::new(("key-clear", index))
            .small()
            .ghost()
            .icon(IconName::X)
            .tooltip(format!(
                "{}: {}",
                t(cx, "settings-key-clear"),
                t(cx, command.label)
            ))
            .accessibility_label(format!(
                "{}: {}",
                t(cx, "settings-key-clear"),
                t(cx, command.label)
            ))
            .disabled(busy || value.is_empty())
            .debug_selector(move || format!("key-clear-{}", command.id))
            .on_click(cx.listener(move |this, _, window, cx| this.clear(index, window, cx)));
        let area = binding_capsule(
            ("key-region", index),
            group,
            &self.regions[index],
            area,
            (!value.is_empty() && !recording).then_some(clear),
            window,
            cx,
        );
        let row = h_flex()
            .min_w_0()
            .max_w_full()
            .flex_wrap()
            .gap_2()
            .items_center()
            .justify_start()
            .when(customized && !dirty, |row| {
                row.child(
                    Tag::secondary()
                        .small()
                        .outline()
                        .child(t(cx, "settings-key-customized")),
                )
            })
            .when(editing && dirty && !recording, |row| {
                row.child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(t(cx, "settings-key-unsaved")),
                )
            })
            .child(area)
            .when(editing, |row| {
                row.child(
                    Button::new(("key-cancel", index))
                        .small()
                        .ghost()
                        .icon(IconName::X)
                        .label(t(cx, "action-cancel"))
                        .disabled(busy)
                        .debug_selector(move || format!("key-cancel-{}", command.id))
                        .on_click(cx.listener(|this, _, window, cx| this.cancel(window, cx))),
                )
                .child(
                    Button::new(("key-confirm", index))
                        .primary()
                        .small()
                        .icon(IconName::Check)
                        .label(t(cx, "settings-key-confirm"))
                        .disabled(busy || recording || !dirty)
                        .debug_selector(move || format!("key-confirm-{}", command.id))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.confirm(index, window, cx);
                        })),
                )
            })
            .when(
                command.value(&config.keybindings) != command.default && !dirty && !recording,
                |row| {
                    row.child(
                        Button::new(("key-reset", index))
                            .small()
                            .ghost()
                            .icon(IconName::RotateCcw)
                            .tooltip(format!(
                                "{}: {}",
                                t(cx, "settings-key-reset"),
                                t(cx, command.label)
                            ))
                            .accessibility_label(format!(
                                "{}: {}",
                                t(cx, "settings-key-reset"),
                                t(cx, command.label)
                            ))
                            .disabled(busy)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.save(index, None, window, cx);
                            })),
                    )
                },
            );
        v_flex()
            .id(("key-field", index))
            .debug_selector(move || format!("key-binding-{}", command.id))
            .gap_1()
            .items_start()
            .map(|field| {
                if options.layout() == Axis::Horizontal {
                    field.max_w(rems(28.75)).min_w_0()
                } else {
                    field.w_full()
                }
            })
            .child(row)
            .when(editing, |field| {
                field.children(self.error.as_ref().map(|error| {
                    h_flex()
                        .min_w_0()
                        .w_full()
                        .flex_wrap()
                        .gap_2()
                        .items_center()
                        .child(
                            div()
                                .min_w_0()
                                .flex_1()
                                .whitespace_normal()
                                .text_sm()
                                .text_color(cx.theme().danger)
                                .child(error.message.clone()),
                        )
                        .children(error.conflict.map(|other| {
                            Button::new(("key-show-conflict", index))
                                .xsmall()
                                .outline()
                                .label(t(cx, "settings-key-show-conflict"))
                                .debug_selector(move || format!("key-show-conflict-{}", command.id))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.show_conflict(other, window, cx)
                                }))
                        }))
                }))
            })
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::AppConfig;
    use super::AppLanguage;
    use super::COMMANDS;
    use super::ConfigController;
    use super::KeysView;
    use super::PreferenceChange;
    use crate::features::settings::composition::{PageLayout, SettingsSection};
    use crate::features::settings::global_keys::GlobalKeys;
    use gpui_form::Form;
    use gpui_kit::App;
    use gpui_kit::AppContext;
    use gpui_kit::Context;
    use gpui_kit::Entity;
    use gpui_kit::InteractiveElement;
    use gpui_kit::IntoElement;
    use gpui_kit::KeyBinding;
    use gpui_kit::Keystroke;
    use gpui_kit::Modifiers;
    use gpui_kit::ParentElement;
    use gpui_kit::Render;
    use gpui_kit::Styled;

    use gpui_kit::TestAppContext;
    use gpui_kit::VisualTestContext;
    use gpui_kit::Window;
    use gpui_kit::component::Root;
    use gpui_kit::component::WindowExt;
    use gpui_kit::div;
    use gpui_kit::px;

    use gupi_settings::config::ConfigContents;
    use gupi_settings::config::ConfigData;
    use std::cell::Cell;
    use std::rc::Rc;

    use super::{key_area, t};
    use gpui_kit::{FocusHandle, Role};
    struct RecordingFixture {
        focus: FocusHandle,
    }
    impl Render for RecordingFixture {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            key_area(
                "recording-fixture",
                &self.focus,
                "ctrl-k",
                "Fixture command",
                true,
                cx,
            )
        }
    }
    #[gpui_kit::test]
    fn recording_accessibility_keeps_command_binding_and_recording_state(cx: &mut TestAppContext) {
        use gpui_kit::test::TestWindowExt as _;
        cx.update(|cx| {
            gpui_kit::init(cx);
            gupi_settings::i18n::apply(AppLanguage::English, cx);
        });
        let (_, visual) = cx.add_window_view(|window, cx| {
            let host = cx.new(|cx| RecordingFixture {
                focus: cx.focus_handle(),
            });
            Root::new(host, window, cx)
        });
        visual.update(|window, cx| {
            window.render_frame(cx);
            let item = window.find("recording-fixture");
            assert_eq!(item.role(), Some(Role::Button));
            let label = item.label().unwrap();
            assert!(label.contains("Fixture command") && label.contains("ctrl-k"));
            assert!(label.contains(&t(cx, "settings-key-recording")));
        });
    }

    gpui_kit::actions!(keys_test, [UnrelatedAction]);

    fn command_index(id: &str) -> usize {
        COMMANDS
            .iter()
            .position(|command| command.id == id)
            .unwrap()
    }

    struct Fixture {
        keys: Entity<KeysView>,
        _form: Entity<Form<AppConfig>>,
        dispatched: Rc<Cell<bool>>,
    }
    impl Render for Fixture {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let keys = self.keys.clone();
            div()
                .id("keys-fixture-root")
                .size_full()
                .on_action(cx.listener(|this, _: &UnrelatedAction, _, _| this.dispatched.set(true)))
                .child(
                    crate::features::settings::composition::SettingsPage::new("快捷键")
                        .group(KeysView::actions(&keys))
                        .group(SettingsSection::new().title("应用").items(
                            ["palette", "quick_open"].into_iter().filter_map(|id| {
                                let index = command_index(id);
                                self.keys
                                    .read(cx)
                                    .matches(index, cx)
                                    .then(|| KeysView::item(&self.keys, index, cx))
                            }),
                        ))
                        .content(
                            String::new(),
                            PageLayout::new(window.viewport_size().width, window.rem_size()),
                        ),
                )
        }
    }
    fn setup(
        cx: &mut TestAppContext,
    ) -> (Entity<KeysView>, Rc<Cell<bool>>, &mut VisualTestContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::app::init_capability_hosts(cx);
            app_theme::init(cx);
            gupi_settings::theme::init(cx);
            gupi_settings::i18n::apply(AppLanguage::Chinese, cx);
            cx.bind_keys([KeyBinding::new("ctrl-alt-9", UnrelatedAction, None)]);
        });
        let mut keys = None;
        let dispatched = Rc::new(Cell::new(false));
        let flag = dispatched.clone();
        let (_, cx) = cx.add_window_view(|window, cx| {
            let form = cx.new(|_| Form::new(AppConfig::default()));
            let controller = cx.new(|cx| ConfigController::new(&form, cx));
            // Use the onboarding form as an in-memory preference store. No user files are written.
            controller.update(cx, |owner, cx| {
                owner.settle_for_test(
                    {
                        let mut record = ConfigData::new(
                            "/tmp/keys-fixture/config.toml".into(),
                            ConfigContents::Missing,
                        );
                        record.backup = None;
                        record
                    },
                    cx,
                )
            });
            let owner = cx.new(|cx| KeysView::new(controller, window, cx));
            keys = Some(owner.clone());
            let fixture = cx.new(|_| Fixture {
                keys: owner,
                _form: form,
                dispatched: flag,
            });
            Root::new(fixture, window, cx)
        });
        cx.simulate_resize(gpui_kit::size(px(1000.), px(640.)));
        cx.update(|window, _| window.activate_window());
        cx.run_until_parked();
        cx.update(|window, cx| window.draw(cx).clear(cx));
        (keys.unwrap(), dispatched, cx)
    }
    fn click(cx: &mut VisualTestContext, selector: &'static str) {
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let bounds = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("missing {selector}"));
        cx.simulate_click(bounds.center(), Modifiers::default());
        cx.update(|window, cx| window.draw(cx).clear(cx));
    }

    fn draft(cx: &mut VisualTestContext, keys: &Entity<KeysView>, index: usize) -> String {
        cx.update(|_, cx| keys.read(cx).drafts[index].to_string())
    }

    fn record(cx: &mut VisualTestContext, keys: &Entity<KeysView>, index: usize, value: &str) {
        cx.update(|window, cx| {
            keys.update(cx, |keys, cx| keys.start_recording(index, window, cx));
        });
        cx.simulate_keystrokes(value);
    }

    #[gpui_kit::test]
    fn reset_all_requires_confirmation_and_restores_every_input(cx: &mut TestAppContext) {
        use gpui_kit::test::{TestEventExt as _, TestWindowExt as _};

        let (keys, _, cx) = setup(cx);
        click(cx, "key-reset-all");
        cx.update(|window, cx| assert!(!window.has_active_dialog(cx)));
        cx.update(|window, cx| {
            keys.update(cx, |this, cx| {
                assert!(this.save(
                    command_index("palette"),
                    Some("ctrl-alt-7".into()),
                    window,
                    cx
                ));
                assert!(this.save(command_index("quick_open"), Some(String::new()), window, cx));
            });
        });
        record(cx, &keys, command_index("palette"), "ctrl-alt-8");
        click(cx, "key-reset-all");
        cx.update(|window, cx| {
            assert!(window.has_active_dialog(cx));
            assert_eq!(
                keys.read(cx)
                    .controller
                    .read(cx)
                    .preferences(cx)
                    .keybindings
                    .len(),
                2
            );
        });
        cx.simulate_keystrokes("escape");
        cx.update(|window, cx| {
            assert!(!window.has_active_dialog(cx));
            assert_eq!(
                keys.read(cx)
                    .controller
                    .read(cx)
                    .preferences(cx)
                    .keybindings
                    .len(),
                2
            );
        });
        assert_eq!(draft(cx, &keys, command_index("palette")), "ctrl-alt-8");
        click(cx, "key-reset-all");
        cx.run_until_parked();
        cx.update(|window, cx| {
            window.render_frame(cx);
            assert_eq!(window.find("cancel").focused(), Some(true));
            window.key_down("enter", false, cx);
            window.key_up("enter", cx);
        });
        cx.run_until_parked();
        cx.update(|window, cx| {
            assert!(!window.has_active_dialog(cx));
            assert_eq!(
                keys.read(cx)
                    .controller
                    .read(cx)
                    .preferences(cx)
                    .keybindings
                    .len(),
                2
            );
        });
        assert_eq!(draft(cx, &keys, command_index("palette")), "ctrl-alt-8");

        click(cx, "key-reset-all");
        cx.run_until_parked();
        cx.update(|window, cx| {
            window.press("tab", cx);
            assert_eq!(window.find("ok").focused(), Some(true));
            window.key_down("enter", false, cx);
            window.key_up("enter", cx);
        });
        cx.run_until_parked();
        cx.update(|window, cx| {
            assert!(!window.has_active_dialog(cx));
            let keys = keys.read(cx);
            assert!(
                keys.controller
                    .read(cx)
                    .preferences(cx)
                    .keybindings
                    .is_empty()
            );
            for (draft, command) in keys.drafts.iter().zip(super::COMMANDS) {
                assert_eq!(draft.as_ref(), command.default);
            }
        });
        click(cx, "key-reset-all");
        cx.update(|window, cx| assert!(!window.has_active_dialog(cx)));
    }

    #[gpui_kit::test]
    fn shortcut_controls_record_on_first_enter_and_clear_without_recording(
        cx: &mut TestAppContext,
    ) {
        use gpui_kit::test::TestWindowExt as _;
        let (keys, _, cx) = setup(cx);
        let index = command_index("palette");
        cx.update(|window, cx| {
            window.render_frame(cx);
            assert!(!window.find(("key-clear", index)).visible());
            window.hover(("key-area", index), cx);
            assert!(window.find(("key-clear", index)).visible());
            window.hover(("key-clear", index), cx);
            assert!(window.find(("key-clear", index)).visible());
        });
        click(cx, "key-clear-palette");
        assert!(draft(cx, &keys, index).is_empty());
        cx.update(|window, cx| {
            let view = keys.read(cx);
            assert!(view.capture.is_none());
            assert!(view.focus[index].is_focused(window));
            assert_eq!(view.saved(index, cx), "secondary-shift-p");
        });
        // Clearing returns to the recording surface without activating it.
        let stroke = gpui_kit::Keystroke::parse("space").unwrap();
        cx.simulate_event(gpui_kit::KeyDownEvent {
            keystroke: stroke.clone(),
            is_held: false,
            prefer_character_input: false,
        });
        cx.simulate_event(gpui_kit::KeyUpEvent { keystroke: stroke });
        cx.update(|_, cx| assert!(keys.read(cx).capture.is_some()));
        cx.simulate_keystrokes("escape");
        cx.update(|_, cx| assert!(keys.read(cx).capture.is_none()));
        click(cx, "key-cancel-palette");
        assert_eq!(draft(cx, &keys, index), "secondary-shift-p");
        cx.update(|window, cx| {
            let focus = keys.read(cx).focus[index].clone();
            focus.focus(window, cx);
        });
        let stroke = gpui_kit::Keystroke::parse("enter").unwrap();
        cx.simulate_event(gpui_kit::KeyDownEvent {
            keystroke: stroke.clone(),
            is_held: false,
            prefer_character_input: false,
        });
        cx.simulate_event(gpui_kit::KeyUpEvent { keystroke: stroke });
        cx.update(|_, cx| assert!(keys.read(cx).capture.is_some()));
        click(cx, "key-cancel-palette");
        cx.update(|_, cx| assert!(keys.read(cx).capture.is_none()));
        click(cx, "key-record-palette");
        cx.update(|_, cx| assert!(keys.read(cx).capture.is_some()));
        cx.simulate_keystrokes("ctrl-alt-7");
        let stroke = gpui_kit::Keystroke::parse("enter").unwrap();
        cx.simulate_event(gpui_kit::KeyDownEvent {
            keystroke: stroke.clone(),
            is_held: false,
            prefer_character_input: false,
        });
        cx.simulate_event(gpui_kit::KeyUpEvent { keystroke: stroke });
        cx.update(|_, cx| {
            let view = keys.read(cx);
            assert!(view.capture.is_none());
            assert_eq!(view.saved(index, cx), "ctrl-alt-7");
        });
    }

    #[gpui_kit::test]
    fn clearing_only_changes_the_draft_until_saved(cx: &mut TestAppContext) {
        let (keys, _, cx) = setup(cx);
        let palette = command_index("palette");
        cx.update(|window, cx| {
            let focus = keys.read(cx).focus[palette].clone();
            focus.focus(window, cx)
        });
        cx.simulate_keystrokes("enter");
        cx.update(|_, cx| {
            assert!(
                keys.read(cx)
                    .controller
                    .read(cx)
                    .preferences(cx)
                    .keybindings
                    .is_empty()
            );
        });
        cx.update(|window, cx| keys.update(cx, |this, cx| this.clear(palette, window, cx)));
        cx.update(|window, cx| {
            assert!(!window.has_active_dialog(cx));
            assert!(
                keys.read(cx)
                    .controller
                    .read(cx)
                    .preferences(cx)
                    .keybindings
                    .is_empty()
            );
        });
        assert!(draft(cx, &keys, palette).is_empty());
        click(cx, "key-cancel-palette");
        assert_eq!(draft(cx, &keys, palette), "secondary-shift-p");
        cx.update(|window, cx| keys.update(cx, |this, cx| this.clear(palette, window, cx)));
        click(cx, "key-confirm-palette");
        cx.update(|_, cx| {
            assert_eq!(
                keys.read(cx)
                    .controller
                    .read(cx)
                    .preferences(cx)
                    .keybindings
                    .get("palette")
                    .map(String::as_str),
                Some("")
            );
        });
        // Restore default saves immediately, as before.
        cx.update(|window, cx| {
            keys.update(cx, |this, cx| assert!(this.save(palette, None, window, cx)))
        });
        cx.update(|_, cx| {
            assert!(
                keys.read(cx)
                    .controller
                    .read(cx)
                    .preferences(cx)
                    .keybindings
                    .is_empty()
            );
        });
        assert_eq!(draft(cx, &keys, palette), "secondary-shift-p");
        record(cx, &keys, palette, "secondary-p");
        click(cx, "key-confirm-palette");
        cx.update(|_, cx| {
            let keys = keys.read(cx);
            let error = keys
                .error
                .as_ref()
                .expect("conflicting shortcut stays in the item");
            assert_eq!(
                error.conflict,
                Some(command_index("quick_open")),
                "{}",
                error.message
            );
            assert!(
                keys.controller
                    .read(cx)
                    .preferences(cx)
                    .keybindings
                    .is_empty()
            );
        });
        click(cx, "key-show-conflict-palette");
        cx.update(|window, cx| {
            let keys = keys.read(cx);
            assert_eq!(keys.editing, Some(command_index("quick_open")));
            assert!(keys.focus[command_index("quick_open")].is_focused(window));
            assert_eq!(keys.drafts[palette].as_ref(), "secondary-shift-p");
        });
        record(cx, &keys, palette, "ctrl-alt-7");
        click(cx, "key-confirm-palette");
        cx.update(|_, cx| {
            assert_eq!(
                keys.read(cx)
                    .controller
                    .read(cx)
                    .preferences(cx)
                    .keybindings
                    .get("palette")
                    .map(String::as_str),
                Some("ctrl-alt-7")
            );
        });
    }

    #[gpui_kit::test]
    fn shortcut_field_rejects_typing_pasting_and_a_second_stroke(cx: &mut TestAppContext) {
        let (keys, _, cx) = setup(cx);
        let index = command_index("palette");
        cx.update(|window, cx| {
            let focus = keys.read(cx).focus[index].clone();
            focus.focus(window, cx)
        });
        cx.simulate_input("ctrl-alt-x y");
        cx.update(|_, cx| {
            cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string("ctrl-alt-x y".into()))
        });
        cx.simulate_keystrokes(if cfg!(target_os = "macos") {
            "cmd-a cmd-v backspace"
        } else {
            "ctrl-a ctrl-v backspace"
        });
        assert_eq!(draft(cx, &keys, index), "secondary-shift-p");
        record(cx, &keys, index, "ctrl-alt-7");
        cx.simulate_keystrokes("y");
        assert_eq!(draft(cx, &keys, index), "ctrl-alt-7");
        click(cx, "key-confirm-palette");
        cx.update(|_, cx| {
            assert_eq!(
                keys.read(cx)
                    .controller
                    .read(cx)
                    .preferences(cx)
                    .keybindings["palette"],
                "ctrl-alt-7"
            )
        });
    }

    #[gpui_kit::test]
    fn inline_recording_intercepts_keys_and_releases_on_focus_change(cx: &mut TestAppContext) {
        let (keys, dispatched, cx) = setup(cx);
        click(cx, "key-record-palette");
        cx.simulate_keystrokes("ctrl-alt-9");
        assert!(
            !dispatched.get(),
            "recording must not execute application shortcuts"
        );
        cx.update(|window, cx| {
            assert!(!window.has_active_dialog(cx));
            let keys = keys.read(cx);
            assert!(keys.capture.is_none());
            assert_eq!(keys.drafts[command_index("palette")].as_ref(), "ctrl-alt-9");
            assert!(
                keys.controller
                    .read(cx)
                    .preferences(cx)
                    .keybindings
                    .is_empty()
            );
        });
        click(cx, "key-record-palette");
        cx.simulate_keystrokes("escape");
        cx.update(|_, cx| assert!(keys.read(cx).capture.is_none()));
        assert_eq!(draft(cx, &keys, command_index("palette")), "ctrl-alt-9");
        cx.simulate_keystrokes("escape");
        assert_eq!(
            draft(cx, &keys, command_index("palette")),
            "secondary-shift-p"
        );
        click(cx, "key-record-palette");
        // Moving focus to another field must release the recorder before the next keystroke.
        cx.update(|window, cx| {
            let focus = keys.read(cx).focus[command_index("quick_open")].clone();
            focus.focus(window, cx)
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.run_until_parked();
        cx.update(|window, cx| {
            let keys = keys.read(cx);
            assert!(
                keys.capture.is_none(),
                "editing={:?}, first={}, second={}",
                keys.editing,
                keys.focus[command_index("palette")].is_focused(window),
                keys.focus[command_index("quick_open")].is_focused(window)
            );
        });
    }

    #[gpui_kit::test]
    fn system_shortcuts_follow_page_search_and_key_filters(cx: &mut TestAppContext) {
        let (keys, _, cx) = setup(cx);
        cx.update(|window, cx| {
            let controller = keys.read(cx).controller.clone();
            let global = cx.new(|_| GlobalKeys::new(controller.clone()));
            let mut config = gupi_settings::shortcuts::Shortcuts::default();
            config.launcher = "ctrl-alt-l".into();
            let mut task = gupi_settings::shortcuts::ShortcutTask::default();
            task.id = "summarize".into();
            task.name = "Summarize clipboard".into();
            task.binding = "ctrl-alt-s".into();
            task.template = "summary.md".into();
            config.tasks.push(task);
            controller.update(cx, |owner, cx| {
                owner.set_preference(PreferenceChange::Shortcuts(config), cx)
            });
            keys.update(cx, |this, cx| {
                let visible =
                    |this: &KeysView, cx: &App| !GlobalKeys::groups(&global, this, cx).is_empty();
                this.search
                    .update(cx, |input, cx| input.set_value("unrelated", window, cx));
                assert!(!visible(this, cx));
                this.search
                    .update(cx, |input, cx| input.set_value("SUMMARIZE", window, cx));
                assert!(visible(this, cx));
                this.key_query = Keystroke::parse_with_os("ctrl-alt-l", cx.platform_info().os).ok();
                assert!(!visible(this, cx));
                this.key_query = Keystroke::parse_with_os("ctrl-alt-s", cx.platform_info().os).ok();
                assert!(visible(this, cx));
                this.customized_only = true;
                assert!(visible(this, cx));
                this.search
                    .update(cx, |input, cx| input.set_value("launcher", window, cx));
                assert!(!visible(this, cx));
                this.key_query = Keystroke::parse_with_os("ctrl-alt-l", cx.platform_info().os).ok();
                assert!(visible(this, cx));
                this.search
                    .update(cx, |input, cx| input.set_value("", window, cx));
                this.key_query = Keystroke::parse_with_os("ctrl-alt-z", cx.platform_info().os).ok();
                assert!(!visible(this, cx));
            });
        });
    }

    #[gpui_kit::test]
    fn page_filters_customized_and_keystroke_matches(cx: &mut TestAppContext) {
        let (keys, _, cx) = setup(cx);
        let palette = command_index("palette");
        let quick_open = command_index("quick_open");
        cx.update(|window, cx| {
            keys.update(cx, |this, cx| {
                assert!(this.save(palette, Some("ctrl-alt-7".into()), window, cx));
                this.customized_only = true;
                assert!(this.matches(palette, cx));
                assert!(!this.matches(quick_open, cx));
                this.customized_only = false;
                this.key_query =
                    gpui_kit::Keystroke::parse_with_os("secondary-p", cx.platform_info().os).ok();
                assert!(this.matches(quick_open, cx));
                assert!(!this.matches(palette, cx));
                assert!(this.filtering(cx));
            })
        });
    }
}
