use crate::home::panes::tests::setup_initialized;
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    App, Bounds, Modifiers, Pixels, ScrollDelta, ScrollEvent, TestAppContext, TouchPhase, Window,
    linear_color_stop, linear_gradient, point, px, size,
};
use gupi_conversation::attachments::Attachment;
use gupi_settings::config::{AppConfig, ThemeMode};
use gupi_settings::layout::LayoutState;
use serde_json::json;

fn fades(window: &Window, cx: &App, bounds: Bounds<Pixels>) -> (bool, bool) {
    let theme = cx.theme();
    let surface = if theme.is_dark() {
        theme.background.blend(theme.input.opacity(0.3))
    } else {
        theme.background
    };
    let clear = surface.opacity(0.);
    let leading = linear_gradient(
        90.,
        linear_color_stop(surface, 0.),
        linear_color_stop(clear, 1.),
    );
    let trailing = linear_gradient(
        90.,
        linear_color_stop(clear, 0.),
        linear_color_stop(surface, 1.),
    );
    let quads = window.painted_quads();
    let left = bounds.left().scale(window.scale_factor());
    let right = bounds.right().scale(window.scale_factor());
    (
        quads
            .iter()
            .any(|quad| quad.bounds.left() == left && quad.background == leading),
        quads
            .iter()
            .any(|quad| quad.bounds.right() == right && quad.background == trailing),
    )
}

#[gpui_kit::test]
fn composer_edge_fades_follow_visible_attachments_in_both_windows(cx: &mut TestAppContext) {
    for (temporary, theme_mode) in [(false, ThemeMode::Light), (true, ThemeMode::Dark)] {
        let mut preferences = LayoutState::default();
        preferences.sidebar_visible = false;
        let (home, visual) = setup_initialized(cx, preferences, temporary, |home, window, cx| {
            cx.set_reduce_motion(true);
            let mut config = AppConfig::default();
            config.theme = theme_mode;
            gupi_settings::theme::apply(&config, window, cx);
            home.update(cx, |home, cx| {
                home.state.update(cx, |state, _| {
                    let session = state.sessions_for_test().get_mut("empty").unwrap();
                    *session.state_for_test() = Some(serde_json::from_value(json!({
                        "sessionId":"attachment-fixture","isStreaming":false,"isCompacting":false
                    })).unwrap());
                    session.attachments_for_test().extend(
                        (0..5).map(|i| Attachment::file(format!("example-{i}.txt").into(), 4)),
                    );
                });
                home.sync(false, window, cx);
            });
        });
        visual.simulate_resize(size(px(580.), px(660.)));
        let handle = visual.update(|window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
            let handle = home.read(cx).views["empty"].attachment_scroll.clone();
            assert_eq!(fades(window, cx, handle.bounds()), (false, true));
            handle
        });

        let max = handle.max_offset().x;
        for (delta, expected) in [(max / -2., (true, true)), (-max, (true, false))] {
            visual.simulate_event(ScrollEvent {
                position: handle.bounds().center(),
                delta: ScrollDelta::Pixels(point(delta, px(0.))),
                modifiers: Modifiers::default(),
                touch_phase: TouchPhase::Moved,
                source: Default::default(),
            });
            visual.update(|window, cx| {
                window.render_frame(cx);
                assert_eq!(fades(window, cx, handle.bounds()), expected);
            });
        }
        while visual.update(|_, cx| {
            home.read(cx)
                .state
                .read(cx)
                .current()
                .unwrap()
                .attachments()
                .len()
                > 1
        }) {
            visual.update(|window, cx| {
                window.render_frame(cx);
                let state = home.read(cx).state.read(cx);
                let button = state
                    .current()
                    .unwrap()
                    .attachments()
                    .iter()
                    .rev()
                    .map(|attachment| format!("remove-{}", attachment.id))
                    .find(|button| window.find(button.clone()).visible())
                    .expect("a visible attachment can be removed");
                let count = state.current().unwrap().attachments().len();
                window.click(button, cx);
                assert_eq!(
                    home.read(cx)
                        .state
                        .read(cx)
                        .current()
                        .unwrap()
                        .attachments()
                        .len(),
                    count - 1
                );
            });
        }
        visual.update(|window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
            assert_eq!(fades(window, cx, handle.bounds()), (false, false));
        });
    }
}
