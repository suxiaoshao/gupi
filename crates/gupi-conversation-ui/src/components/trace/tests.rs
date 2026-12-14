use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

use gpui_kit::component::button::Button;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{Context, FocusHandle, FontWeight, Pixels, Render, TestAppContext, px, rems};

use super::*;

struct Controlled {
    trigger_focus: FocusHandle,
    open: bool,
    requested: Rc<Cell<Option<bool>>>,
}

impl Render for Controlled {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let requested = self.requested.clone();
        TraceCollapsible::new("controlled")
            .open(self.open, move |next, _, _| requested.set(Some(next)))
            .trigger(
                TraceCollapsibleTrigger::new()
                    .track_focus(&self.trigger_focus)
                    .accessibility_label("Details")
                    .line(TraceLine::new().title(TraceTitle::new("Details"))),
            )
            .content(
                TraceCollapsibleContent::new()
                    .child(Button::new("details-action").label("Inspect")),
            )
    }
}

#[gpui_kit::test]
fn controlled_trigger_reports_only_the_hosts_expanded_state(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.set_reduce_motion(true);
    });
    let requested = Rc::new(Cell::new(None));
    let (view, visual) = cx.add_window_view(|_, cx| Controlled {
        trigger_focus: cx.focus_handle(),
        open: false,
        requested: requested.clone(),
    });
    let trigger_id = (ElementId::from("controlled"), "trigger");

    visual.update(|window, cx| {
        view.read(cx).trigger_focus.clone().focus(window, cx);
        window.render_frame(cx);
        let trigger = window.find(trigger_id.clone());
        assert_eq!(trigger.role(), Some(Role::Button));
        assert_eq!(trigger.label(), Some("Details"));

        window.press("enter", cx);
        assert_eq!(requested.get(), Some(true));
        assert_eq!(window.find(trigger_id.clone()).expanded(), Some(false));
        assert!(window.try_find("details-action").is_none());

        view.update(cx, |view, cx| {
            view.open = true;
            cx.notify();
        });
        window.render_frame(cx);
        assert_eq!(window.find(trigger_id.clone()).expanded(), Some(true));
        assert!(window.find("details-action").visible());

        window.press("space", cx);
        assert_eq!(requested.get(), Some(false));
        assert_eq!(window.find(trigger_id).expanded(), Some(true));
        assert!(window.find("details-action").visible());
    });
}

struct Steps {
    reverse: bool,
    status: Option<TraceStatus>,
}

impl Render for Steps {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let step = |id, title, status| {
            TraceCollapsible::new(id)
                .trigger(
                    TraceCollapsibleTrigger::new()
                        .accessibility_label(title)
                        .line(
                            TraceLine::new()
                                .status(status)
                                .title(TraceTitle::new(title)),
                        ),
                )
                .content(TraceCollapsibleContent::new().child("Step details"))
        };
        let first = step("first", "First check", self.status);
        let second = step("second", "Second check", None);

        if self.reverse {
            Trace::new().child(second).child(first)
        } else {
            Trace::new().child(first).child(second)
        }
    }
}

struct Animated;

impl Render for Animated {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().tab_group().child(
            Trace::new()
                .child(
                    TraceCollapsible::new("animated")
                        .trigger(
                            TraceCollapsibleTrigger::new()
                                .accessibility_label("Details")
                                .line(TraceLine::new().title(TraceTitle::new("Details"))),
                        )
                        .content(
                            TraceCollapsibleContent::new()
                                .child(Button::new("nested").label("Inspect")),
                        ),
                )
                .child(Button::new("following").label("Continue")),
        )
    }
}

