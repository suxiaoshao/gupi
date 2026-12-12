mod auth;
mod composition;
mod config_files;
mod global_keys;
mod keys;
mod layout;
mod onboarding;
mod pi_config;
mod preferences;
mod resources;
#[cfg(test)]
mod tests;
mod theme_grid;

use gpui_form::ControlBinding;
use gpui_form::ControlProjection;
use gpui_form::Form;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::Disableable;
use gpui_kit::component::Sizable as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::button::ButtonVariants;
use gpui_kit::component::combobox::ComboboxState;
use gpui_kit::component::h_flex;
use gpui_kit::component::input::Input;
use gpui_kit::component::input::InputEvent;
use gpui_kit::component::input::InputState;
use gpui_kit::component::searchable_list::SearchableVec;
use gpui_kit::component::select::{Select, SelectEvent, SelectState};
use gpui_kit::component::v_flex;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use gupi_pi_runtime::PiProbeController;
use gupi_settings::assets::IconName;
use gupi_settings::config::AppConfig;
use gupi_settings::config::AppLanguage;
use gupi_settings::config::ConfigController;
use gupi_settings::config::ConfigRepair;
use gupi_settings::config::PiSettings;
use gupi_settings::config::PreferenceChange;
use gupi_settings::config::ThemeMode;
use gupi_settings::i18n::t;
use preferences::LanguageItem;
use preferences::language_items;

#[derive(Clone, Copy)]
enum CredentialPage {
    Models,
    Auth,
}

