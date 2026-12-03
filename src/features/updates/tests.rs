use super::UpdatesView;
use gpui_form::Form;
use gpui_kit::AppContext as _;
use gpui_kit::Axis;
use gpui_kit::Entity;
use gpui_kit::Task;
use gpui_kit::TestAppContext;
use gpui_kit::VisualTestContext;
use gpui_kit::component::Root;
use gpui_kit::test::TestWindowExt as _;
use gupi_settings::config::AppConfig;
use gupi_settings::config::AppLanguage;
use gupi_settings::config::ConfigController;
use gupi_updates::releases::Problem;
use gupi_updates::releases::Release;
use gupi_updates::updates;
use gupi_updates::updates::Status;

const COMMANDS: [&str; 6] = [
    "updates-check",
    "updates-retry",
    "updates-install",
    "updates-show-progress",
    "updates-show-logs",
    "updates-release",
];

fn release() -> Release {
    Release::new(
        semver::Version::new(2, 0, 0),
        "https://github.com/suxiaoshao/gupi/releases/tag/v2.0.0".into(),
    )
}

fn init(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::app::init_capability_hosts(cx);
        app_theme::init(cx);
        gupi_settings::theme::init(cx);
        gupi_settings::i18n::apply(AppLanguage::Chinese, cx);
    });
}

fn settings_row(cx: &mut TestAppContext) -> (Entity<UpdatesView>, &mut VisualTestContext) {
    init(cx);
    let mut row = None;
    let (_, visual) = cx.add_window_view(|window, cx| {
        let form = cx.new(|_| Form::new(AppConfig::default()));
        let config = cx.new(|cx| ConfigController::new(&form, cx));
        let view = cx.new(|cx| UpdatesView::new(config, cx).in_settings());
        row = Some(view.clone());
        Root::new(view, window, cx)
    });
    visual.simulate_resize(gpui_kit::size(gpui_kit::px(720.), gpui_kit::px(400.)));
    (row.unwrap(), visual)
}

fn show(status: Status, cx: &mut VisualTestContext) {
    let owner = cx.update(|_, cx| updates::get(cx));
    owner.update(cx, |owner, cx| {
        owner.set_status_for_test(status);
        cx.notify();
    });
    cx.update(|window, cx| window.render_frame(cx));
}

fn shown_commands(cx: &mut VisualTestContext) -> Vec<&'static str> {
    cx.update(|window, _| {
        COMMANDS
            .into_iter()
            .filter(|id| window.try_find(*id).is_some())
            .collect()
    })
}

/// Each state offers the commands that move it forward and nothing else: a
/// known release no longer competes with a second check, and a failed check
/// always offers a way to try again.
#[gpui_kit::test]
fn each_update_state_offers_only_its_commands(cx: &mut TestAppContext) {
    let (_, cx) = settings_row(cx);
    let native = cx.update(|_, cx| crate::app::updater::available(cx));
    let available: &[&str] = if native {
        &["updates-install", "updates-release"]
    } else {
        &["updates-release"]
    };
    let cases: [(Status, &[&str]); 6] = [
        (Status::Idle, &["updates-check"]),
        (
            Status::Checking {
                _task: Task::ready(()),
                manual: true,
            },
            &["updates-check"],
        ),
        (Status::Current, &["updates-check"]),
        (Status::Unpublished, &["updates-check"]),
        (Status::Available(release()), available),
        (Status::Failed(Problem::Network), &["updates-retry"]),
    ];
    for (status, expected) in cases {
        let checking = matches!(status, Status::Checking { .. });
        show(status, cx);
        assert_eq!(shown_commands(cx), expected);
        if checking {
            cx.update(|window, _| {
                assert_eq!(window.find("updates-check").disabled(), Some(true));
            });
        }
    }

    #[cfg(target_os = "macos")]
    {
        show(
            Status::NativeCheckFailed {
                release: release(),
                problem: Problem::Network,
            },
            cx,
        );
        assert_eq!(shown_commands(cx), ["updates-retry", "updates-release"]);
    }

    #[cfg(any(target_os = "macos", target_os = "windows"))]
    {
        show(Status::Installing(release()), cx);
        assert_eq!(shown_commands(cx), ["updates-show-progress"]);
        show(Status::InstallFailed(release()), cx);
        let mut expected = vec!["updates-show-logs", "updates-release"];
        if native {
            expected.insert(1, "updates-install");
        }
        assert_eq!(shown_commands(cx), expected);
    }
}

/// The settings page switches the row to the vertical axis on narrow windows;
/// commands then sit below the status instead of squeezing beside it.
#[gpui_kit::test]
fn narrow_settings_move_commands_below_the_status(cx: &mut TestAppContext) {
    let (row, cx) = settings_row(cx);
    show(Status::Failed(Problem::Network), cx);
    cx.update(|window, _| {
        let status = window.find("updates-status").bounds();
        let retry = window.find("updates-retry").bounds();
        assert!(retry.left() >= status.right(), "{status:?} {retry:?}");
        assert!(retry.top() < status.bottom(), "{status:?} {retry:?}");
    });

    row.update(cx, |row, cx| {
        row.set_settings_axis(Axis::Vertical);
        cx.notify();
    });
    cx.update(|window, cx| window.render_frame(cx));
    cx.update(|window, _| {
        let status = window.find("updates-status").bounds();
        let retry = window.find("updates-retry").bounds();
        assert!(retry.top() >= status.bottom(), "{status:?} {retry:?}");
        assert_eq!(retry.left(), status.left());
    });
}

/// The menu dialog keeps failure recovery visible below the information.
#[gpui_kit::test]
fn update_dialog_keeps_retry_below_failure(cx: &mut TestAppContext) {
    struct Empty;
    impl gpui_kit::Render for Empty {
        fn render(
            &mut self,
            _: &mut gpui_kit::Window,
            _: &mut gpui_kit::Context<Self>,
        ) -> impl gpui_kit::IntoElement {
            gpui_kit::div()
        }
    }

    init(cx);
    let (_, cx) = cx.add_window_view(|window, cx| Root::new(cx.new(|_| Empty), window, cx));
    cx.simulate_resize(gpui_kit::size(gpui_kit::px(720.), gpui_kit::px(400.)));
    show(Status::Failed(Problem::Network), cx);
    cx.update(|window, cx| {
        let form = cx.new(|_| Form::new(AppConfig::default()));
        let config = cx.new(|cx| ConfigController::new(&form, cx));
        super::open(false, config, window, cx);
    });
    cx.update(|window, cx| {
        window.render_frame(cx);
        let status = window.find("updates-status").bounds();
        let retry = window.find("updates-retry").bounds();
        assert!(retry.top() >= status.bottom(), "{status:?} {retry:?}");
        assert_eq!(retry.left(), status.left());
    });
}
