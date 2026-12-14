use std::{
    cell::Cell,
    f32::consts::{FRAC_PI_2, PI},
    rc::Rc,
};

use gpui_kit::assets::IconName;
use gpui_kit::base::{
    LayoutDirection, LogicalStyledExt as _, StyledExt as _, Transition, transition,
};
use gpui_kit::component::{
    ActiveTheme as _, Colorize as _, FocusableExt as _, Icon, box_shadow,
    button::{Button, ButtonVariants as _},
    v_flex,
};
use gpui_kit::{
    AnyElement, App, Div, ElementId, FocusHandle, InteractiveElement as _, IntoElement,
    ParentElement, Pixels, Radians, RenderOnce, SharedString, StyleRefinement, Styled, Window,
    canvas, div, prelude::FluentBuilder as _, px, relative, rems,
};

use super::{TraceIcon, TraceLine};

type OpenChange = Box<dyn Fn(bool, &mut Window, &mut App)>;

enum Disclosure {
    Local { default_open: bool },
    Controlled { open: bool, on_change: OpenChange },
}

/// A disclosure whose expansion is independent of the line's visual status.
#[derive(IntoElement)]
pub struct TraceCollapsible {
    id: ElementId,
    disclosure: Disclosure,
    trigger: Option<TraceCollapsibleTrigger>,
    content: Option<TraceCollapsibleContent>,
    style: StyleRefinement,
}

impl TraceCollapsible {
    /// Use a stable id for each disclosure in a group.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            disclosure: Disclosure::Local {
                default_open: false,
            },
            trigger: None,
            content: None,
            style: StyleRefinement::default(),
        }
    }

    /// Set the initial local value when this id is first mounted.
    pub fn default_open(mut self, default_open: bool) -> Self {
        self.disclosure = Disclosure::Local { default_open };
        self
    }

    /// Use a host-owned value and request changes through the callback.
    ///
    /// The trigger and content continue to use the supplied value until the
    /// host updates it.
    pub fn open(
        mut self,
        open: bool,
        on_change: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.disclosure = Disclosure::Controlled {
            open,
            on_change: Box::new(on_change),
        };
        self
    }

    pub fn trigger(mut self, trigger: TraceCollapsibleTrigger) -> Self {
        self.trigger = Some(trigger);
        self
    }

    pub fn content(mut self, content: TraceCollapsibleContent) -> Self {
        self.content = Some(content);
        self
    }
}

impl Styled for TraceCollapsible {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for TraceCollapsible {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (open, on_change) = match self.disclosure {
            Disclosure::Local { default_open } => {
                let expanded =
                    window.use_keyed_state((self.id.clone(), "expanded"), cx, |_, _| default_open);
                let open = *expanded.read(cx);
                let on_change: OpenChange = Box::new(move |_, _, cx| {
                    expanded.update(cx, |open, cx| {
                        *open = !*open;
                        cx.notify();
                    });
                });
                (open, on_change)
            }
            Disclosure::Controlled { open, on_change } => (open, on_change),
        };

        v_flex()
            .id(self.id.clone())
            .w_full()
            .min_w_0()
            .items_start()
            .refine_style(&self.style)
            .when_some(self.trigger, |disclosure, trigger| {
                disclosure.child(TriggerButton {
                    id: self.id,
                    trigger,
                    open,
                    on_change,
                })
            })
            .when_some(self.content, |disclosure, content| {
                disclosure.child(DisclosureBody { open, content })
            })
    }
}

#[derive(IntoElement)]
struct DisclosureBody {
    open: bool,
    content: TraceCollapsibleContent,
}

impl RenderOnce for DisclosureBody {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let motion = cx.theme().motion_tokens();
        let progress = transition(
            "trace-height",
            if self.open { 1.0 } else { 0.0 },
            Transition::new(motion.duration_normal).easing(motion.easing_move.clone()),
            window,
            cx,
        );
        let height = window
            .use_keyed_state("trace-measured-height", cx, |_, _| {
                Rc::new(Cell::new(Pixels::ZERO))
            })
            .read(cx)
            .clone();

        let visible_height = height.get() * progress;
        if !self.open {
            // Preserve the layout transition after removing focusable content.
            return div().h(visible_height).into_any_element();
        }

        let content = self.content.inset(window, cx).child(
            canvas(
                move |bounds, _, _| height.set(bounds.size.height),
                |_, _, _, _| {},
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
        );
        // Keep measuring at full height so an interrupted close can reverse
        // from the same height without keeping any interactive child mounted.
        v_flex()
            .w_full()
            .min_w_0()
            .when(progress < 1.0, |body| {
                body.h(visible_height).overflow_hidden()
            })
            .child(content.flex_none())
            .into_any_element()
    }
}

enum TriggerPart {
    Element(AnyElement),
    Line(Box<TraceLine>),
}