pub(crate) struct SettingsView {
    focus_handle: FocusHandle,
    pub form: Entity<Form<AppConfig>>,
    controller: Entity<ConfigController>,
    input: Entity<InputState>,
    pi_input: Entity<InputState>,
    _binding: ControlBinding,
    _pi_binding: ControlBinding,
    _subscriptions: Vec<Subscription>,
    error: Option<String>,
    confirmation: Option<ConfigRepair>,
    draft_pi: Entity<PiProbeController>,
    applied_pi: Entity<PiProbeController>,
    resources: Entity<resources::ResourcesView>,
    keys: Entity<keys::KeysView>,
    global_keys: Entity<global_keys::GlobalKeys>,
    step: usize,
    startup_appearance_open: bool,
    transition: Option<onboarding::PageTransition>,
    transition_serial: u64,
    page_scroll: [ScrollHandle; 4],
    navigation: layout::PageId,
    search: Entity<InputState>,
    query: String,
    settings_scroll: ScrollHandle,
    settings_nav_scroll: ScrollHandle,
    settings_split: Entity<gpui_kit::component::resizable::ResizableState>,
    domain: layout::Domain,
    pi_config: Entity<pi_config::PiConfig>,
    auth: Entity<auth::AuthPage>,
    language: Entity<SelectState<SearchableVec<LanguageItem>>>,
    updates: Entity<super::updates::UpdatesView>,
}
impl SettingsView {
    pub fn new(
        form: Entity<Form<AppConfig>>,
        controller: Entity<ConfigController>,
        draft_pi: Entity<PiProbeController>,
        applied_pi: Entity<PiProbeController>,
        focus_handle: FocusHandle,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let resources = cx.new(|cx| {
            resources::ResourcesView::new(controller.clone(), applied_pi.clone(), window, cx)
        });
        let global_keys = cx.new(|_| global_keys::GlobalKeys::new(controller.clone()));
        let keys = cx.new(|cx| keys::KeysView::new(controller.clone(), window, cx));
        let resources_sub = cx.observe(&resources, |_, _, cx| cx.notify());
        let package_sub = cx.subscribe_in(
            &resources,
            window,
            |this, _, event: &resources::Navigate, window, cx| {
                this.open_page(
                    layout::Domain::Pi,
                    match event {
                        resources::Navigate::Package => layout::PACKAGES_PAGE,
                        resources::Navigate::Pi => layout::PI_PAGE,
                    },
                    window,
                    cx,
                )
            },
        );
        let pi_config = cx.new(|cx| pi_config::PiConfig::new(applied_pi.clone(), window, cx));
        resources.update(cx, |resources, cx| {
            resources.follow_scope(pi_config.clone(), window, cx)
        });
        let pi_config_sub = cx.observe(&pi_config, |_, _, cx| cx.notify());
        let keys_sub = cx.observe(&keys, |_, _, cx| cx.notify());
        let applied_sub = cx.observe(&applied_pi, |_, _, cx| cx.notify());
        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("pi")
                .default_value(AppConfig::PI_COMMAND.get(&form, cx).unwrap_or_default())
        });
        let (binding, writer) = AppConfig::PI_COMMAND.bind_control_in(
            &form,
            &input,
            |input, projection, window, cx| {
                if let ControlProjection::Value(value) = projection {
                    input.set_value(value.unwrap_or_default(), window, cx);
                }
            },
            window,
            cx,
        );
        let guard = controller.clone();
        let input_sub = cx.subscribe_in(&input, window, move |_, input, event, window, cx| {
            if guard.read(cx).busy(cx) {
                return;
            }
            if matches!(event, InputEvent::Change) {
                let value = input.read(cx).value().to_string();
                writer.defer_set(
                    if value.trim().is_empty() {
                        None
                    } else {
                        Some(value)
                    },
                    window,
                    cx,
                );
            }
        });
        let selected_language = controller.read(cx).preferences(cx).language;
        let language = cx.new(|cx| {
            let mut control =
                SelectState::new(language_items(cx), None, window, cx).searchable(true);
            control.set_selected_value(&selected_language, window, cx);
            control
        });
        let pi_form = controller.read(cx).pi_form().clone();
        let pi_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("pi")
                .default_value(PiSettings::COMMAND.get(&pi_form, cx).unwrap_or_default())
        });
        let (pi_binding, pi_writer) = PiSettings::COMMAND.bind_control_in(
            &pi_form,
            &pi_input,
            |input, projection, window, cx| {
                if let ControlProjection::Value(value) = projection {
                    input.set_value(value.unwrap_or_default(), window, cx);
                }
            },
            window,
            cx,
        );
        let guard = controller.clone();
        let pi_input_sub =
            cx.subscribe_in(&pi_input, window, move |_, input, event, window, cx| {
                if !guard.read(cx).busy(cx) && matches!(event, InputEvent::Change) {
                    let value = input.read(cx).value().to_string();
                    pi_writer.defer_set(
                        if value.trim().is_empty() {
                            None
                        } else {
                            Some(value)
                        },
                        window,
                        cx,
                    );
                }
            });
        let guard = controller.clone();
        let language_sub = cx.subscribe_in(&language, window, move |_, _, event, _, cx| {
            if !guard.read(cx).busy(cx)
                && let SelectEvent::Confirm(Some(value)) = event
            {
                guard.update(cx, |owner, cx| {
                    owner.set_preference(PreferenceChange::Language(*value), cx)
                });
            }
        });
        let locale_sub =
            cx.observe_global_in::<gupi_settings::i18n::I18n>(window, |this, window, cx| {
                let selected = this.controller.read(cx).preferences(cx).language;
                let items = language_items(cx);
                this.language.update(cx, |control, cx| {
                    control.set_items(items, window, cx);
                    control.set_selected_value(&selected, window, cx);
                });
                let placeholder = t(cx, "settings-search");
                this.search.update(cx, |input, cx| {
                    input.set_placeholder(placeholder, window, cx)
                });
                cx.notify();
            });
        let temporary_sub =
            cx.observe_global::<crate::app::temporary::Temporary>(|_, cx| cx.notify());
        let pi_sub = cx.observe(&draft_pi, |_, _, cx| cx.notify());
        let form_sub = cx.observe_in(&form, window, |this, _, window, cx| {
            this.refresh_language(window, cx)
        });
        let pi_form_sub = cx.observe(&pi_form, |_, _, cx| cx.notify());
        let configuration = controller.read(cx).configuration();
        let config_sub = configuration.observe_in(cx, window, |this, _, window, cx| {
            this.refresh_language(window, cx)
        });
        let controller_sub = cx.observe(&controller, |_, _, cx| cx.notify());
        let auth = cx.new(|_| auth::AuthPage::new(controller.clone()));
        let auth_sub = cx.observe(&auth, |_, _, cx| cx.notify());
        let files = pi_config.read(cx).file_pages.clone();
        let auth_navigation = cx.subscribe_in(
            &auth,
            window,
            |this, _, page: &CredentialPage, window, cx| {
                this.navigate_credentials(*page, window, cx);
            },
        );
        let files_navigation = cx.subscribe_in(
            &files,
            window,
            |this, _, page: &CredentialPage, window, cx| {
                this.navigate_credentials(*page, window, cx);
            },
        );
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(t(cx, "settings-search")));
        let search_sub = cx.subscribe(&search, |this, input, event, cx| {
            if matches!(event, InputEvent::Change) {
                this.search_changed(input.read(cx).value().to_string(), cx);
            }
        });
        let settings_split = cx.new(|_| gpui_kit::component::resizable::ResizableState::default());
        let split_sub = cx.observe(&settings_split, |_, _, cx| cx.notify());
        Self {
            auth,
            updates: cx
                .new(|cx| super::updates::UpdatesView::new(controller.clone(), cx).in_settings()),
            focus_handle,
            form,
            controller,
            input,
            pi_input,
            _binding: binding,
            _pi_binding: pi_binding,
            _subscriptions: vec![
                split_sub,
                search_sub,
                auth_sub,
                auth_navigation,
                files_navigation,
                pi_config_sub,
                temporary_sub,
                resources_sub,
                package_sub,
                keys_sub,
                applied_sub,
                input_sub,
                form_sub,
                config_sub,
                controller_sub,
                language_sub,
                locale_sub,
                pi_sub,
                pi_input_sub,
                pi_form_sub,
            ],
            draft_pi,
            applied_pi,
            resources,
            keys,
            global_keys,
            step: 0,
            startup_appearance_open: false,
            transition: None,
            transition_serial: 0,
            page_scroll: std::array::from_fn(|_| ScrollHandle::new()),
            navigation: layout::PageId::General,
            search,
            query: String::new(),
            settings_scroll: ScrollHandle::new(),
            settings_nav_scroll: ScrollHandle::new(),
            settings_split,
            domain: layout::Domain::Gupi,
            pi_config,
            language,
            error: None,
            confirmation: None,
        }
    }
    fn refresh_language(&self, window: &mut Window, cx: &mut Context<Self>) {
        let selected = self.controller.read(cx).preferences(cx).language;
        self.language.update(cx, |control, cx| {
            control.set_selected_value(&selected, window, cx)
        });
        cx.notify();
    }
    fn pi_command(&self, cx: &App) -> Option<String> {
        let controller = self.controller.read(cx);
        if controller.is_onboarding(cx) {
            AppConfig::PI_COMMAND.get(&self.form, cx)
        } else {
            PiSettings::COMMAND.get(controller.pi_form(), cx)
        }
    }
    fn pi_input(&self, cx: &App) -> &Entity<InputState> {
        if self.controller.read(cx).is_onboarding(cx) {
            &self.input
        } else {
            &self.pi_input
        }
    }
    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let result = self.controller.update(cx, |owner, cx| {
            if owner.is_onboarding(cx) {
                owner.submit_draft(cx)
            } else {
                owner.submit_pi(cx)
            }
        });
        self.error = result.err();
        if self.error.is_some() {
            self.pi_input(cx).focus_handle(cx).focus(window, cx);
        }
        cx.notify();
    }
    fn request(&mut self, action: ConfigRepair, cx: &mut Context<Self>) {
        if self.controller.read(cx).busy(cx) {
            return;
        }
        if matches!(action, ConfigRepair::BackupAndReset)
            || (matches!(action, ConfigRepair::Reload) && {
                let controller = self.controller.read(cx);
                if controller.is_onboarding(cx) {
                    self.form.read(cx).is_dirty()
                } else {
                    controller.pi_form().read(cx).is_dirty()
                }
            })
        {
            self.confirmation = Some(action);
            cx.notify();
            return;
        }
        self.apply_repair(action, cx);
    }
    fn apply_repair(&mut self, action: ConfigRepair, cx: &mut Context<Self>) {
        self.error = self
            .controller
            .update(cx, |owner, cx| owner.repair(action, cx))
            .err();
        cx.notify();
    }
}
impl Render for SettingsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let configuration = self.controller.read(cx).configuration();
        let onboarding = configuration.read(cx, |op| {
            op.data().is_some_and(|data| data.configured().is_none())
        });
        if onboarding {
            return self.render_onboarding(window, cx).into_any_element();
        }
        self.render_settings(window, cx)
    }
}
impl SettingsView {
    pub fn shutdown_resources(&self, cx: &mut Context<Self>) {
        self.resources
            .update(cx, |resources, cx| resources.shutdown(cx));
    }
    pub fn resource_mutations_running(&self, cx: &App) -> bool {
        self.resources.read(cx).mutations_running(cx)
    }
    fn render_config_actions(
        &self,
        _options: &composition::PageLayout,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let configuration = self.controller.read(cx).configuration();
        let (busy, problem, write_failed, can_write, backup) = configuration.read(cx, |op| {
            (
                op.is_running(),
                op.problem().map(|p| p.key()),
                op.problem().is_some_and(|p| p.is_write()),
                op.problem().is_some() && op.data().is_some(),
                op.problem()
                    .and_then(|p| p.backup().cloned())
                    .or_else(|| op.data().and_then(|d| d.backup.clone())),
            )
        });
        let path = self
            .controller
            .read(cx)
            .path()
            .map(std::path::Path::to_path_buf);
        let mut view = v_flex().w_full().items_start().gap_2().child(
            h_flex()
                .w_full()
                .min_w_0()
                .flex_wrap()
                .gap_2()
                .child(
                    Button::new("reload-config")
                        .debug_selector(|| "settings-config-reload".into())
                        .small()
                        .icon(IconName::RotateCw)
                        .label(t(cx, "settings-reload"))
                        .disabled(busy)
                        .on_click(
                            cx.listener(|this, _, _, cx| this.request(ConfigRepair::Reload, cx)),
                        ),
                )
                .child(
                    Button::new("open-config")
                        .debug_selector(|| "settings-config-open".into())
                        .small()
                        .icon(IconName::FileText)
                        .label(t(cx, "settings-config-open"))
                        .disabled(path.is_none())
                        .on_click(move |_, _, cx| {
                            if let Some(path) = &path {
                                cx.open_with_system(path);
                            }
                        }),
                ),
        );
        if can_write {
            view = view.child(
                Button::new("write-current")
                    .label(t(cx, "settings-write-current"))
                    .disabled(busy)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.controller
                            .update(cx, |owner, cx| owner.write_committed(cx))
                    })),
            );
        }
        if let Some(key) = self.error.as_deref().or(problem) {
            view = view.child(div().text_color(cx.theme().danger).child(t(cx, key)));
            if !write_failed {
                view = view.child(
                    Button::new("reset")
                        .label(t(cx, "action-reset"))
                        .disabled(busy)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.request(ConfigRepair::BackupAndReset, cx)
                        })),
                );
            }
        }
        if let Some(backup) = backup {
            view = view.child(format!(
                "{}: {}",
                t(cx, "recovery-backup"),
                backup.display()
            ));
        }
        if self.confirmation.is_some() {
            view = view.child(
                v_flex().gap_2().child(t(cx, "recovery-confirm")).child(
                    h_flex()
                        .gap_2()
                        .child(
                            Button::new("confirm")
                                .label(t(cx, "action-confirm"))
                                .disabled(busy)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    if !this.controller.read(cx).busy(cx)
                                        && let Some(action) = this.confirmation.take()
                                    {
                                        this.apply_repair(action, cx);
                                    }
                                })),
                        )
                        .child(
                            Button::new("cancel")
                                .label(t(cx, "action-cancel"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.confirmation = None;
                                    cx.notify();
                                })),
                        ),
                ),
            );
        }
        view.into_any_element()
    }
}

