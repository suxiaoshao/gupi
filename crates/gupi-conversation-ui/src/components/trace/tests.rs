use std::{cell::Cell, rc::Rc};

use gpui_kit::component::button::Button;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{Context, FocusHandle, Render, TestAppContext, rems};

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
                    .child(TraceLine::new().title(TraceTitle::new("Details"))),
            )
            .content(
                TraceCollapsibleContent::new()
                    .child(Button::new("details-action").label("Inspect")),
            )
    }
}

#[gpui_kit::test]
fn controlled_trigger_reports_only_the_hosts_expanded_state(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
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
                        .child(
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
