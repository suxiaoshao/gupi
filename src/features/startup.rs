use super::settings::SettingsView;
use gupi_conversation_ui::chrome;
use gupi_conversation_ui::home;
use gupi_pi_runtime::PiProbeController;
mod palette;
#[cfg(test)]
mod tests;
use crate::app::instance::Instance;
use crate::app::menus;
use crate::components::recovery::recovery;
use gpui_form::Form;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::Disableable;
use gpui_kit::component::WindowExt;
use gpui_kit::component::button::Button;
use gpui_kit::component::h_flex;
use gpui_kit::component::v_flex;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use gupi_resources::paths;
use gupi_settings::config::AppConfig;
use gupi_settings::config::ConfigContents;
use gupi_settings::config::ConfigController;
use gupi_settings::config::ConfigRepair;
use gupi_settings::i18n;
use gupi_settings::i18n::t;
use gupi_settings::layout;
use gupi_settings::theme;

enum StartupScreen {
    Quitting,
    LoadingConfig,
    InstanceFailure(String),
    ConfigFailure(&'static str),
    Onboarding,
    Settings,
    Home(std::path::PathBuf),
}
impl StartupScreen {
    fn configured(&self) -> bool {
        matches!(self, Self::Settings | Self::Home(_))
    }
}

pub(crate) struct StartupView {
    focus_handle: FocusHandle,
    pub config: Entity<ConfigController>,
    applied_pi: Entity<PiProbeController>,
    draft_pi: Entity<PiProbeController>,
    settings: Entity<SettingsView>,
    home: Option<Entity<home::HomeView>>,
    pub show_settings: bool,
    config_confirm: bool,
    log_warning: bool,
    instance_error: Option<String>,
    instance_retry: Option<Task<()>>,
    _subscriptions: Vec<Subscription>,
    quit_task: Option<Task<()>>,
    palette: Option<Entity<gupi_conversation_ui::command_palette::CommandPalette>>,
}
impl StartupView {
    pub fn new(
        instance: std::io::Result<()>,
        log_warning: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus_handle = cx.focus_handle();
        let form = cx.new(|_| Form::new(AppConfig::default()));
        let config = cx.new(|cx| ConfigController::new(&form, cx));
        let applied_pi = cx.new(|_| PiProbeController::new());
        let draft_pi = cx.new(|_| PiProbeController::new());
        let settings = cx.new(|cx| {
            SettingsView::new(
                form.clone(),
                config.clone(),
                draft_pi.clone(),
                applied_pi.clone(),
                focus_handle.clone(),
                window,
                cx,
            )
        });
        let configuration = config.read(cx).configuration();
        let config_sub = configuration.observe_in(cx, window, |_, configuration, window, cx| {
            let (value, running) = configuration.read(cx, |op| {
                (
                    op.data().and_then(|d| d.configured()).cloned(),
                    op.is_running(),
                )
            });
            if let Some(value) = value {
                crate::app::temporary::configure(
                    value.pi_executable(),
                    value.prewarm_temporary,
                    cx,
                );
                i18n::apply(value.language, cx);
                crate::app::notifications::configure(value.notifications.clone(), cx);
                gupi_updates::updates::get(cx).update(cx, |owner, cx| {
                    owner.set_skipped(value.skipped_update.clone());
                    owner.configure(value.checks_updates_automatically(), cx);
                });
                theme::apply(&value, window, cx);
                gupi_settings::keybindings::apply(&value.keybindings, cx);
                if !running {
                    crate::app::shortcuts::apply(&value, cx);
                }
                menus::refresh(cx);
            }
            cx.notify();
        });
        let form_sub = cx.observe_in(&form, window, move |this, _, window, cx| {
            let draft = this.config.read(cx).preferences(cx);
            i18n::apply(draft.language, cx);
            theme::apply(&draft, window, cx);
            menus::refresh(cx);
        });
        let preview_config = config.clone();
        let updates = gupi_updates::updates::get(cx);
        let updates_sub = cx.subscribe_in(
            &updates,
            window,
            |this, _, event: &gupi_updates::updates::Available, window, cx| {
                let config = this.config.clone();
                window.push_notification(
                    gpui_kit::component::notification::Notification::info(
                        super::updates::available_text(&event.0, cx),
                    )
                    .id::<gupi_updates::updates::Available>()
                    .autohide(false)
                    .on_click(move |_, window, cx| {
                        super::updates::open(false, config.clone(), window, cx)
                    }),
                    cx,
                );
            },
        );
        let appearance = window.observe_window_appearance(move |window, cx| {
            theme::apply(&preview_config.read(cx).preferences(cx), window, cx);
        });
        let accent_config = config.clone();
        let accent = cx.observe_global_in::<app_theme::SystemAccentThemeState>(
            window,
            move |_, window, cx| {
                theme::accent_changed(&accent_config.read(cx).preferences(cx), window, cx);
            },
        );
        let mut view = Self {
            focus_handle,
            config,
            applied_pi,
            draft_pi,
            settings,
            home: None,
            show_settings: false,
            config_confirm: false,
            log_warning,
            instance_error: instance.err().map(|error| error.to_string()),
            instance_retry: None,
            _subscriptions: vec![config_sub, form_sub, appearance, accent, updates_sub],
            quit_task: None,
            palette: None,
        };
        if view.instance_error.is_none() {
            view.load_config(cx);
        }
        view
    }
    fn load_config(&mut self, cx: &mut Context<Self>) {
        cx.global_mut::<crate::app::temporary::Temporary>().config = Some(self.config.clone());
        self.config.update(cx, |owner, cx| owner.reload(cx));
    }
    fn retry_instance(&mut self, cx: &mut Context<Self>) {
        if self.instance_retry.is_some() || self.instance_error.is_none() {
            return;
        }
        self.instance_retry = Some(cx.spawn(async move |view, cx| {
            let result = smol::unblock(|| {
                paths::config_dir().and_then(|directory| Instance::acquire(&directory))
            })
            .await;
            let _ = view.update(cx, |view, cx| {
                let result = match result {
                    Ok(Some(instance)) => instance.listen(cx),
                    Ok(None) => {
                        // The existing owner opened its window. This recovery
                        // process must exit without saving shared state.
                        cx.quit();
                        return;
                    }
                    Err(error) => Err(error),
                };
                view.instance_retry = None;
                view.instance_error = result.err().map(|error| {
                    tracing::error!(%error, "instance startup retry failed");
                    error.to_string()
                });
                if view.instance_error.is_none() {
                    view.log_warning = crate::app::instance_ready(cx);
                    view.load_config(cx);
                }
                cx.notify();
            });
        }));
        cx.notify();
    }
    pub fn quit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.quit_then(window, cx, |cx| cx.quit());
    }
    pub fn quit_then(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        finish: impl FnOnce(&mut App) + 'static,
    ) {
        if self.is_quitting() {
            return;
        }
        if self.instance_error.is_some() {
            self.instance_retry = None;
            cx.quit();
            return;
        }
        let this = cx.entity().downgrade();
        let settings = self.settings.clone();
        // Quit can run while the window Root is leased (menu/window-close
        // actions). Open the leave dialog only after that update has ended.
        window.defer(cx, move |window, cx| {
            SettingsView::confirm_leave(
                &settings,
                move |window, cx| {
                    let _ = this.update(cx, |this, cx| {
                        this.begin_quit(window, cx, finish);
                    });
                },
                window,
                cx,
            );
        });
    }
    fn begin_quit(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        finish: impl FnOnce(&mut App) + 'static,
    ) {
        if self.is_quitting() {
            return;
        }
        tracing::info!("managed quit started");
        crate::app::shortcuts::shutdown(cx);
        self.config.update(cx, |owner, _| owner.begin_shutdown());
        gupi_updates::updates::get(cx).update(cx, |owner, cx| owner.stop(cx));
        self.applied_pi.update(cx, |pi, _| pi.stop());
        self.draft_pi.update(cx, |pi, _| pi.stop());
        self.settings
            .update(cx, |settings, cx| settings.shutdown_resources(cx));
        let pi = gupi_pi_runtime::global(cx);
        let flush_temporary = crate::app::temporary::drain(cx);
        let close_pi = pi.update(cx, |state, cx| state.close_all(cx));
        let flush_home = self
            .home
            .as_ref()
            .map(|home| home.update(cx, |home, cx| home.flush(cx)));
        let placement = layout::capture(window, cx.global::<layout::LayoutState>());
        self.quit_task = Some(cx.spawn(async move |owner, cx| {
            wait_for_operations(&owner, cx).await;
            if let Some(flush) = flush_temporary {
                flush.await;
            }
            if let Some(flush) = flush_home {
                flush.await;
            }
            let result = smol::unblock(move || {
                paths::config_dir()
                    .map_err(|e| e.to_string())
                    .and_then(|dir| layout::save(&dir.join("state.toml"), &placement))
            })
            .await;
            if let Err(error) = result {
                tracing::error!(%error, "layout save failed");
            }
            let _ = close_pi.await;
            tracing::info!("managed quit completed");
            cx.update(finish);
        }));
        cx.notify();
    }
    pub fn set_settings_visible(
        &mut self,
        visible: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Leaving settings asks about unsaved Pi drafts first.
        if !visible && self.show_settings && self.settings.read(cx).has_unsaved_pi(cx) {
            let this = cx.entity().downgrade();
            let settings = self.settings.clone();
            // Callers such as the Window menu run inside the window's root
            // update; the question opens a dialog on that root, so it waits.
            window.defer(cx, move |window, cx| {
                SettingsView::confirm_leave(
                    &settings,
                    move |window, cx| {
                        let _ = this.update(cx, |this, cx| {
                            this.apply_settings_visible(false, window, cx)
                        });
                    },
                    window,
                    cx,
                );
            });
            return;
        }
        if visible && !self.show_settings {
            // Direct entry starts on the global scope; only the contextual
            // project entry selects a project.
            self.settings
                .update(cx, |settings, cx| settings.reset_pi_scope(cx));
        }
        self.apply_settings_visible(visible, window, cx);
    }

