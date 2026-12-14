use super::{
    CodeBlock, CodeBlockActions, CodeBlockContent, CodeBlockCopyButton, CodeBlockHeader,
    CodeBlockLine, CodeBlockLineVariant, CodeBlockTitle, CodeBlockVariant,
};
use gpui_kit::{
    AppContext as _, ClipboardItem, Context, InteractiveElement as _, IntoElement, KeyDownEvent,
    KeyUpEvent, Keystroke, MouseButton, ParentElement as _, Render, Styled as _, TestAppContext,
    VisualTestContext, Window, div, linear_color_stop, linear_gradient, point, px,
};
use gpui_kit::{
    component::{ActiveTheme as _, Root, Theme, ThemeMode},
    test::TestWindowExt,
};

const COPY_VALUE: &str = "Copy payload beyond the displayed source\r\n";
const SOURCE: &str = "首行\r\n\r\nA-long-unbroken-line-for-the-wrapped-code-block\r\nend\r\n";

struct Fixture {
    wrap: bool,
}

impl Render for Fixture {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().id("fixture").tab_group().w(px(192.)).child(
            CodeBlock::new("snippet")
                .child(
                    CodeBlockHeader::new()
                        .child(CodeBlockTitle::new("example"))
                        .child(
                            CodeBlockActions::new().child(
                                CodeBlockCopyButton::new("copy-source", COPY_VALUE)
                                    .labels("Copy source", "Source copied"),
                            ),
                        ),
                )
                .child(
                    CodeBlockContent::text(SOURCE)
                        .aria_label("Source")
                        .line_numbers(true)
                        .start_line(98)
                        .wrap(self.wrap),
                ),
        )
    }
}

#[gpui_kit::test]
fn wrapped_body_keeps_multiline_selection_as_original_source(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (fixture, window) = cx.add_window_view(|_, _| Fixture { wrap: false });
    let fades = |window: &Window, color: gpui_kit::Hsla| {
        let leading = linear_gradient(
            90.,
            linear_color_stop(color, 0.),
            linear_color_stop(color.opacity(0.), 1.),
        );
        let trailing = linear_gradient(
            90.,
            linear_color_stop(color.opacity(0.), 0.),
            linear_color_stop(color, 1.),
        );
        let quads = window.painted_quads();
        (
            quads.iter().any(|quad| quad.background == leading),
            quads.iter().any(|quad| quad.background == trailing),
        )
    };
    let unwrapped = window.update(|window, cx| {
        window.draw(cx).clear(cx);
        assert_eq!(fades(window, cx.theme().muted), (false, true));
        window.find("code-block-content").bounds()
    });
    let wrapped = window.update(|window, cx| {
        fixture.update(cx, |fixture, cx| {
            fixture.wrap = true;
            cx.notify();
        });
        window.draw(cx).clear(cx);
        assert_eq!(fades(window, cx.theme().muted), (false, false));
        window.find("code-block-content").bounds()
    });
    assert_eq!(wrapped.size.width, unwrapped.size.width);
    assert!(wrapped.size.height > unwrapped.size.height);

    // Begin before the source text in line 98 and drag through line 101.
    // Neither the gutter nor soft wrapping should add bytes to the selected text.
    let start = point(wrapped.left() + px(4.), wrapped.top() + px(12.));
    let end = point(wrapped.right() - px(7.), wrapped.bottom() - px(6.));
    window.simulate_mouse_move(start, None, Default::default());
    window.simulate_mouse_down(start, MouseButton::Left, Default::default());
    window.simulate_mouse_move(end, MouseButton::Left, Default::default());
    window.simulate_mouse_up(end, MouseButton::Left, Default::default());
    window.simulate_keystrokes("secondary-c");
    assert_eq!(
        window
            .read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some(SOURCE)
    );
}

#[gpui_kit::test]
fn keyboard_copy_button_uses_explicit_value_and_leaves_body_focusable(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (_, window) = cx.add_window_view(|window, cx| {
        let view = cx.new(|_| Fixture { wrap: true });
        Root::new(view, window, cx)
    });
    window.update(|window, cx| {
        window.draw(cx).clear(cx);
        window.focus_next(cx);
        window.draw(cx).clear(cx);
        assert_eq!(window.find("copy-source").focused(), Some(true));
    });
    press_enter(window);
    assert_eq!(
        window
            .read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some(COPY_VALUE)
    );
    window.write_to_clipboard(ClipboardItem::new_string("sentinel".into()));
    window.update(|window, cx| {
        window.focus_next(cx);
        window.draw(cx).clear(cx);
        assert_eq!(window.find("code-block-content").focused(), Some(true));
    });
    window.simulate_keystrokes("secondary-a secondary-c");
    assert_eq!(
        window
            .read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some(SOURCE)
    );
}

