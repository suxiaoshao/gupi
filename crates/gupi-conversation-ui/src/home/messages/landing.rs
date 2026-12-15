use super::*;
use gpui_kit::base::{Keyframe, Keyframes};
use std::cell::Cell;
use std::time::{Duration, Instant};

#[cfg(test)]
mod tests;

/// The active request belongs to the session, even when its virtual row is recycled.
#[derive(Default)]
pub(in crate::home) struct Landing(Option<Rc<Request>>);

impl Landing {
    pub fn clear(&mut self) {
        if let Some(request) = self.0.take() {
            request.finished.set(true);
        }
    }

    pub fn start(&mut self, entry: String, row: String, tool: Option<String>, cx: &App) {
        self.clear();
        if cx.reduce_motion() {
            return;
        }
        let motion = cx.theme().motion_tokens();
        self.0 = Some(Rc::new(Request {
            entry,
            row,
            tool,
            duration: motion.duration_slow,
            reveal_deadline: cx.background_executor().now()
                + motion.duration_normal
                + motion.duration_fast,
            opacity: Keyframes::try_new([
                Keyframe::new(0., 1.).ease(motion.easing_exit.clone()),
                Keyframe::new(1., 0.),
            ])
            .expect("valid landing fade endpoints"),
            playback: Cell::new(None),
            finished: Cell::new(false),
            geometry: Cell::new(None),
            inner_scroll: Cell::new(false),
            settling_group: Cell::new(false),
        }));
    }

    pub(super) fn current(&self, entry: Option<&str>) -> Option<&Rc<Request>> {
        self.0
            .as_ref()
            .filter(|request| Some(request.entry.as_str()) == entry && !request.finished.get())
    }
}

#[derive(Clone, Copy)]
struct Geometry {
    target: Bounds<Pixels>,
    clip: Bounds<Pixels>,
    inner_offset: Option<Pixels>,
}

#[derive(Clone, Copy)]
struct Playback {
    started: Instant,
    top: ListOffset,
    inner_offset: Option<Pixels>,
}

pub(super) struct Request {
    entry: String,
    row: String,
    tool: Option<String>,
    duration: Duration,
    reveal_deadline: Instant,
    opacity: Keyframes<f32>,
    playback: Cell<Option<Playback>>,
    finished: Cell<bool>,
    geometry: Cell<Option<Geometry>>,
    inner_scroll: Cell<bool>,
    settling_group: Cell<bool>,
}

impl Request {
    pub fn matches(&self, row: &str, tool: Option<&str>) -> bool {
        self.row == row && self.tool.as_deref() == tool
    }

    pub fn begin_frame(&self) {
        self.geometry.set(None);
        self.inner_scroll.set(false);
    }

    pub fn measure(&self, target: Bounds<Pixels>, inner_offset: Option<Pixels>, window: &Window) {
        self.geometry.set(Some(Geometry {
            target,
            clip: window.content_mask().bounds,
            inner_offset,
        }));
    }

    pub fn wait_for_inner_scroll(&self) {
        self.inner_scroll.set(true);
        self.settling_group.set(true);
    }

    pub fn layer(
        self: Rc<Self>,
        measurement: Rc<RefCell<navigator::Frame>>,
        history_overlay_width: Option<Pixels>,
        scroller: Entity<MessageScrollerState>,
    ) -> impl IntoElement {
        let request = self.clone();
        canvas(
            move |bounds, window, cx| {
                let now = cx.background_executor().now();
                if request.finished.get()
                    || cx.reduce_motion()
                    || (request.playback.get().is_none() && now >= request.reveal_deadline)
                {
                    request.finished.set(true);
                    return None;
                }
                if request.inner_scroll.get() {
                    return None;
                }
                let mut viewport = bounds.intersect(&window.content_mask().bounds);
                if let Some(width) = history_overlay_width {
                    let Some(host) = measurement.borrow().host else {
                        request.finished.set(true);
                        return None;
                    };
                    viewport.size.width = (viewport.right().min(host.right() - width)
                        - viewport.left())
                    .max(Pixels::ZERO);
                }
                let Some(geometry) = request.geometry.get() else {
                    request.finished.set(true);
                    return None;
                };
                let Some(mark) = geometry.mark_bounds(viewport, window.rem_size()) else {
                    if request.playback.get().is_none()
                        && request.settling_group.get()
                        && viewport.intersects(&geometry.target)
                    {
                        // A history jump can open a clipped Trace group as
                        // well as scroll it. Wait for the opening to expose
                        // this heading, within the same reveal deadline.
                        window.request_animation_frame();
                        return None;
                    }
                    request.finished.set(true);
                    return None;
                };
                let top = scroller.read(cx).logical_scroll_top();
                let playback = request.playback.get().unwrap_or_else(|| {
                    let playback = Playback {
                        started: now,
                        top,
                        inner_offset: geometry.inner_offset,
                    };
                    request.playback.set(Some(playback));
                    playback
                });
                // Start at the first visible layout. Sampling against the
                // session clock keeps the same fade across virtual remounts.
                let elapsed = now.saturating_duration_since(playback.started);
                if elapsed >= request.duration
                    || playback.top != top
                    || playback.inner_offset != geometry.inner_offset
                {
                    request.finished.set(true);
                    return None;
                }
                let opacity = request
                    .opacity
                    .sample(elapsed.as_secs_f32() / request.duration.as_secs_f32());
                Some((mark, cx.theme().primary.opacity(opacity)))
            },
            move |viewport, mark, window, _| {
                if self.finished.get() {
                    return;
                }
                if let Some((mark, color)) = mark {
                    window.paint_quad(fill(mark, color));
                    window.request_animation_frame();
                }
                // Observe wheel gestures before the outer list or an inner
                // tool scroller consumes them.
                let request = self.clone();
                window.on_mouse_event(move |event: &ScrollEvent, phase, window, _| {
                    if phase.capture() && viewport.contains(&event.position) {
                        request.finished.set(true);
                        window.refresh();
                    }
                });
            },
        )
        .absolute()
        .inset_0()
    }
}

impl Geometry {
    fn mark_bounds(self, viewport: Bounds<Pixels>, rem: Pixels) -> Option<Bounds<Pixels>> {
        let visible = viewport.intersect(&self.clip).intersect(&self.target);
        if visible.size.width <= Pixels::ZERO || visible.size.height <= Pixels::ZERO {
            return None;
        }
        let left = (self.target.left() - rem * 0.375).max(viewport.left());
        let height = (rem * 1.25).min(visible.size.height);
        Some(Bounds::new(
            point(left, visible.top()),
            size(px(2.), height),
        ))
    }
}
