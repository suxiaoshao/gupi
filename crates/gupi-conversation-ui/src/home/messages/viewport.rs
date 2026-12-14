//! A bounded activity list with native scrolling and theme-colored edge fades.
#[cfg(test)]
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::scroll::ScrollableMask;
use gpui_kit::component::scroll::Scrollbar;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

#[derive(IntoElement)]
pub(super) struct ActivityViewport {
    id: String,
    content: AnyElement,
    scroll: ScrollHandle,
    horizontal: bool,
}
impl ActivityViewport {
    pub fn new(id: String, content: AnyElement, scroll: ScrollHandle) -> Self {
        Self {
            id,
            content,
            scroll,
            horizontal: false,
        }
    }

    pub(super) fn horizontal(mut self, horizontal: bool) -> Self {
        self.horizontal = horizontal;
        self
    }
}
impl RenderOnce for ActivityViewport {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let scroll = self.scroll;
        let viewport = div().id(self.id.clone());
        #[cfg(test)]
        let viewport = viewport.test_support();
        div()
            .relative()
            .w_full()
            .min_w_0()
            .child(
                viewport
                    .w_full()
                    .min_w_0()
                    .max_h(px(224.))
                    .overflow_hidden()
                    .when(self.horizontal, |viewport| {
                        viewport.flex().flex_row().items_start().overflow_scroll()
                    })
                    .track_scroll(&scroll)
                    .child(self.content),
            )
            .child(ScrollableMask::new(Axis::Vertical, &scroll).id(self.id.clone()))
            .child(edge_fades(scroll.clone(), cx.theme().background))
            .child(if self.horizontal {
                Scrollbar::new(&scroll)
            } else {
                Scrollbar::vertical(&scroll)
            })
    }
}

pub(super) fn edge_fades(scroll: ScrollHandle, background: Hsla) -> impl IntoElement {
    canvas(
        move |_, _, _| {
            let bounds = scroll.bounds();
            let offset = -f32::from(scroll.offset().y);
            let max = f32::from(scroll.max_offset().y);
            (bounds, fade_heights(offset, max))
        },
        move |_, (bounds, (top, bottom)), window, _| {
            let mask = ContentMask {
                bounds: bounds.intersect(&window.content_mask().bounds),
            };
            window.with_content_mask(Some(mask), |window| {
                for (height, y, angle) in [
                    (top, bounds.top(), 180.),
                    (bottom, bounds.bottom() - px(bottom), 0.),
                ] {
                    if height > 0. {
                        window.paint_quad(fill(
                            Bounds::new(
                                point(bounds.left(), y),
                                size(bounds.size.width, px(height)),
                            ),
                            linear_gradient(
                                angle,
                                linear_color_stop(background, 0.),
                                linear_color_stop(background.opacity(0.), 1.),
                            ),
                        ));
                    }
                }
            });
        },
    )
    .absolute()
    .size_full()
}

fn fade_heights(offset: f32, max: f32) -> (f32, f32) {
    (offset.clamp(0., 24.), (max - offset).clamp(0., 24.))
}
