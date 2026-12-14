//! Composable, read-only code display with independent scrolling and copying.

mod content;
mod layout;

pub use content::{CodeBlockContent, CodeBlockLine, CodeBlockLineVariant};

use gpui_kit::component::{
    ActiveTheme as _, IconName, Sizable as _,
    button::{Button, ButtonVariants as _},
};
use gpui_kit::{base::StyledExt as _, prelude::*, *};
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
    div().h_flex().ml_auto().flex_shrink_0().gap_1()
);
slot!(
    CodeBlockFooter,
    Footer,
    div().h_flex().min_w_0().flex_shrink_0().gap_2()
);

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
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut title = div()
            .h_flex()
            .min_w_0()
            .overflow_hidden()
            .gap_1p5()
            .font_medium();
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

impl RenderOnce for CodeBlock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus = window.use_keyed_state((self.id.clone(), "code-block-focus"), cx, |_, cx| {
            cx.focus_handle().tab_stop(false)
        });
        let focus = focus.read(cx).clone();
        let theme = cx.theme();
        let padding = self.size.padding();
        let destructive = matches!(self.variant, CodeBlockVariant::Destructive);
        let foreground = if destructive {
            theme.danger
        } else {
            theme.foreground
        };
        let border = if destructive {
            theme
                .danger
                .opacity(if theme.is_dark() { 0.4 } else { 0.3 })
        } else {
            theme.input
        };
        let background = if theme.is_dark() && !destructive {
            theme.input.opacity(0.3)
        } else {
            transparent_black()
        };
        let has_header = self.parts.iter().any(
            |part| matches!(part, CodeBlockPart::Header(header) if !header.children.is_empty()),
        );
        let has_footer = self.parts.iter().any(
            |part| matches!(part, CodeBlockPart::Footer(footer) if !footer.children.is_empty()),
        );
        let group: SharedString = "code-block".into();
        let focused = focus.contains_focused(window, cx);
        let mut root = div()
            .v_flex()
            .relative()
            .w_full()
            .min_w_0()
            .overflow_hidden()
            .border_1()
            .border_color(border)
            .rounded(theme.radius_lg)
            .text_size(self.size.text_size())
            .text_color(foreground)
            .bg(background);
        root.style().refine(&self.style);
        root.id(self.id)
            .track_focus(&focus)
            .group(group.clone())
            .children(self.parts.into_iter().filter_map(|part| {
                let element = match part {
                    CodeBlockPart::Header(header) if !header.children.is_empty() => div()
                        .px(padding)
                        .pt(padding)
                        .child(header.into_row())
                        .into_any_element(),
                    CodeBlockPart::Content(content) => content
                        .with_padding(
                            padding,
                            if has_header { rems(0.5) } else { padding },
                            if has_footer { rems(0.5) } else { padding },
                        )
                        .into_any_element(),
                    CodeBlockPart::Actions(actions) if !actions.children.is_empty() => {
                        let inset = self.size.floating_inset();
                        let visible =
                            focused || self.show_floating_actions || gpui_kit::is_mobile();
                        div()
                            .absolute()
                            .top(inset)
                            .right(inset)
                            .when(!visible, |this| {
                                this.opacity(0.)
                                    .group_hover(group.clone(), |style| style.opacity(1.))
                            })
                            .child(actions.into_row())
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
            }))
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
        let mut button = Button::new(self.id)
            .ghost()
            .xsmall()
            .icon(if copied {
                IconName::Check
            } else {
                IconName::Copy
            })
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