#[gpui_kit::test]
fn disclosure_animates_height_without_leaving_closed_content_focusable(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (_, visual) = cx.add_window_view(|_, _| Animated);
    let trigger = (ElementId::from("animated"), "trigger");
    let closed_y = visual.update(|window, cx| {
        window.render_frame(cx);
        window.focus_next(cx);
        window.render_frame(cx);
        assert_eq!(window.find(trigger.clone()).focused(), Some(true));
        let closed_y = window.find("following").bounds().origin.y;
        window.press("enter", cx);
        assert_eq!(window.find(trigger.clone()).expanded(), Some(true));
        assert_eq!(window.find("following").bounds().origin.y, closed_y);
        closed_y
    });
    visual.executor().advance_clock(Duration::from_millis(40));
    let opening_y = visual.update(|window, cx| {
        window.render_frame(cx);
        window.find("following").bounds().origin.y
    });
    visual.executor().advance_clock(Duration::from_millis(200));
    visual.update(|window, cx| {
        window.render_frame(cx);
        let open_y = window.find("following").bounds().origin.y;
        assert!(closed_y < opening_y && opening_y < open_y);
        assert!(window.find("nested").visible());

        window.press("space", cx);
        assert_eq!(window.find(trigger).expanded(), Some(false));
        assert_eq!(window.find("following").bounds().origin.y, open_y);
        assert!(window.try_find("nested").is_none());
        window.focus_next(cx);
        window.render_frame(cx);
        assert_eq!(window.find("following").focused(), Some(true));
    });
    visual.executor().advance_clock(Duration::from_millis(220));
    visual.update(|window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("following").bounds().origin.y, closed_y);
    });
}

#[derive(IntoElement)]
struct ObservedColor(Rc<Cell<Option<Hsla>>>);

impl RenderOnce for ObservedColor {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        self.0.set(Some(window.text_style().color));
        div()
    }
}

struct HoverRows([Rc<Cell<Option<Hsla>>>; 3]);

impl Render for HoverRows {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let line = |id, title, status, color| {
            TraceCollapsible::new(id).trigger(
                TraceCollapsibleTrigger::new()
                    .accessibility_label(title)
                    .line(
                        TraceLine::new()
                            .status(status)
                            .title(TraceTitle::new(title))
                            .child(ObservedColor(color)),
                    ),
            )
        };
        // Leave the initial pointer at the window origin outside the rows.
        div().p_8().child(
            Trace::new()
                .child(line("hover-first", "First", None, self.0[0].clone()))
                .child(line("hover-second", "Second", None, self.0[1].clone()))
                .child(line(
                    "hover-error",
                    "Failed",
                    Some(TraceStatus::Error),
                    self.0[2].clone(),
                )),
        )
    }
}

#[gpui_kit::test]
fn hovering_a_disclosure_emphasizes_only_the_hovered_row(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.set_reduce_motion(true);
    });
    let observed = std::array::from_fn(|_| Rc::new(Cell::new(None)));
    let (_, visual) = cx.add_window_view(|_, _| HoverRows(observed.clone()));
    visual.update(|window, cx| {
        window.render_frame(cx);
        let colors = cx.theme().semantic_tokens().colors;
        let actual = || observed.each_ref().map(|color| color.get());
        let (muted, foreground, error) = (
            Some(colors.muted_foreground),
            Some(colors.foreground),
            Some(colors.destructive),
        );
        assert_eq!(actual(), [muted, muted, error]);
        window.hover((ElementId::from("hover-first"), "trigger"), cx);
        assert_eq!(actual(), [foreground, muted, error]);
        window.hover((ElementId::from("hover-second"), "trigger"), cx);
        assert_eq!(actual(), [muted, foreground, error]);
        window.hover((ElementId::from("hover-error"), "trigger"), cx);
        assert_eq!(actual(), [muted, muted, error]);
    });
}

#[gpui_kit::test]
fn local_disclosure_follows_its_id_when_steps_move_or_change_status(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (view, visual) = cx.add_window_view(|_, _| Steps {
        reverse: false,
        status: None,
    });
    let first_id = (ElementId::from("first"), "trigger");
    let second_id = (ElementId::from("second"), "trigger");

    visual.update(|window, cx| {
        window.render_frame(cx);
        window.click(first_id.clone(), cx);
        assert_eq!(window.find(first_id.clone()).expanded(), Some(true));
        assert_eq!(window.find(second_id.clone()).expanded(), Some(false));

        view.update(cx, |view, cx| {
            view.reverse = true;
            view.status = Some(TraceStatus::Running);
            cx.notify();
        });
        window.render_frame(cx);
        let first = window.find(first_id.clone());
        let second = window.find(second_id.clone());
        assert!(first.bounds().origin.y > second.bounds().origin.y);
        assert_eq!(first.expanded(), Some(true));
        assert_eq!(second.expanded(), Some(false));

        window.click(first_id.clone(), cx);
        assert_eq!(window.find(first_id).expanded(), Some(false));
        assert_eq!(window.find(second_id).expanded(), Some(false));
    });
}

