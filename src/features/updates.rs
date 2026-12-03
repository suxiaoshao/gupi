use fluent_bundle::FluentArgs;
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::Disableable;
use gpui_kit::component::Icon;
use gpui_kit::component::Sizable as _;
use gpui_kit::component::Size;
use gpui_kit::component::WindowExt;
use gpui_kit::component::button::Button;
use gpui_kit::component::h_flex;
use gpui_kit::component::link::Link;
use gpui_kit::component::v_flex;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use gupi_settings::assets::IconName;
use gupi_settings::config::ConfigController;
use gupi_settings::i18n::t;
use gupi_settings::i18n::t_with_args;
use gupi_updates::releases::{Problem, Release};
use gupi_updates::updates;
use gupi_updates::updates::Status;
use gupi_updates::updates::Updates;

pub(crate) fn available_text(release: &Release, cx: &App) -> String {
    let mut args = FluentArgs::new();
    args.set("version", release.version.to_string());
    t_with_args(cx, "updates-available", &args)
}

pub(crate) fn open(
    check: bool,
    config: Entity<ConfigController>,
    window: &mut Window,
    cx: &mut App,
) {
    if window.has_active_dialog(cx) {
        return;
    }
    let owner = updates::get(cx);
    if check {
        owner.update(cx, |owner, cx| owner.check(true, cx));
    }
    let panel = cx.new(|cx| UpdatesView::new(config, cx));
    window.open_dialog(cx, move |dialog, _, cx| {
        dialog.title(t(cx, "updates-title")).child(
            v_flex()
                .gap_3()
                .child(format!("Gupi {}", env!("CARGO_PKG_VERSION")))
                .child(panel.clone()),
        )
    });
}

pub(crate) struct UpdatesView {
    owner: Entity<Updates>,
    config: Entity<ConfigController>,
    settings: bool,
    settings_axis: Axis,
    _subscriptions: [Subscription; 2],
}

impl UpdatesView {
    pub(crate) fn in_settings(mut self) -> Self {
        self.settings = true;
        self
    }

    pub(crate) fn set_settings_axis(&mut self, axis: Axis) {
        self.settings_axis = axis;
    }

    pub fn new(config: Entity<ConfigController>, cx: &mut Context<Self>) -> Self {
        let owner = updates::get(cx);
        let subscription = cx.observe(&owner, |_, _, cx| cx.notify());
        let config_subscription = cx.observe(&config, |_, _, cx| cx.notify());
        Self {
            owner,
            config,
            settings: false,
            settings_axis: Axis::Horizontal,
            _subscriptions: [subscription, config_subscription],
        }
    }
}

/// What the row tells the user about the current status.
struct Summary {
    headline: String,
    color: Hsla,
    /// Leading icon for a failure, so the state is not carried by color alone.
    icon: Option<(IconName, Hsla)>,
    emphasized: bool,
    help: Option<String>,
    /// Release page for notes and manual downloads.
    release: Option<SharedString>,
}

impl Summary {
    fn quiet(headline: String, cx: &App) -> Self {
        Self {
            headline,
            color: cx.theme().muted_foreground,
            icon: None,
            emphasized: false,
            help: None,
            release: None,
        }
    }

    fn notice(headline: String, cx: &App) -> Self {
        Self {
            color: cx.theme().foreground,
            ..Self::quiet(headline, cx)
        }
    }
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
fn version_args(release: &Release) -> FluentArgs<'static> {
    let mut args = FluentArgs::new();
    args.set("version", release.version.to_string());
    args
}

