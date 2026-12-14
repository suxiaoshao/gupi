//! Run with `nix develop -c cargo run --locked -p gupi-conversation-ui --example conversation_blocks`.
//! Rhea previews adapted from shadcn/ui's code-block-demo and trace-demo (c666d3cf).
//! Replay uses only local data. No commands run and no model is contacted.
// MIT License
//
// Copyright (c) 2023 shadcn
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE.

use std::{sync::LazyLock, time::Duration};

use gpui_kit::{
    App, AppContext as _, Bounds, Context, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, StatefulInteractiveElement as _, Styled as _, Window, WindowBounds,
    WindowOptions,
    assets::{AllAssets, IconName},
    component::{
        ActiveTheme, Icon, Sizable, Theme, ThemeMode, WindowExt as _,
        button::{Button, ButtonVariants as _},
        h_flex,
        notification::Notification,
        spinner::Spinner,
        v_flex,
    },
    div,
    prelude::FluentBuilder as _,
    px, relative, rems, size,
};
use gupi_conversation_ui::components::{
    code_block::{
        CodeBlock, CodeBlockActions, CodeBlockContent, CodeBlockCopyButton, CodeBlockHeader,
        CodeBlockLine, CodeBlockLineVariant, CodeBlockSize, CodeBlockTitle, CodeBlockVariant,
    },
    trace::{
        Trace, TraceCollapsible, TraceCollapsibleContent, TraceCollapsibleTrigger, TraceIcon,
        TraceLine, TraceStatus, TraceTitle,
    },
};

const FILE: &str = "app/api/chat/route.ts";
// Pre-tokenized TypeScript from the shadcn/ui preview. Both rendered lines and
// the raw copy/download value come from this fixture, without a JS runtime.
#[derive(Clone, Copy)]
enum Token {
    Keyword,
    Plain,
    Literal,
    Function,
    Parameter,
    Binding,
}

impl Token {
    // Shiki's github-light / github-dark syntax themes, scoped to this fixture.
    fn style(self, dark: bool) -> gpui_kit::HighlightStyle {
        let (day, night) = match self {
            Self::Keyword => (0xD73A49, 0xF97583),
            Self::Plain => (0x24292E, 0xE1E4E8),
            Self::Literal => (0x032F62, 0x9ECBFF),
            Self::Function => (0x6F42C1, 0xB392F0),
            Self::Parameter => (0xE36209, 0xFFAB70),
            Self::Binding => (0x005CC5, 0x79B8FF),
        };
        gpui_kit::HighlightStyle {
            color: Some(gpui_kit::rgb(if dark { night } else { day }).into()),
            ..Default::default()
        }
    }
}

const SNIPPET: &[&[(Token, &str)]] = {
    use Token::*;
    &[
        &[
            (Keyword, "import"),
            (Plain, " { streamText } "),
            (Keyword, "from"),
            (Plain, " "),
            (Literal, "\"ai\""),
        ],
        &[],
        &[
            (Keyword, "export"),
            (Plain, " "),
            (Keyword, "async"),
            (Plain, " "),
            (Keyword, "function"),
            (Plain, " "),
            (Function, "POST"),
            (Plain, "("),
            (Parameter, "request"),
            (Keyword, ":"),
            (Plain, " "),
            (Function, "Request"),
            (Plain, ") {"),
        ],
        &[
            (Plain, "  "),
            (Keyword, "const"),
            (Plain, " { "),
            (Binding, "messages"),
            (Plain, " } "),
            (Keyword, "="),
            (Plain, " "),
            (Keyword, "await"),
            (Plain, " request."),
            (Function, "json"),
            (Plain, "()"),
        ],
        &[],
        &[
            (Plain, "  "),
            (Keyword, "const"),
            (Plain, " "),
            (Binding, "result"),
            (Plain, " "),
            (Keyword, "="),
            (Plain, " "),
            (Function, "streamText"),
            (Plain, "({"),
        ],
        &[
            (Plain, "    model: "),
            (Literal, "\"anthropic/claude-sonnet-4.5\""),
            (Plain, ","),
        ],
        &[
            (Plain, "    system: "),
            (
                Literal,
                "\"You are a helpful assistant. Answer in one short paragraph.\"",
            ),
            (Plain, ","),
        ],
        &[(Plain, "    messages,")],
        &[(Plain, "  })")],
        &[],
        &[
            (Plain, "  "),
            (Keyword, "return"),
            (Plain, " result."),
            (Function, "toUIMessageStreamResponse"),
            (Plain, "()"),
        ],
        &[(Plain, "}")],
    ]
};