fn press_enter(window: &mut VisualTestContext) {
    let enter =
        window.update(|_, cx| Keystroke::parse_with_os("enter", cx.platform_info().os).unwrap());
    window.simulate_event(KeyDownEvent {
        keystroke: enter.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    window.simulate_event(KeyUpEvent { keystroke: enter });
}

struct Floating;

impl Render for Floating {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        CodeBlock::new("floating-snippet")
            .child(CodeBlockContent::text(SOURCE))
            .child(
                CodeBlockActions::new()
                    .child(CodeBlockCopyButton::new("floating-copy", COPY_VALUE)),
            )
    }
}

#[gpui_kit::test]
fn reduced_motion_keeps_floating_copy_reachable_from_code(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.set_reduce_motion(true);
    });
    let (_, window) = cx.add_window_view(|window, cx| {
        let view = cx.new(|_| Floating);
        Root::new(view, window, cx)
    });
    window.update(|window, cx| {
        window.draw(cx).clear(cx);
        window.focus_next(cx);
        window.draw(cx).clear(cx);
        assert_eq!(window.find("code-block-content").focused(), Some(true));
    });
    window.simulate_keystrokes("tab");
    window.update(|window, cx| {
        window.draw(cx).clear(cx);
        let copy = window.find("floating-copy");
        assert_eq!(copy.focused(), Some(true));
        assert!(copy.visible());
        assert_eq!(copy.bounds().size.width, window.rem_size() * 1.5);
        assert_eq!(copy.bounds().size.height, window.rem_size() * 1.5);
    });
    press_enter(window);
    assert_eq!(
        window
            .read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some(COPY_VALUE)
    );
}

struct NumberedLines {
    shortened: bool,
}

impl Render for NumberedLines {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let content = if self.shortened {
            CodeBlockContent::text("替换")
        } else {
            CodeBlockContent::lines([
                CodeBlockLine::new("original"),
                CodeBlockLine::new("").variant(CodeBlockLineVariant::Highlighted),
                CodeBlockLine::new("add-long-line-that-wraps-over-the-viewport")
                    .variant(CodeBlockLineVariant::Added),
                CodeBlockLine::new("删").variant(CodeBlockLineVariant::Removed),
            ])
        };
        div().w(px(160.)).child(
            CodeBlock::new("decorated").child(
                content
                    .start_line(98)
                    .line_numbers(true)
                    .wrap(true)
                    .max_h(px(60.)),
            ),
        )
    }
}

#[gpui_kit::test]
fn bounded_decorated_body_copies_hidden_source_and_clears_replaced_selection(
    cx: &mut TestAppContext,
) {
    cx.update(gpui_kit::init);
    let (view, window) = cx.add_window_view(|_, _| NumberedLines { shortened: false });
    window.update(|window, cx| {
        window.draw(cx).clear(cx);
        let bounds = window.find("code-block-content").bounds();
        assert!(bounds.size.height <= px(60.));
        window.click_at("code-block-content", point(px(10.), px(20.)), cx);
    });
    window.simulate_keystrokes("secondary-a secondary-c");
    assert_eq!(
        window
            .read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some("original\n\nadd-long-line-that-wraps-over-the-viewport\n删")
    );
    window.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.shortened = true;
            cx.notify();
        });
        window.draw(cx).clear(cx);
    });
    window.write_to_clipboard(ClipboardItem::new_string("unchanged".into()));
    window.simulate_keystrokes("secondary-c");
    assert_eq!(
        window
            .read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some("unchanged")
    );
    window.simulate_keystrokes("secondary-a secondary-c");
    assert_eq!(
        window
            .read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some("替换")
    );
}

struct Destructive;

impl Render for Destructive {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        CodeBlock::new("destructive")
            .variant(CodeBlockVariant::Destructive)
            .child(CodeBlockContent::text("An error"))
    }
}

#[gpui_kit::test]
fn destructive_outline_has_no_interior_fill_in_either_theme(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (_, window) = cx.add_window_view(|_, _| Destructive);
    for (mode, fill_alpha, stroke_alpha) in [
        (ThemeMode::Light, 0.05, 0.15),
        (ThemeMode::Dark, 0.10, 0.20),
    ] {
        window.update(|window, cx| {
            Theme::change(mode, Some(window), cx);
            window.draw(cx).clear(cx);
            let danger = cx.theme().danger;
            let quads = window.painted_quads();
            assert!(
                quads
                    .iter()
                    .any(|quad| quad.background.as_solid() == Some(danger.opacity(fill_alpha)))
            );
            let stroke = quads
                .iter()
                .find(|quad| quad.border_color == danger.opacity(stroke_alpha))
                .expect("danger outline");
            assert!(stroke.background.is_transparent());
        });
    }
}