const LONG_TITLE: &str = "正在检查跨平台缩放和辅助功能 · Checking platform accessibility";

struct NarrowLine(bool);

impl Render for NarrowLine {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let width = if self.0 { 9.0 } else { 30.0 };
        let status = self.0.then_some(TraceStatus::Running);
        Trace::new().w(rems(width)).child(
            TraceLine::new()
                .status(status)
                .title(TraceTitle::new(LONG_TITLE).id("check-title"))
                .child(TraceDescription::new("14 / 20").id("check-progress")),
        )
    }
}

#[gpui_kit::test]
fn narrow_running_line_keeps_its_accessible_title_and_visible_metadata(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (view, visual) = cx.add_window_view(|_, _| NarrowLine(false));
    visual.update(|window, cx| {
        window.render_frame(cx);
        let title_width = window.find("check-title").bounds().size.width;
        let progress_width = window.find("check-progress").bounds().size.width;

        view.update(cx, |view, cx| {
            view.0 = true;
            cx.notify();
        });
        window.render_frame(cx);
        let title = window.find("check-title");
        let progress = window.find("check-progress");
        assert_eq!(title.role(), Some(Role::Label));
        assert_eq!(title.label(), Some(LONG_TITLE));
        assert!(title.bounds().size.width < title_width);
        assert_eq!(progress.label(), Some("14 / 20"));
        assert!(progress.visible());
        assert_eq!(progress.bounds().size.width, progress_width);
    });
}

struct ObservedTitle {
    text: Option<&'static str>,
    running: bool,
    width: Pixels,
    rem: Pixels,
    description: bool,
    results: Rc<RefCell<Vec<bool>>>,
}

impl Render for ObservedTitle {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        window.set_rem_size(self.rem);
        let results = self.results.clone();
        Trace::new()
            .w(self.width)
            .when_some(self.text, |trace, text| {
                trace.child(
                    TraceLine::new()
                        .status(self.running.then_some(TraceStatus::Running))
                        .title(
                            TraceTitle::new(text)
                                .id("observed-title")
                                .font_weight(FontWeight::BOLD)
                                .on_truncation_change(move |truncated, _, _| {
                                    results.borrow_mut().push(truncated);
                                }),
                        )
                        .when(self.description, |line| {
                            line.child(TraceDescription::new("14 / 20"))
                        }),
                )
            })
    }
}

#[gpui_kit::test]
fn title_truncation_reports_allocated_width_and_new_mounts(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    for (running, reduce_motion) in [(false, false), (true, false), (true, true)] {
        cx.update(|cx| cx.set_reduce_motion(reduce_motion));
        let results = Rc::new(RefCell::new(Vec::new()));
        let (view, visual) = cx.add_window_view(|_, _| ObservedTitle {
            text: Some(LONG_TITLE),
            running,
            width: px(700.),
            rem: px(16.),
            description: false,
            results: results.clone(),
        });
        let width = visual.update(|window, cx| {
            window.render_frame(cx);
            window.find("observed-title").bounds().size.width + px(4.)
        });
        assert_eq!(*results.borrow(), [false]);

        visual.update(|window, cx| {
            view.update(cx, |view, cx| {
                view.width = width;
                view.description = true;
                cx.notify();
            });
            window.render_frame(cx);
        });
        assert_eq!(*results.borrow(), [false, true]);

        visual.update(|window, cx| window.render_frame(cx));
        assert_eq!(*results.borrow(), [false, true]);

        visual.update(|window, cx| {
            view.update(cx, |view, cx| {
                view.description = false;
                cx.notify();
            });
            window.render_frame(cx);
        });
        assert_eq!(*results.borrow(), [false, true, false]);

        visual.update(|window, cx| {
            view.update(cx, |view, cx| {
                view.rem = px(24.);
                cx.notify();
            });
            window.render_frame(cx);
        });
        assert_eq!(*results.borrow(), [false, true, false, true]);

        for text in [Some("Ready"), Some("Done"), None, Some("Done")] {
            visual.update(|window, cx| {
                view.update(cx, |view, cx| {
                    view.text = text;
                    cx.notify();
                });
                window.render_frame(cx);
            });
        }
        assert_eq!(
            *results.borrow(),
            [false, true, false, true, false, false, false]
        );
    }
}