static SOURCE: LazyLock<String> = LazyLock::new(|| {
    SNIPPET
        .iter()
        .map(|line| line.iter().map(|(_, text)| *text).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
});

const QUESTION: &str = "Why does pnpm install fail in CI?";
const THOUGHT: &str = "CI installs with a frozen lockfile, so the install stops when package.json and pnpm-lock.yaml disagree. I should check what the last commit changed, then reproduce the install.";
const ANSWER: &str = "The last commit bumped a version in package.json without updating pnpm-lock.yaml, so the frozen install fails. Run pnpm install locally and commit the lockfile.";
const SOURCES: [(&str, &str); 2] = [
    (
        "pnpm install | pnpm.io",
        "https://pnpm.io/cli/install#--frozen-lockfile",
    ),
    (
        "Continuous Integration | pnpm.io",
        "https://pnpm.io/continuous-integration",
    ),
];

#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
enum Stage {
    Thinking,
    Version,
    Diff,
    Install,
    Sources,
    Answer,
    #[default]
    Done,
}

#[derive(Default)]
struct Blocks {
    wrap: bool,
    stage: Stage,
    thought_open: Option<bool>,
    revealed: usize,
}

fn source_lines(cx: &App) -> impl Iterator<Item = CodeBlockLine> {
    let dark = cx.theme().is_dark();
    SOURCE
        .lines()
        .zip(SNIPPET)
        .enumerate()
        .map(move |(index, (text, tokens))| {
            let mut offset = 0;
            let spans = tokens.iter().map(|(token, value)| {
                let start = offset;
                offset += value.len();
                (start..offset, token.style(dark))
            });
            let line = CodeBlockLine::new(text).highlights(spans);
            if (5..=9).contains(&index) {
                line.variant(CodeBlockLineVariant::Highlighted)
            } else {
                line
            }
        })
}

impl Blocks {
    fn save(&mut self, _: &gpui_kit::ClickEvent, window: &mut Window, cx: &mut Context<Self>) {
        let directory = std::env::home_dir().unwrap_or_default();
        let selection = cx.prompt_for_new_path(&directory, Some("route.ts"));
        cx.spawn_in(window, async move |view, cx| {
            let result = match selection.await {
                Ok(Ok(Some(path))) => cx
                    .background_spawn(async move { std::fs::write(path, SOURCE.as_str()) })
                    .await
                    .map_err(|e| e.to_string()),
                Ok(Ok(None)) | Err(_) => return,
                Ok(Err(error)) => Err(error.to_string()),
            };
            if let Err(error) = result {
                let _ = view.update_in(cx, |_, window, cx| {
                    window.push_notification(
                        Notification::error(format!("Could not save route.ts. {error}")),
                        cx,
                    );
                });
            }
        })
        .detach();
    }

    fn source(&self, cx: &Context<Self>) -> CodeBlock {
        let wrap = CodeBlockActions::icon_button("wrap", IconName::TextWrap, cx)
            .accessibility_label("Wrap lines")
            .tooltip("Wrap lines")
            .toggled(self.wrap)
            .when(self.wrap, |b| b.text_color(cx.theme().foreground))
            .on_click(cx.listener(|this, _, _, cx| {
                this.wrap = !this.wrap;
                cx.notify();
            }));
        let download = CodeBlockActions::icon_button("download", IconName::Download, cx)
            .accessibility_label("Download")
            .tooltip("Download")
            .on_click(cx.listener(Self::save));
        CodeBlock::new("source")
            .child(
                CodeBlockHeader::new()
                    .child(
                        CodeBlockTitle::custom(Icon::new(IconName::FileCode).size_4())
                            .child(div().min_w_0().truncate().child(FILE)),
                    )
                    .child(CodeBlockActions::new().child(wrap).child(download).child(
                        CodeBlockCopyButton::new("copy", SOURCE.as_str()).labels("Copy", "Copied"),
                    )),
            )
            .child(
                CodeBlockContent::lines(source_lines(cx))
                    .id("source-text")
                    .aria_label(FILE)
                    .line_numbers(true)
                    .wrap(self.wrap),
            )
    }

    fn replay(&mut self, _: &gpui_kit::ClickEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.thought_open = None;
        self.stage = Stage::Thinking;
        self.revealed = 0;
        cx.notify();
        cx.spawn(async move |view, cx| {
            for (stage, delay) in [
                (Stage::Thinking, 40),
                (Stage::Version, 700),
                (Stage::Diff, 900),
                (Stage::Install, 1200),
                (Stage::Sources, 1000),
                (Stage::Answer, 20),
            ] {
                let text = match stage {
                    Stage::Thinking => THOUGHT,
                    Stage::Answer => ANSWER,
                    _ => "",
                };
                for end in text.match_indices(' ').map(|(i, _)| i).chain([text.len()]) {
                    if view
                        .update(cx, |this, cx| {
                            this.stage = stage;
                            this.revealed = end;
                            cx.notify();
                        })
                        .is_err()
                    {
                        return;
                    }
                    cx.background_executor()
                        .timer(Duration::from_millis(delay))
                        .await;
                }
            }
            let _ = view.update(cx, |this, cx| {
                this.stage = Stage::Done;
                cx.notify();
            });
        })
        .detach();
    }

    fn trace(&self, cx: &Context<Self>) -> Trace {
        let thinking = self.stage == Stage::Thinking;
        let title = if thinking {
            "Thinking"
        } else {
            "Thought for 5s"
        };
        let thought = TraceCollapsible::new("thought")
            .open(
                self.thought_open.unwrap_or(thinking),
                cx.processor(|this, open, _, cx| {
                    this.thought_open = Some(open);
                    cx.notify();
                }),
            )
            .trigger(trigger(title, line(title, IconName::CircleCheck, thinking)))
            .content(TraceCollapsibleContent::new().child(if thinking {
                &THOUGHT[..self.revealed]
            } else {
                THOUGHT
            }));
        let mut trace = Trace::new().child(thought);
        for (stage, id, command, output) in [
            (Stage::Version, "version", "pnpm --version", "10.18.0"),
            (
                Stage::Diff,
                "diff",
                "git diff --stat HEAD~1 -- package.json pnpm-lock.yaml",
                " package.json | 2 +-\n 1 file changed, 1 insertion(+), 1 deletion(-)",
            ),
            (
                Stage::Install,
                "install",
                "pnpm install --frozen-lockfile",
                r#"ERR_PNPM_OUTDATED_LOCKFILE  Cannot install with "frozen-lockfile" because pnpm-lock.yaml is not up to date with package.json"#,
            ),
        ] {
            if self.stage < stage {
                break;
            }
            if self.stage == stage {
                trace = trace.child(line(
                    format!("Running {command}"),
                    IconName::CircleCheck,
                    true,
                ));
                break;
            }
            let failed = stage == Stage::Install;
            let title = if failed {
                format!("Failed to run {command}")
            } else {
                format!("Ran {command}")
            };
            let row = if failed {
                line(title.clone(), IconName::CircleAlert, false).status(TraceStatus::Error)
            } else {
                line(title.clone(), IconName::CircleCheck, false)
            };
            let block = CodeBlock::new((gpui_kit::ElementId::from(id), "output"))
                .size(CodeBlockSize::Sm)
                .variant(if failed {
                    CodeBlockVariant::Destructive
                } else {
                    CodeBlockVariant::Default
                })
                .child(
                    CodeBlockContent::text(output)
                        .id((gpui_kit::ElementId::from(id), "text"))
                        .aria_label(command)
                        .wrap(true)
                        .max_h(rems(16.)),
                );
            trace = trace.child(
                TraceCollapsible::new(id)
                    .default_open(stage == Stage::Diff)
                    .trigger(trigger(title, row))
                    .content(TraceCollapsibleContent::new().child(block)),
            );
        }
        if self.stage >= Stage::Sources {
            let running = self.stage == Stage::Sources;
            let title = if running {
                "Using 2 sources"
            } else {
                "Used 2 sources"
            };
            let links = SOURCES.map(|(label, url)| {
                Button::new(url)
                    .text()
                    .group(TraceLine::HOVER_GROUP)
                    .self_start()
                    .max_w_full()
                    .cursor_pointer()
                    .accessibility_label(format!("{label} (opens in browser)"))
                    .on_click(move |_, _, cx| cx.open_url(url))
                    .child(
                        line(label, IconName::Globe, false).child(
                            TraceIcon::new()
                                .ml(rems(-0.25))
                                .child(IconName::ArrowUpRight),
                        ),
                    )
            });
            trace = trace.child(
                TraceCollapsible::new("sources")
                    .trigger(trigger(title, line(title, IconName::Globe, running)))
                    .content(TraceCollapsibleContent::new().child(Trace::new().children(links))),
            );
        }
        trace
    }

    fn conversation(&self, cx: &Context<Self>) -> impl IntoElement {
        v_flex()
            .w_full()
            .min_w_0()
            .max_w(rems(24.))
            .gap_4()
            .py_6()
            .text_sm()
            .line_height(relative(20. / 14.))
            .child(
                div()
                    .ml_auto()
                    .max_w(relative(0.8))
                    .rounded(rems(1.375))
                    .bg(cx.theme().muted)
                    .border_1()
                    .border_color(cx.theme().transparent)
                    .px_3()
                    .py_2p5()
                    .line_height(relative(1.625))
                    .child(QUESTION),
            )
            .child(self.trace(cx))
            .when(self.stage >= Stage::Answer, |column| {
                column.child(if self.stage == Stage::Done {
                    ANSWER
                } else {
                    &ANSWER[..self.revealed]
                })
            })
            .when(self.stage == Stage::Done, |column| {
                column.child(
                    Button::new("replay")
                        .outline()
                        .small()
                        .self_start()
                        .rounded(px(18.))
                        .h_7()
                        .px_3()
                        .label("Replay")
                        .on_click(cx.listener(Self::replay)),
                )
            })
    }
}

fn line(title: impl Into<gpui_kit::SharedString>, icon: IconName, running: bool) -> TraceLine {
    let icon = if running {
        TraceIcon::new().child(Spinner::new().small())
    } else {
        TraceIcon::new().child(icon)
    };
    let mut row = TraceLine::new().child(icon).title(TraceTitle::new(title));
    if running {
        row = row.status(TraceStatus::Running);
    }
    row
}

fn trigger(title: impl Into<gpui_kit::SharedString>, row: TraceLine) -> TraceCollapsibleTrigger {
    TraceCollapsibleTrigger::new()
        .accessibility_label(title)
        .line(row)
}

impl Render for Blocks {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let wide = window.viewport_size().width >= window.rem_size() * 62.;
        let theme = Button::new("theme")
            .ghost()
            .small()
            .accessibility_label("Toggle theme")
            .tooltip("Toggle theme")
            .icon(Icon::new(if cx.theme().is_dark() {
                IconName::Sun
            } else {
                IconName::Moon
            }))
            .on_click(|_, window, cx| {
                let mode = if cx.theme().is_dark() {
                    ThemeMode::Light
                } else {
                    ThemeMode::Dark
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
                    .items_center()
                    .child(h_flex().w_full().justify_end().child(theme))
                    .child(
                        div()
                            .flex()
                            .w_full()
                            .min_w_0()
                            .gap_8()
                            .when(wide, |d| d.flex_row().justify_center().items_start())
                            .when(!wide, |d| d.flex_col().items_center())
                            .child(
                                v_flex()
                                    .w_full()
                                    .max_w(rems(32.))
                                    .min_w_0()
                                    .child(self.source(cx)),
                            )
                            .child(self.conversation(cx)),
                    ),
            )
    }
}

fn main() {
    gpui_kit::application().with_assets(AllAssets).run(|cx| {
        gpui_kit::init(cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(1080.), px(680.)),
                cx,
            ))),
            ..Default::default()
        };
        let open = gpui_kit::open_window(options, cx, |_, cx| cx.new(|_| Blocks::default()));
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
    use gpui_kit::{ElementId, TestAppContext, component::Root, test::TestWindowExt};

    #[gpui_kit::test]
    fn source_actions_preserve_open_steps_and_replay_restores_the_demo(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            cx.set_reduce_motion(true);
        });
        let (_, visual) = cx.add_window_view(|window, cx| {
            let view = cx.new(|_| Blocks::default());
            Root::new(view, window, cx)
        });
        let trigger = |id: &'static str| (ElementId::from(id), "trigger");
        visual.simulate_resize(size(px(1080.), px(860.)));
        visual.run_until_parked();
        visual.update(|window, cx| {
            window.render_frame(cx);
            assert_eq!(window.find(trigger("diff")).expanded(), Some(true));
            assert_eq!(window.find(trigger("install")).expanded(), Some(false));
            window.click(trigger("install"), cx);
            let source = window.find("source-text").bounds();
            window.click("wrap", cx);
            assert!(window.find("source-text").bounds().size.height > source.size.height);
            window.click("theme", cx);
            window.click("copy", cx);
            assert_eq!(
                cx.read_from_clipboard()
                    .and_then(|item| item.text())
                    .as_deref(),
                Some(SOURCE.as_str())
            );
            window.click("download", cx);
        });
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("route.ts");
        visual.simulate_new_path_selection(|_| Some(path.clone()));
        visual.run_until_parked();
        assert_eq!(std::fs::read_to_string(path).unwrap(), SOURCE.as_str());
        visual.update(|window, cx| {
            window.click((ElementId::from("diff"), "text"), cx);
            for id in ["diff", "install"] {
                assert_eq!(window.find(trigger(id)).expanded(), Some(true));
            }
            window.click("replay", cx);
            assert!(window.try_find("replay").is_none());
            assert!(window.try_find(trigger("diff")).is_none());
        });
        visual.run_until_parked();
        visual.executor().advance_clock(Duration::from_secs(12));
        visual.run_until_parked();
        visual.update(|window, cx| {
            window.render_frame(cx);
            assert!(window.find("replay").visible());
            assert_eq!(window.find(trigger("diff")).expanded(), Some(true));
            assert_eq!(window.find(trigger("install")).expanded(), Some(false));
        });
    }
}
