//! Composable, read-only code display with independent scrolling and copying.

mod content;
mod layout;

pub use content::{CodeBlockContent, CodeBlockLine, CodeBlockLineVariant};

use gpui_kit::component::{
    ActiveTheme as _, Icon, IconName, Sizable as _,
    button::{Button, ButtonCustomVariant, ButtonVariants as _},
};
use gpui_kit::{
    base::{
        StyledExt as _,
        motion::{Transition, transition},
    },
    prelude::*,
    *,
};
use std::{rc::Rc, time::Duration};

/// The density of a code block and its parts.
#[derive(Clone, Copy, Default)]
pub enum CodeBlockSize {
    #[default]
    Default,
    Sm,
}

impl CodeBlockSize {
    fn padding(self) -> Rems {
        rems(match self {
            Self::Default => 1.,
            Self::Sm => 0.75,
        })
    }

    fn text_size(self) -> Rems {
        rems(match self {
            Self::Default => 0.875,
            Self::Sm => 0.75,
        })
    }

    fn radius(self) -> Rems {
        rems(match self {
            Self::Default => 1.125,
            Self::Sm => 0.875,
        })
    }

    fn content_top(self, has_header: bool) -> Rems {
        if has_header {
            rems(match self {
                Self::Default => 0.5,
                Self::Sm => 0.375,
            })
        } else {
            self.padding()
        }
    }

    fn floating_inset(self) -> Rems {
        rems(match self {
            Self::Default => 0.75,
            Self::Sm => 0.5,
        })
    }
}

/// The surface tone, independent of density and line variants.
#[derive(Clone, Copy, Default)]
pub enum CodeBlockVariant {
    #[default]
    Default,
    Destructive,
}

/// Parts that participate in the root's density and placement.
pub enum CodeBlockPart {
    Header(CodeBlockHeader),
    Content(CodeBlockContent),
    Actions(CodeBlockActions),
    Footer(CodeBlockFooter),
    Custom(AnyElement),
}

macro_rules! slot {
    ($name:ident, $slot:ident, $base:expr) => {
        #[derive(Default, IntoElement)]
        pub struct $name {
            children: Vec<AnyElement>,
            style: StyleRefinement,
        }

        impl $name {
            pub fn new() -> Self {
                Self::default()
            }

            fn into_row(self) -> Div {
                let mut row = $base;
                row.style().refine(&self.style);
                row.children(self.children)
            }
        }

        impl ParentElement for $name {
            fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
                self.children.extend(elements);
            }
        }

        impl Styled for $name {
            fn style(&mut self) -> &mut StyleRefinement {
                &mut self.style
            }
        }

        impl RenderOnce for $name {
            fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
                self.into_row()
            }
        }

        impl From<$name> for CodeBlockPart {
            fn from(part: $name) -> Self {
                Self::$slot(part)
            }
        }
    };
}

slot!(
    CodeBlockHeader,
    Header,
    div().h_flex().min_w_0().flex_shrink_0().gap_2()
);
slot!(
    CodeBlockActions,
    Actions,
    div()
        .h_flex()
        .ml_auto()
        .my(-rems(0.25))
        .mr(-rems(0.375))
        .flex_shrink_0()
        .gap_1()
);
slot!(
    CodeBlockFooter,
    Footer,
    div().h_flex().min_w_0().flex_shrink_0().gap_2()
);

impl CodeBlockActions {
    /// A compact Rhea action button. The caller sets its label and behavior.
    pub fn icon_button(id: impl Into<ElementId>, icon: impl Into<Icon>, cx: &App) -> Button {
        let theme = cx.theme();
        let foreground = theme.foreground;
        let hover_opacity = if theme.is_dark() { 0.10 } else { 0.05 };
        let variant = ButtonCustomVariant::new(cx)
            .foreground(theme.muted_foreground)
            .hover_foreground(foreground)
            .hover(foreground.opacity(hover_opacity))
            .active(foreground.opacity(hover_opacity * 2.));
        Styled::rounded(
            Button::new(id)
                .custom(variant)
                .xsmall()
                .size(rems(1.5))
                .icon(icon.into().size(rems(0.75))),
            rems(0.75),
        )
    }

