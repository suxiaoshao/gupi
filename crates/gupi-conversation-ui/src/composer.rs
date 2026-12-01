//! Layout for the conversation's rich composer.
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::{ActiveTheme, h_flex, separator::Separator, v_flex};
use gpui_kit::*;
use std::{cell::Cell, rc::Rc};

pub(crate) struct Composer {
    pub input: AnyElement,
    pub picker: AnyElement,
    pub add: AnyElement,
    pub usage: Option<AnyElement>,
    pub context: Option<AnyElement>,
    pub actions: AnyElement,
    pub attachments: Option<AnyElement>,
    pub editing_comment: bool,
}

impl Composer {
    pub(crate) fn build(
        self,
        focus: &FocusHandle,
        bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
        invalid: bool,
        window: &Window,
        cx: &App,
    ) -> impl IntoElement {
        let theme = cx.theme();
        let focused = !self.editing_comment
            && window.is_window_active()
            && focus.contains_focused(window, cx);
        let (border, ring) = if invalid {
            (
                theme.danger,
                Some(
                    theme
                        .danger
                        .opacity(if theme.is_dark() { 0.4 } else { 0.2 }),
                ),
            )
        } else if focused {
            (theme.ring, Some(theme.ring.opacity(0.5)))
        } else {
            (theme.input, None)
        };
        let background = if theme.is_dark() {
            theme.input.opacity(0.3)
        } else {
            theme.transparent
        };
        div()
            .w_full()
            .min_w_0()
            .on_children_prepainted(move |children, _, _| bounds.set(children.first().copied()))
            .child(
                v_flex()
                    .id("conversation-composer")
                    .test_support()
                    .track_focus(focus)
                    .w_full()
                    .min_w_0()
                    .bg(background)
                    .border_1()
                    .border_color(border)
                    .rounded(theme.radius_2xl())
                    .relative()
                    .children(ring.filter(|_| theme.focus_ring).map(|color| {
                        div()
                            .absolute()
                            .inset(-px(4.))
                            .rounded(theme.radius_2xl() + px(3.))
                            .border(px(3.))
                            .border_color(color)
                    }))
                    .children(
                        self.attachments
                            .map(|attachments| div().px(px(10.)).pt_2().child(attachments)),
                    )
                    .child(self.input)
                    .child(
                        h_flex()
                            .w_full()
                            .min_w_0()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .px(px(10.))
                            .pt_2()
                            .pb(px(10.))
                            .child(
                                h_flex()
                                    .min_w_0()
                                    .items_center()
                                    .gap_2()
                                    .child(self.add)
                                    .child(div().min_w_0().max_w(rems(16.)).child(self.picker)),
                            )
                            .child(
                                h_flex()
                                    .flex_none()
                                    .items_center()
                                    .gap_2()
                                    .children(self.usage)
                                    .children(self.context)
                                    .child(div().h_4().child(Separator::vertical()))
                                    .child(self.actions),
                            ),
                    ),
            )
    }
}
