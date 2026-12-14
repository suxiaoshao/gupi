//! Run with `cargo run --locked -p gupi-conversation-ui --example conversation_blocks`.
//! The example only initializes GPUI Kit. All inputs are local fixtures.

use gpui_kit::{
    AppContext as _, Context, InteractiveElement as _, IntoElement, ParentElement as _, Render,
    StatefulInteractiveElement as _, Styled as _, Window, WindowOptions,
    assets::Assets,
    component::{ActiveTheme, Icon, IconName, Theme, ThemeMode, h_flex, switch::Switch, v_flex},
};
use gupi_conversation_ui::components::{
    code_block::{
        CodeBlock, CodeBlockActions, CodeBlockContent, CodeBlockCopyButton, CodeBlockFooter,
        CodeBlockHeader, CodeBlockLine, CodeBlockLineVariant, CodeBlockSize, CodeBlockTitle,
        CodeBlockVariant,
    },
    trace::{
        Trace, TraceCollapsible, TraceCollapsibleContent, TraceCollapsibleTrigger,
        TraceDescription, TraceIcon, TraceLine, TraceStatus, TraceTitle,
    },
};

const SOURCE: &str = "pub fn lines(text: &str) -> Vec<&str> {\n\n    // 预览中的行号应当和原始文件始终保持一致。\n    text.lines().filter(|s| !s.is_empty()).collect()\n}\n";
const DIAGNOSTIC: &str = "assertion failed: the parser dropped an empty line between two non-empty lines\nexpected: [\"a\", \"\", \"b\"]\n  actual: [\"a\", \"b\"]\n";

#[derive(Default)]
struct Blocks {
    wrap: bool,
    wrap_result: bool,
    details: bool,
}

impl Blocks {
    fn source(&self) -> CodeBlock {
        let lines = SOURCE.lines().enumerate().map(|(index, text)| {
            let line = CodeBlockLine::new(text);
            match index {
                1 | 2 => line.variant(CodeBlockLineVariant::Highlighted),
                _ => line,
            }
        });
        CodeBlock::new("source")
            .child(
                CodeBlockHeader::new()
                    .child(CodeBlockTitle::new("src/parser.rs"))
                    .child(
                        CodeBlockActions::new().child(
                            CodeBlockCopyButton::new("copy-source", SOURCE)
                                .labels("复制代码", "已复制"),
                        ),
                    ),
            )
            .child(
                CodeBlockContent::lines(lines)
                    .id("source-text")
                    .aria_label("parser.rs")
                    .line_numbers(true)
                    .start_line(98)
                    .wrap(self.wrap),
            )
            .child(CodeBlockFooter::new().child("Rust"))
    }

    fn diagnostic(&self, cx: &Context<Self>) -> CodeBlock {
        let wrap = Switch::new("wrap-result")
            .label("换行")
            .checked(self.wrap_result)
            .on_change(cx.listener(|this, value, _, cx| {
                this.wrap_result = *value;
                cx.notify();
            }));
        let actions = CodeBlockActions::new().child(wrap).child(
            CodeBlockCopyButton::new("copy-result", DIAGNOSTIC).labels("复制结果", "已复制"),
        );
        CodeBlock::new("diagnostic")
            .size(CodeBlockSize::Sm)
            .variant(CodeBlockVariant::Destructive)
            .child(
                CodeBlockHeader::new()
                    .child(CodeBlockTitle::new("断言结果"))
                    .child(actions),
            )
            .child(
                CodeBlockContent::text(DIAGNOSTIC)
                    .id("diagnostic-text")
                    .aria_label("断言结果")
                    .wrap(self.wrap_result),
            )
    }