    fn into_floating_row(self, background: Hsla, outline: Hsla) -> Div {
        let mut row = div().h_flex().flex_shrink_0().gap_1();
        row.style().refine(&self.style);
        row.children(self.children.into_iter().map(|child| {
            outlined(
                div().rounded(rems(0.75)).bg(background).child(child),
                outline,
                px(1.),
            )
        }))
    }
}

// A drop shadow covers the interior even with zero blur. Transparent code
// surfaces need a hollow stroke that does not change the host color below them.
fn outlined(mut surface: impl Styled + IntoElement, color: Hsla, width: Pixels) -> Outlined {
    let mut radii = Corners::default();
    radii.refine(&surface.style().corner_radii);
    Outlined {
        child: surface.into_any_element(),
        color,
        width,
        radii,
    }
}

struct Outlined {
    child: AnyElement,
    color: Hsla,
    width: Pixels,
    radii: Corners<AbsoluteLength>,
}

impl Element for Outlined {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        window.paint_quad(quad(
            bounds.dilate(self.width),
            self.radii
                .to_pixels(window.rem_size())
                .map(|radius| *radius + self.width),
            transparent_black(),
            Edges::all(self.width),
            self.color,
            BorderStyle::default(),
        ));
        self.child.paint(window, cx);
    }
}

impl From<CodeBlockContent> for CodeBlockPart {
    fn from(part: CodeBlockContent) -> Self {
        Self::Content(part)
    }
}

/// A single-line title region. Custom elements may be placed before or after its text.
#[derive(IntoElement)]
pub struct CodeBlockTitle {
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl CodeBlockTitle {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self::custom(div().min_w_0().truncate().child(title.into()))
    }

    pub fn custom(element: impl IntoElement) -> Self {
        Self {
            children: vec![element.into_any_element()],
            style: StyleRefinement::default(),
        }
    }
}

impl ParentElement for CodeBlockTitle {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for CodeBlockTitle {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for CodeBlockTitle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let inherited = window.text_style().color;
        let theme = cx.theme();
        let color = if inherited == theme.muted_foreground {
            theme.foreground
        } else {
            inherited
        };
        let mut title = div()
            .h_flex()
            .min_w_0()
            .overflow_hidden()
            .gap_1p5()
            .font_medium()
            .text_color(color);
        title.style().refine(&self.style);
        title.children(self.children)
    }
}

/// A code surface with optional title, actions, content and footer.
#[derive(IntoElement)]
pub struct CodeBlock {
    id: ElementId,
    size: CodeBlockSize,
    variant: CodeBlockVariant,
    parts: Vec<CodeBlockPart>,
    style: StyleRefinement,
    show_floating_actions: bool,
}

impl CodeBlock {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            size: CodeBlockSize::Default,
            variant: CodeBlockVariant::Default,
            parts: Vec::new(),
            style: StyleRefinement::default(),
            show_floating_actions: false,
        }
    }

    pub fn size(mut self, size: CodeBlockSize) -> Self {
        self.size = size;
        self
    }

    pub fn variant(mut self, variant: CodeBlockVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Keep floating actions visible on a surface that uses a coarse pointer.
    pub fn show_floating_actions(mut self, show: bool) -> Self {
        self.show_floating_actions = show;
        self
    }

    pub fn child(mut self, part: impl Into<CodeBlockPart>) -> Self {
        self.parts.push(part.into());
        self
    }

    pub fn custom_child(self, element: impl IntoElement) -> Self {
        self.child(CodeBlockPart::Custom(element.into_any_element()))
    }
}

