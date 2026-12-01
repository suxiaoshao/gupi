//! Composer layout. Callers own the editor and actions.
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::*;

pub(crate) struct Composer {
    id: ElementId,
    input: AnyElement,
    picker: AnyElement,
    leading: Vec<AnyElement>,
    actions: Option<AnyElement>,
    attachments: Option<AnyElement>,
}

impl Composer {
    pub(crate) fn new(
        id: impl Into<ElementId>,
        input: impl IntoElement,
        picker: impl IntoElement,
    ) -> Self {
        Self {
            id: id.into(),
            input: input.into_any_element(),
            picker: picker.into_any_element(),
            leading: vec![],
            actions: None,
            attachments: None,
        }
    }

    pub(crate) fn leading(mut self, element: impl IntoElement) -> Self {
        self.leading.push(element.into_any_element());
        self
    }

    pub(crate) fn actions(mut self, element: impl IntoElement) -> Self {
        self.actions = Some(element.into_any_element());
        self
    }

    pub(crate) fn attachments(mut self, element: impl IntoElement) -> Self {
        self.attachments = Some(element.into_any_element());
        self
    }

    pub(crate) fn build(self, cx: &App) -> impl IntoElement {
        let theme = cx.theme();
        v_flex()
            .id(self.id)
            .test_support()
            .w_full()
            .min_w_0()
            .bg(theme.background)
            .border_1()
            .border_color(theme.input)
            .rounded(theme.radius)
            .children(
                self.attachments
                    .map(|attachments| div().px_3().pt_2().child(attachments)),
            )
            .child(self.input)
            .child(
                h_flex()
                    .w_full()
                    .min_w_0()
                    .items_center()
                    .flex_wrap()
                    .gap_2()
                    .px_3()
                    .py_2()
                    .children(self.leading)
                    .child(
                        h_flex()
                            .flex_1()
                            .min_w(px(300.))
                            .justify_end()
                            .items_center()
                            .gap_2()
                            .child(div().min_w_0().max_w(px(340.)).child(self.picker))
                            .children(self.actions),
                    ),
            )
    }
}