impl Render for UpdatesView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let owner = self.owner.read(cx);
        let size = if self.settings {
            Size::Small
        } else {
            Size::Medium
        };
        let native = crate::app::updater::available(cx);
        let busy = self.config.read(cx).busy(cx);
        let check = |loading: bool, cx: &Context<Self>| {
            Button::new("updates-check")
                .with_size(size)
                .label(t(cx, "updates-check"))
                .loading(loading)
                .disabled(loading)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.owner.update(cx, |owner, cx| owner.check(true, cx));
                }))
        };
        let install = |cx: &App| {
            Button::new("updates-install")
                .with_size(size)
                .label(t(cx, "updates-install"))
                .disabled(busy)
                .on_click(|_, _, cx| cx.defer(crate::app::updater::install))
        };
        let retry = |native_retry: bool, cx: &Context<Self>| {
            Button::new("updates-retry")
                .with_size(size)
                .label(t(cx, "action-retry"))
                .disabled(native_retry && busy)
                .on_click(cx.listener(move |this, _, _, cx| {
                    if native_retry {
                        cx.defer(crate::app::updater::install);
                    } else {
                        this.owner.update(cx, |owner, cx| owner.check(true, cx));
                    }
                }))
        };
        let check_failed = |problem: Problem, release: Option<&Release>, cx: &App| Summary {
            icon: Some((IconName::TriangleAlert, cx.theme().warning)),
            release: release.map(|release| release.url.clone().into()),
            ..Summary::notice(t(cx, problem.key()), cx)
        };
        let mut actions: Vec<AnyElement> = Vec::new();
        let summary = match owner.status() {
            Status::Idle => {
                actions.push(check(false, cx).into_any_element());
                Summary::quiet(t(cx, "updates-idle"), cx)
            }
            Status::Checking { .. } => {
                actions.push(check(true, cx).into_any_element());
                Summary::quiet(t(cx, "updates-checking"), cx)
            }
            Status::Current => {
                actions.push(check(false, cx).into_any_element());
                Summary::quiet(t(cx, "updates-current"), cx)
            }
            Status::Unpublished => {
                actions.push(check(false, cx).into_any_element());
                Summary::quiet(t(cx, "updates-unpublished"), cx)
            }
            Status::Available(release) => {
                // A known release needs no second check; the hourly check and
                // the menu command still refresh it.
                if native {
                    actions.push(install(cx).into_any_element());
                }
                Summary {
                    help: Some(t(
                        cx,
                        if native {
                            "updates-restart-help"
                        } else {
                            "updates-install-help"
                        },
                    )),
                    release: Some(release.url.clone().into()),
                    ..Summary::notice(available_text(release, cx), cx)
                }
            }
            #[cfg(any(target_os = "macos", target_os = "windows"))]
            Status::Installing(release) => {
                actions.push(
                    Button::new("updates-show-progress")
                        .with_size(size)
                        .label(t(cx, "updates-show-progress"))
                        .on_click(|_, _, cx| cx.defer(crate::app::updater::install))
                        .into_any_element(),
                );
                Summary {
                    help: Some(t(cx, "updates-native-progress")),
                    ..Summary::notice(
                        t_with_args(cx, "updates-installing", &version_args(release)),
                        cx,
                    )
                }
            }
            #[cfg(any(target_os = "macos", target_os = "windows"))]
            Status::InstallFailed(release) => {
                actions.push(
                    Button::new("updates-show-logs")
                        .with_size(size)
                        .outline()
                        .icon(IconName::FolderOpen)
                        .label(t(cx, "menu-logs"))
                        .on_click(|_, _, cx| crate::app::menus::show_logs(cx))
                        .into_any_element(),
                );
                if native {
                    actions.push(install(cx).into_any_element());
                }
                let danger = cx.theme().danger;
                Summary {
                    headline: t_with_args(
                        cx,
                        "updates-install-failed-title",
                        &version_args(release),
                    ),
                    color: danger,
                    icon: Some((IconName::CircleX, danger)),
                    emphasized: true,
                    help: Some(t(cx, "updates-install-failed-help")),
                    release: Some(release.url.clone().into()),
                }
            }
            Status::Failed(problem) => {
                actions.push(retry(false, cx).into_any_element());
                check_failed(*problem, None, cx)
            }
            #[cfg(target_os = "macos")]
            Status::NativeCheckFailed { release, problem } => {
                actions.push(retry(true, cx).into_any_element());
                check_failed(*problem, Some(release), cx)
            }
        };

        let body_font_size = rems(0.875);
        let line_height = window
            .text_style()
            .line_height
            .to_pixels(body_font_size.into(), window.rem_size())
            .round();
        let status = h_flex()
            .id("updates-status")
            .test_support()
            .min_w_0()
            .items_start()
            .gap_1()
            .text_color(summary.color)
            .when(summary.emphasized, |status| {
                status.font_weight(FontWeight::MEDIUM)
            })
            .when_some(summary.icon, |status, (icon, color)| {
                // Keep the icon on the first line when the sentence wraps.
                status.child(
                    div()
                        .flex_none()
                        .h(line_height)
                        .flex()
                        .items_center()
                        .child(Icon::new(icon).size_4().text_color(color)),
                )
            })
            .child(div().min_w_0().whitespace_normal().child(summary.headline));
        let details = v_flex()
            .min_w_0()
            .gap_1()
            .text_size(body_font_size)
            .when(self.settings, |details| {
                details.child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .child(t(cx, "updates-title")),
                )
            })
            .child(status)
            .when_some(summary.help, |details, help| {
                details.child(
                    div()
                        .whitespace_normal()
                        .text_color(cx.theme().muted_foreground)
                        .child(help),
                )
            })
            .when_some(summary.release, |details, url| {
                // Kit's Link is not observable by itself; the row is.
                details.child(
                    h_flex()
                        .id("updates-release")
                        .test_support()
                        .w_full()
                        .min_w_0()
                        .child(
                            Link::new("updates-release-link")
                                .min_w_0()
                                .max_w(relative(1.))
                                .whitespace_normal()
                                .href(url)
                                .child(t(cx, "updates-release")),
                        ),
                )
            });
        let has_actions = !actions.is_empty();
        let actions = h_flex().min_w_0().gap_2().flex_wrap().children(actions);

        if !self.settings {
            return v_flex()
                .gap_3()
                .child(details)
                .when(has_actions, |view| view.child(actions.w_full()))
                .into_any_element();
        }
        let vertical = self.settings_axis == Axis::Vertical;
        h_flex()
            .w_full()
            .min_w_0()
            .py_4()
            .gap_6()
            .when(vertical, |row| row.flex_col().items_start().gap_3())
            .child(
                details
                    .flex_1()
                    .when(vertical, |details| details.w_full().flex_none()),
            )
            .when(has_actions, |row| {
                row.child(actions.when(vertical, |actions| actions.w_full()).when(
                    !vertical,
                    |actions| {
                        // Same control lane as other settings rows: at most half
                        // the row, wrapping inside it for long translations.
                        actions.flex_shrink_0().max_w(relative(0.5)).justify_end()
                    },
                ))
            })
            .into_any_element()
    }
}

#[cfg(test)]
mod tests;