impl Styled for CodeBlock {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

struct BlockInteraction {
    focus: FocusHandle,
    hovered: bool,
}

impl RenderOnce for CodeBlock {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let interaction =
            window.use_keyed_state((self.id.clone(), "code-block-interaction"), cx, |_, cx| {
                BlockInteraction {
                    focus: cx.focus_handle().tab_stop(false),
                    hovered: false,
                }
            });
        let focus = interaction.read(cx).focus.clone();
        let body_focused =
            window.with_element_namespace((self.id.clone(), "body-focus"), |window| {
                self.parts
                    .iter_mut()
                    .fold(false, |focused, part| match part {
                        CodeBlockPart::Content(content) => {
                            content.track_block_focus(window, cx) || focused
                        }
                        _ => focused,
                    })
            });
        let keyboard_focus = body_focused && window.last_input_was_keyboard();
        let has_floating = self.parts.iter().any(
            |part| matches!(part, CodeBlockPart::Actions(actions) if !actions.children.is_empty()),
        );
        let opacity = if has_floating {
            let reveal = interaction.read(cx).hovered
                || focus.contains_focused(window, cx)
                || self.show_floating_actions
                || gpui_kit::is_mobile()
                || window.last_input_was_touch();
            let motion = &cx.theme().motion;
            let policy = Transition::new(motion.duration_fast).easing(motion.easing_move.clone());
            transition(
                (self.id.clone(), "floating-code-actions"),
                if reveal { 1_f32 } else { 0_f32 },
                policy,
                window,
                cx,
            )
        } else {
            1.
        };
        let theme = cx.theme();
        let padding = self.size.padding();
        let destructive = matches!(self.variant, CodeBlockVariant::Destructive);
        let dark = theme.is_dark();
        let (foreground, header, background, outline) = if destructive {
            (
                theme.danger,
                theme.danger,
                theme.danger.opacity(if dark { 0.10 } else { 0.05 }),
                theme.danger.opacity(if dark { 0.20 } else { 0.15 }),
            )
        } else {
            (
                theme.foreground,
                theme.muted_foreground,
                theme.muted,
                theme.foreground.opacity(if dark { 0.10 } else { 0.05 }),
            )
        };
        let (outline, stroke_width) = if keyboard_focus {
            (theme.ring.opacity(0.30), px(3.))
        } else {
            (outline, px(1.))
        };
        let has_header = self.parts.iter().any(
            |part| matches!(part, CodeBlockPart::Header(header) if !header.children.is_empty()),
        );
        let has_footer = self.parts.iter().any(
            |part| matches!(part, CodeBlockPart::Footer(footer) if !footer.children.is_empty()),
        );
        let mut root = div()
            .v_flex()
            .relative()
            .w_full()
            .min_w_0()
            .overflow_hidden()
            .rounded(self.size.radius())
            .text_size(self.size.text_size())
            .text_color(foreground)
            .bg(background);
        root.style().refine(&self.style);
        let backdrop = root.style().background.as_ref().and_then(Fill::color);
        let surface = root
            .id(self.id)
            .track_focus(&focus)
            .when(has_floating, |root| {
                root.on_hover(move |hovered, _, cx| {
                    interaction.update(cx, |interaction, cx| {
                        if interaction.hovered != *hovered {
                            interaction.hovered = *hovered;
                            cx.notify();
                        }
                    });
                })
            })
            .children(self.parts.into_iter().filter_map(|part| {
                let element = match part {
                    CodeBlockPart::Header(header_part) if !header_part.children.is_empty() => div()
                        .px(padding)
                        .pt(padding)
                        .text_color(header)
                        .child(header_part.into_row())
                        .into_any_element(),
                    CodeBlockPart::Content(content) => content
                        .with_backdrop(backdrop)
                        .with_padding(
                            padding,
                            self.size.content_top(has_header),
                            if has_footer { rems(0.5) } else { padding },
                        )
                        .into_any_element(),
                    CodeBlockPart::Actions(actions) if !actions.children.is_empty() => {
                        let inset = self.size.floating_inset();
                        deferred(
                            div()
                                .absolute()
                                .top(inset)
                                .right(inset)
                                .opacity(opacity)
                                .child(actions.into_floating_row(
                                    theme.background,
                                    theme.foreground.opacity(0.10),
                                )),
                        )
                        .into_any_element()
                    }
                    CodeBlockPart::Footer(footer) if !footer.children.is_empty() => div()
                        .px(padding)
                        .pb(padding)
                        .text_color(theme.muted_foreground)
                        .child(footer.into_row())
                        .into_any_element(),
                    CodeBlockPart::Custom(element) => element,
                    _ => return None,
                };
                Some(element)
            }));
        outlined(surface, outline, stroke_width)
    }
}