enum DialogCommit {
    Primary,
    Danger,
}

fn dialog_buttons(
    label: &str,
    busy: bool,
    confirm_disabled: bool,
    commit: DialogCommit,
    cx: &App,
) -> impl IntoElement {
    use gpui_kit::component::dialog::Cancel;
    use gpui_kit::component::dialog::Confirm;
    use gpui_kit::component::dialog::DialogFooter;
    DialogFooter::new()
        .child(
            Button::new("cancel")
                .label(t(cx, "action-cancel"))
                .disabled(busy)
                .on_click(|_, window, cx| window.dispatch_action(Box::new(Cancel), cx)),
        )
        .child(
            Button::new("confirm")
                .map(|button| match commit {
                    DialogCommit::Primary => button.primary(),
                    DialogCommit::Danger => button.danger(),
                })
                .label(t(cx, label))
                .disabled(busy || confirm_disabled)
                .on_click(|_, window, cx| {
                    window.dispatch_action(Box::new(Confirm { secondary: false }), cx)
                }),
        )
}

// Presentation only: raw provider IDs remain map, element and navigation keys.
fn provider_label(provider: &str, cx: &App) -> String {
    if provider.is_empty() {
        t(cx, "pi-provider-empty-id")
    } else {
        provider.to_owned()
    }
}
fn provider_name(provider: &str, cx: &App) -> Stateful<Div> {
    let name = provider_label(provider, cx);
    div()
        .id(SharedString::from(format!("provider-name-{provider}")))
        .role(Role::Label)
        .aria_label(name.clone())
        .when(provider.is_empty(), |view| view.italic())
        .child(name)
}

// Settings-local presentation only. Owners retain actions, state and focus IDs.
fn management_header(
    heading: AnyElement,
    description: Option<AnyElement>,
    actions: AnyElement,
) -> Div {
    v_flex()
        .w_full()
        .min_w_0()
        .gap_2()
        .child(
            h_flex()
                .w_full()
                .min_w_0()
                .items_start()
                .flex_wrap()
                .gap_2()
                .child(div().flex_1().min_w(rems(14.)).child(heading))
                .child(div().max_w_full().child(actions)),
        )
        .children(description)
}
