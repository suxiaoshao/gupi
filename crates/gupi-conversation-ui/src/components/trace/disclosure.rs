use std::f32::consts::{FRAC_PI_2, PI};

use gpui_kit::assets::IconName;
use gpui_kit::base::{LayoutDirection, LogicalStyledExt as _, StyledExt as _, spring};
use gpui_kit::component::{
    ActiveTheme as _, Icon,
    button::{Button, ButtonVariants as _},
    collapsible::Collapsible,
    v_flex,
};
use gpui_kit::{
    AnyElement, App, Div, ElementId, FocusHandle, InteractiveElement as _, IntoElement,
    ParentElement, Radians, RenderOnce, SharedString, StyleRefinement, Styled, Window, div,
    prelude::FluentBuilder as _, px, relative, rems,
};

use super::{TRIGGER_HOVER_GROUP, TraceIcon};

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

        let body = Collapsible::new()
            .w_full()
            .min_w_0()
            .items_start()
            .open(open)
            .when_some(self.trigger, |body, trigger| {
                body.child(trigger.button(self.id.clone(), open, on_change, window, cx))
            })
            .when_some(self.content, Collapsible::content);

        div()
            .id(self.id)
            .flex()
            .w_full()
            .min_w_0()
            .refine_style(&self.style)
            .child(body)
    }
}

/// A Kit button with a chevron and a semantic expanded state.
///
/// Add presentation elements to the trigger and place interactive descendants
/// in [`TraceCollapsibleContent`].
#[derive(Default)]
pub struct TraceCollapsibleTrigger {
    children: Vec<AnyElement>,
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

    fn button(
        self,
        id: ElementId,
        open: bool,
        on_change: OpenChange,
        window: &mut Window,
        cx: &mut App,
    ) -> Button {
        let theme = cx.theme();
        let colors = theme.semantic_tokens().colors;
        let closed_angle = if LayoutDirection::global(cx).is_rtl() {
            PI
        } else {
            0.0
        };
        let target = if open { FRAC_PI_2 } else { closed_angle };
        let angle = spring(
            (id.clone(), "chevron"),
            target,
            theme.motion_tokens().spring_control,
            window,
            cx,
        );
        Button::new((id, "trigger"))
            .text()
            .min_w_0()
            .max_w_full()
            .cursor_default()
            .group(TRIGGER_HOVER_GROUP)
            .text_color(colors.muted_foreground)
            .when_some(self.label, Button::accessibility_label)
            .when_some(self.focus, |button, focus| button.track_focus(&focus))
            .aria_expanded(open)
            .refine_style(&self.style)
            .on_click(move |_, window, cx| on_change(!open, window, cx))
            .child(
                div()
                    .flex_row_dir(cx)
                    .min_w_0()
                    .items_center()
                    .gap_1()
                    .children(self.children)
                    .child(
                        TraceIcon::new()
                            .child(Icon::from(IconName::ChevronRight).rotate(Radians(angle))),
                    ),
            )
    }
}

impl ParentElement for TraceCollapsibleTrigger {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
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

impl RenderOnce for TraceCollapsibleContent {
    fn render(mut self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let style = std::mem::take(self.style());
        let colors = cx.theme().semantic_tokens().colors;
        div().w_full().min_w_0().mt_2().mb_1().child(
            self.0
                .min_w_0()
                .ms(rems(0.5), cx)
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