type CopyHandler = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(Default)]
struct CopyFeedback {
    copied_value: Option<SharedString>,
    reset: Option<Task<()>>,
}

/// Copies the supplied text verbatim, regardless of wrapping or selection.
#[derive(IntoElement)]
pub struct CodeBlockCopyButton {
    id: ElementId,
    value: SharedString,
    label: SharedString,
    copied_label: SharedString,
    style: StyleRefinement,
    on_copied: Option<CopyHandler>,
    on_copy_failed: Option<CopyHandler>,
}

impl CodeBlockCopyButton {
    pub fn new(id: impl Into<ElementId>, value: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            value: value.into(),
            label: "Copy".into(),
            copied_label: "Copied".into(),
            style: StyleRefinement::default(),
            on_copied: None,
            on_copy_failed: None,
        }
    }

    pub fn labels(
        mut self,
        copy: impl Into<SharedString>,
        copied: impl Into<SharedString>,
    ) -> Self {
        self.label = copy.into();
        self.copied_label = copied.into();
        self
    }

    pub fn on_copied(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_copied = Some(Rc::new(handler));
        self
    }

    pub fn on_copy_failed(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_copy_failed = Some(Rc::new(handler));
        self
    }
}

impl Styled for CodeBlockCopyButton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for CodeBlockCopyButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let feedback = window.use_keyed_state((self.id.clone(), "code-block-copy"), cx, |_, _| {
            CopyFeedback::default()
        });
        let copied = feedback.read(cx).copied_value.as_ref() == Some(&self.value);
        let announcement = copied.then(|| self.copied_label.clone());
        let label = if copied {
            self.copied_label
        } else {
            self.label
        };
        let selector = self.id.to_string();
        let wrapper_id: ElementId = (self.id.clone(), "copy-feedback").into();
        let icon = if copied {
            IconName::Check
        } else {
            IconName::Copy
        };
        let mut button = CodeBlockActions::icon_button(self.id, icon, cx)
            .accessibility_label(label.clone())
            .tooltip(label)
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                cx.write_to_clipboard(ClipboardItem::new_string(self.value.to_string()));
                // GPUI's write API returns no result. Only a confirmed value earns a checkmark.
                let confirmed = cx
                    .read_from_clipboard()
                    .and_then(|item| item.text())
                    .is_some_and(|text| text == self.value.as_ref());
                feedback.update(cx, |feedback, cx| {
                    feedback.copied_value = confirmed.then(|| self.value.clone());
                    feedback.reset = confirmed.then(|| {
                        cx.spawn(async move |owner, cx| {
                            cx.background_executor().timer(Duration::from_secs(2)).await;
                            let _ = owner.update(cx, |feedback, cx| {
                                feedback.copied_value = None;
                                cx.notify();
                            });
                        })
                    });
                    cx.notify();
                });
                if let Some(handler) = if confirmed {
                    &self.on_copied
                } else {
                    &self.on_copy_failed
                } {
                    handler(window, cx);
                }
            });
        button.style().refine(&self.style);
        div()
            .id(wrapper_id)
            .debug_selector(move || selector.clone())
            .role(Role::Group)
            .a11y_synthetic_children(move |tree| {
                let id = tree.synthetic_node_id("status");
                let mut status = accesskit::Node::new(Role::Status);
                status.set_live(accesskit::Live::Polite);
                if let Some(message) = announcement {
                    status.set_label(message.to_string());
                }
                tree.push_child(id, status);
            })
            .child(button)
    }
}

#[cfg(test)]
mod tests;