/// A Kit button with a chevron and a semantic expanded state.
///
/// Add presentation elements to the trigger and place interactive descendants
/// in [`TraceCollapsibleContent`].
#[derive(Default)]
pub struct TraceCollapsibleTrigger {
    children: Vec<TriggerPart>,
    label: Option<SharedString>,
    focus: Option<FocusHandle>,
    style: StyleRefinement,
}

impl TraceCollapsibleTrigger {
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the announced control name to the visible title of the trace line.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Use a caller-owned focus handle when focus needs to be set or restored.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    /// Add the main trace line and let its error state color the chevron.
    pub fn line(mut self, line: TraceLine) -> Self {
        self.children.push(TriggerPart::Line(Box::new(line)));
        self
    }
}

#[derive(IntoElement)]
struct TriggerButton {
    id: ElementId,
    trigger: TraceCollapsibleTrigger,
    open: bool,
    on_change: OpenChange,
}

impl RenderOnce for TriggerButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            trigger,
            open,
            on_change,
        } = self;
        let theme = cx.theme().semantic_tokens();
        let colors = theme.colors;
        let ring = cx.theme().focus_ring;
        let duration = cx.theme().motion_tokens().duration_fast;
        let closed_angle = if LayoutDirection::global(cx).is_rtl() {
            PI
        } else {
            0.0
        };
        let target = if open { FRAC_PI_2 } else { closed_angle };
        let angle = transition(
            "trace-chevron",
            target,
            Transition::new(duration),
            window,
            cx,
        );
        let hovered = window.use_keyed_state("trace-hovered", cx, |_, _| false);
        let hover = transition(
            "trace-color",
            if *hovered.read(cx) { 1.0 } else { 0.0 },
            Transition::new(duration),
            window,
            cx,
        );
        let color = if hover <= 0.0 {
            colors.muted_foreground
        } else if hover >= 1.0 {
            colors.foreground
        } else {
            colors.foreground.mix_oklab(colors.muted_foreground, hover)
        };
        let error = trigger
            .children
            .iter()
            .any(|part| matches!(part, TriggerPart::Line(line) if line.has_error()));
        let chevron_color = if error { colors.destructive } else { color };
        Button::new((id, "trigger"))
            .text()
            .rounded(theme.radius.lg)
            .min_w_0()
            .max_w_full()
            .cursor_default()
            .group(TraceLine::HOVER_GROUP)
            .when(ring, |button| {
                button.focus_ring(false).focus_visible(|style| {
                    style.shadow(vec![box_shadow(
                        px(0.0),
                        px(0.0),
                        px(0.0),
                        px(3.0),
                        colors.ring.alpha(0.3),
                    )])
                })
            })
            .when_some(trigger.label, Button::accessibility_label)
            .when_some(trigger.focus, |button, focus| button.track_focus(&focus))
            .aria_expanded(open)
            .refine_style(&trigger.style)
            .on_click(move |_, window, cx| on_change(!open, window, cx))
            .on_hover(move |inside, _, cx| {
                hovered.update(cx, |hovered, cx| {
                    *hovered = *inside;
                    cx.notify();
                })
            })
            .child(
                div()
                    .flex_row_dir(cx)
                    .min_w_0()
                    .items_center()
                    .gap_1()
                    .text_color(color)
                    .children(trigger.children.into_iter().map(|part| match part {
                        TriggerPart::Element(element) => element,
                        TriggerPart::Line(line) => {
                            line.into_row(Some(color), cx).into_any_element()
                        }
                    }))
                    .child(
                        TraceIcon::new()
                            .text_color(chevron_color)
                            .child(Icon::from(IconName::ChevronRight).rotate(Radians(angle))),
                    ),
            )
    }
}

impl ParentElement for TraceCollapsibleTrigger {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children
            .extend(elements.into_iter().map(TriggerPart::Element));
    }
}

impl Styled for TraceCollapsibleTrigger {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The inset content of a disclosure. Children may include interactive
/// elements or nested disclosures.
#[derive(IntoElement)]
pub struct TraceCollapsibleContent(Div);

impl TraceCollapsibleContent {
    pub fn new() -> Self {
        Self(v_flex())
    }
}

impl Default for TraceCollapsibleContent {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for TraceCollapsibleContent {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.0.extend(elements);
    }
}

impl Styled for TraceCollapsibleContent {
    fn style(&mut self) -> &mut StyleRefinement {
        self.0.style()
    }
}

impl TraceCollapsibleContent {
    fn inset(mut self, window: &Window, cx: &App) -> Div {
        let style = std::mem::take(self.style());
        let colors = cx.theme().semantic_tokens().colors;
        div().relative().w_full().min_w_0().pt_2().pb_1().child(
            self.0
                .min_w_0()
                .ms(rems(0.5).to_pixels(window.rem_size()) - px(1.0), cx)
                .ps(rems(1.0), cx)
                .pe(rems(0.25), cx)
                .border_s(px(1.0), cx)
                .border_color(colors.border)
                .text_color(colors.muted_foreground)
                .line_height(relative(1.625))
                .refine_style(&style),
        )
    }
}

impl RenderOnce for TraceCollapsibleContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.inset(window, cx)
    }
}