    /// Opens Pi settings for a project, as requested from a conversation.
    pub fn open_project_pi_settings(
        &mut self,
        cwd: std::path::PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.apply_settings_visible(true, window, cx);
        self.settings.update(cx, |settings, cx| {
            settings.open_project_pi_settings(cwd, window, cx)
        });
    }

    fn apply_settings_visible(
        &mut self,
        visible: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.show_settings != visible {
            if let Some(home) = &self.home {
                home.update(cx, |home, cx| home.close_commands(window, cx));
            }
            if visible {
                // The scope menu offers the shown conversation's project first.
                let cwd = self.home.as_ref().and_then(|home| {
                    let state = home.read(cx).state().read(cx);
                    state.current().map(|session| session.info().cwd.clone())
                });
                self.settings
                    .update(cx, |settings, cx| settings.set_active_project(cwd, cx));
            }
            if self.palette.take().is_some_and(|p| p.read(cx).is_open())
                && window.has_active_dialog(cx)
            {
                window.close_dialog(cx);
            }
        }
        self.show_settings = visible;
        if !visible && let Some(home) = &self.home {
            home.update(cx, |home, cx| home.focus_composer(window, cx));
        } else {
            self.focus_handle.focus(window, cx);
        }
        cx.notify();
    }
    pub fn is_quitting(&self) -> bool {
        self.quit_task.is_some()
    }
    fn screen(&self, cx: &App) -> StartupScreen {
        if self.is_quitting() {
            return StartupScreen::Quitting;
        }
        if let Some(error) = &self.instance_error {
            return StartupScreen::InstanceFailure(error.clone());
        }
        self.config.read(cx).configuration().read(cx, |op| {
            match op.data().map(|data| &data.contents) {
                Some(ConfigContents::Missing) => StartupScreen::Onboarding,
                Some(ConfigContents::Configured(config)) => {
                    if self.show_settings {
                        StartupScreen::Settings
                    } else {
                        StartupScreen::Home(config.pi_executable())
                    }
                }
                None => match op.problem() {
                    Some(problem) if !op.is_running() => {
                        StartupScreen::ConfigFailure(problem.key())
                    }
                    _ => StartupScreen::LoadingConfig,
                },
            }
        })
    }
}
impl Render for StartupView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let screen = self.screen(cx);
        let configured = screen.configured();
        let main = matches!(screen, StartupScreen::Home(_));
        if !main {
            crate::app::menus::conversation_commands([false; 6], window, cx);
        }
        let onboarding = matches!(screen, StartupScreen::Onboarding);
        let settings_page = matches!(screen, StartupScreen::Settings);
        let page_title = match &screen {
            StartupScreen::Settings => t(cx, "menu-settings"),
            StartupScreen::ConfigFailure(_) => t(cx, "recovery-config-title"),
            StartupScreen::InstanceFailure(_) => t(cx, "recovery-startup-title"),
            StartupScreen::Onboarding => t(cx, "startup-welcome"),
            StartupScreen::Quitting => t(cx, "startup-quitting"),
            StartupScreen::LoadingConfig | StartupScreen::Home(_) => t(cx, "app-title"),
        };
        if !main {
            window.set_window_title(&page_title);
        }
        if let StartupScreen::Home(command) = &screen {
            if let Some(home) = &self.home {
                home.read(cx)
                    .state()
                    .clone()
                    .update(cx, |state, _| state.set_command(command.clone()));
            } else {
                self.home = Some(cx.new(|cx| home::HomeView::new(command.clone(), window, cx)));
            }
        }
        if let Some(home) = &self.home {
            home.update(cx, |home, cx| {
                home.set_notification_visible(main, window, cx)
            });
        }
        let mut content = v_flex()
            .gap_5()
            .w_full()
            .when(!onboarding && !settings_page, |view| view.max_w(px(800.)))
            .when(settings_page, |view| view.h_full().min_h_0())
            .when(!configured, |view| view.h_full().min_h_0());
        if self.log_warning {
            content = content.child(t(cx, "error-log"));
        }
        match screen {
            StartupScreen::Quitting => content = content.child(t(cx, "startup-quitting")),
            StartupScreen::LoadingConfig => content = content.child(t(cx, "startup-checking")),
            StartupScreen::InstanceFailure(error) => {
                content = content
                    .child(recovery(
                        t(cx, "recovery-startup-title"),
                        t(cx, "error-instance-startup"),
                        cx,
                    ))
                    .child(
                        div()
                            .text_sm()
                            .text_color(cx.theme().muted_foreground)
                            .child(error),
                    )
                    .child(
                        Button::new("instance-retry")
                            .label(t(cx, "action-retry"))
                            .loading(self.instance_retry.is_some())
                            .disabled(self.instance_retry.is_some())
                            .on_click(cx.listener(|this, _, _, cx| this.retry_instance(cx))),
                    )
                    .child(
                        Button::new("instance-locate")
                            .label(t(cx, "action-locate"))
                            .on_click(|_, _, cx| {
                                if let Ok(path) = paths::config_dir() {
                                    cx.reveal_path(&path);
                                }
                            }),
                    )
                    .child(
                        Button::new("instance-quit")
                            .label(t(cx, "menu-quit"))
                            .on_click(cx.listener(|this, _, window, cx| this.quit(window, cx))),
                    );
            }
            StartupScreen::ConfigFailure(problem) => {
                content = content
                    .child(recovery(t(cx, "recovery-config-title"), t(cx, problem), cx))
                    .child(
                        Button::new("config-reload")
                            .label(t(cx, "settings-reload"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.config.update(cx, |owner, cx| owner.reload(cx))
                            })),
                    )
                    .child(
                        Button::new("config-locate")
                            .label(t(cx, "action-locate"))
                            .on_click(|_, _, cx| {
                                if let Ok(path) = paths::config_dir() {
                                    cx.reveal_path(&path);
                                }
                            }),
                    )
                    .child(
                        Button::new("config-reset")
                            .label(t(cx, "action-reset"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.config_confirm = true;
                                cx.notify();
                            })),
                    );
                if self.config_confirm {
                    content = content
                        .child(t(cx, "recovery-confirm"))
                        .child(
                            Button::new("config-confirm")
                                .label(t(cx, "action-confirm"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.config_confirm = false;
                                    this.config.update(cx, |owner, cx| {
                                        if let Err(error) =
                                            owner.repair(ConfigRepair::BackupAndReset, cx)
                                        {
                                            tracing::error!(%error, "prepare config reset failed");
                                        }
                                    });
                                })),
                        )
                        .child(
                            Button::new("config-cancel")
                                .label(t(cx, "action-cancel"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.config_confirm = false;
                                    cx.notify();
                                })),
                        );
                }
            }
            StartupScreen::Onboarding | StartupScreen::Settings => {
                content = content.child(self.settings.clone())
            }
            StartupScreen::Home(_) => {}
        }
        v_flex()
            .track_focus(&self.focus_handle)
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .when(!main, |view| {
                view.children(chrome::window_title_bar(window, cx))
            })
            .when(!main, |view| {
                view.child(
                    chrome::page_bar(cx).child(
                        h_flex()
                            .size_full()
                            .pl(chrome::leading_space(window))
                            .pr_3()
                            .gap_2()
                            .border_b_1()
                            .border_color(cx.theme().border)
                            .when(self.show_settings, |view| {
                                view.child(chrome::control(
                                    "settings-back-control",
                                    chrome::button("settings-back")
                                        .icon(gupi_settings::assets::IconName::ArrowLeft)
                                        .accessibility_label(t(cx, "menu-show-main"))
                                        .tooltip(t(cx, "menu-show-main"))
                                        .disabled(self.is_quitting() || !configured)
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.set_settings_visible(false, window, cx);
                                        })),
                                ))
                            })
                            .child(page_title)
                            .when(settings_page, |view| {
                                view.child(
                                    self.settings
                                        .update(cx, |settings, cx| settings.render_domain_tabs(cx)),
                                )
                            }),
                    ),
                )
            })
            .child(
                div()
                    .id("content")
                    .flex_1()
                    .min_h_0()
                    .when(configured && !main && !settings_page, |view| {
                        view.overflow_y_scroll()
                    })
                    .when(!configured || main || settings_page, |view| {
                        view.overflow_hidden()
                    })
                    .when(!main && !settings_page, |view| view.py_8())
                    .when(!onboarding && !main && !settings_page, |view| view.px_8())
                    .flex()
                    .justify_center()
                    .when(configured, |view| view.items_start())
                    .child(if main {
                        self.home.clone().unwrap().into_any_element()
                    } else {
                        content.into_any_element()
                    }),
            )
            .key_context("GupiApplication")
            .on_action(
                cx.listener(|this, _: &menus::ShowCommandPalette, window, cx| {
                    this.open_palette(window, cx)
                }),
            )
    }
}

/// Keep the foreground loop alive until retained writes/commands have settled.
async fn wait_for_operations(owner: &WeakEntity<StartupView>, cx: &mut AsyncApp) {
    loop {
        let busy = owner
            .read_with(cx, |owner, cx| {
                owner
                    .config
                    .read(cx)
                    .configuration()
                    .read(cx, |op| op.is_running())
                    || owner.applied_pi.read(cx).is_running()
                    || owner.draft_pi.read(cx).is_running()
                    || owner.settings.read(cx).resource_mutations_running(cx)
            })
            .unwrap_or(false);
        if !busy {
            return;
        }
        cx.background_executor()
            .timer(std::time::Duration::from_millis(20))
            .await;
    }
}