    fn checks(&self, cx: &Context<Self>) -> Trace {
        let failure = TraceLine::new()
            .status(TraceStatus::Error)
            .child(TraceIcon::new().child(Icon::new(IconName::TriangleAlert)))
            .title(TraceTitle::new("空行检查失败"))
            .child(TraceDescription::new("0.2 s"));
        let details = TraceCollapsible::new("check-lines")
            .open(
                self.details,
                cx.processor(|this, next, _, cx| {
                    this.details = next;
                    cx.notify();
                }),
            )
            .trigger(
                TraceCollapsibleTrigger::new()
                    .accessibility_label("空行检查失败")
                    .child(failure),
            )
            .content(TraceCollapsibleContent::new().child(self.diagnostic(cx)));

        let changes = CodeBlockContent::lines([
            CodeBlockLine::new("text.lines().filter(|s| !s.is_empty()).collect()")
                .variant(CodeBlockLineVariant::Removed),
            CodeBlockLine::new("text.lines().collect()").variant(CodeBlockLineVariant::Added),
        ])
        .wrap(self.wrap);
        let patch = CodeBlock::new("patch")
            .size(CodeBlockSize::Sm)
            .child(changes);
        let change = TraceCollapsible::new("change")
            .trigger(
                TraceCollapsibleTrigger::new()
                    .accessibility_label("建议修改")
                    .child(TraceLine::new().title(TraceTitle::new("建议修改"))),
            )
            .content(TraceCollapsibleContent::new().child(patch));
        Trace::new()
            .child(
                TraceLine::new()
                    .child(TraceIcon::new().child(Icon::new(IconName::CircleCheck)))
                    .title(TraceTitle::new("编译成功")),
            )
            .child(details)
            .child(change)
    }
}

impl Render for Blocks {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let wrap = Switch::new("wrap-source")
            .label("代码换行")
            .checked(self.wrap)
            .on_change(cx.listener(|this, next, _, cx| {
                this.wrap = *next;
                cx.notify();
            }));
        let dark = Switch::new("dark")
            .label("深色")
            .checked(cx.theme().is_dark())
            .on_change(|dark, window, cx| {
                let mode = if *dark {
                    ThemeMode::Dark
                } else {
                    ThemeMode::Light
                };
                Theme::change(mode, Some(window), cx);
            });
        v_flex()
            .id("blocks")
            .size_full()
            .overflow_y_scroll()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child(
                v_flex()
                    .w_full()
                    .min_w_0()
                    .flex_none()
                    .p_5()
                    .gap_4()
                    .child(h_flex().gap_4().child(wrap).child(dark))
                    .child(self.source())
                    .child(self.checks(cx)),
            )
    }
}

fn main() {
    gpui_kit::application().with_assets(Assets).run(|cx| {
        gpui_kit::init(cx);
        let open = gpui_kit::open_window(WindowOptions::default(), cx, |_, cx| {
            cx.new(|_| Blocks::default())
        });
        cx.spawn(async move |cx| {
            open.await.expect("open component example");
            cx.update(|cx| cx.activate(true));
        })
        .detach();
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::{ElementId, TestAppContext, component::Root, px, size, test::TestWindowExt};

    #[gpui_kit::test]
    fn nested_code_actions_leave_both_steps_open(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let (_, visual) = cx.add_window_view(|window, cx| {
            let view = cx.new(|_| Blocks::default());
            Root::new(view, window, cx)
        });
        visual.simulate_resize(size(px(480.), px(900.)));
        visual.run_until_parked();
        visual.update(|window, cx| {
            window.render_frame(cx);
            assert!(window.try_find("copy-result").is_none());
            window.click((ElementId::from("check-lines"), "trigger"), cx);
            window.click((ElementId::from("change"), "trigger"), cx);
            let source = window.find("source-text").bounds();
            let result = window.find("diagnostic-text").bounds();
            window.click("wrap-result", cx);
            assert!(window.find("diagnostic-text").bounds().size.height > result.size.height);
            assert_eq!(window.find("source-text").bounds(), source);
            window.click("dark", cx);
            window.click("copy-result", cx);
            assert_eq!(
                cx.read_from_clipboard()
                    .and_then(|item| item.text())
                    .as_deref(),
                Some(DIAGNOSTIC)
            );
            assert_eq!(window.find("wrap-result").checked(), Some(true));
            assert!(window.find("copy-result").visible());
            assert_eq!(
                window
                    .find((ElementId::from("change"), "trigger"))
                    .expanded(),
                Some(true)
            );
        });
    }
}
