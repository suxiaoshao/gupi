//! The editor host owns its caret lifecycle and follows Kit's input blink policy.
use super::*;
use gpui_kit::base::Theme;
use std::time::Duration;

// The normal Kit Input keeps the caret visible for this long after activity.
const INPUT_PAUSE: Duration = Duration::from_millis(300);

impl Editor {
    pub(in crate::home) fn paints_caret(&self, window: &Window) -> bool {
        window.is_window_active() && self.focus.is_focused(window) && self.caret_visible
    }

    pub(super) fn observe_caret(
        focus: &FocusHandle,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<Subscription> {
        let owner = cx.weak_entity();
        vec![
            cx.on_focus(focus, window, |editor, window, cx| {
                editor.reset_caret(false, window, cx);
            }),
            cx.on_blur(focus, window, |editor, window, cx| {
                editor.reset_caret(false, window, cx);
            }),
            cx.observe_window_activation(window, |editor, window, cx| {
                editor.reset_caret(false, window, cx);
                cx.notify();
            }),
            cx.intercept_keystrokes({
                let focus = focus.clone();
                move |_, window, cx| {
                    if focus.is_focused(window) {
                        _ = owner.update(cx, |editor, cx| editor.reset_caret(true, window, cx));
                    }
                }
            }),
        ]
    }

    pub(super) fn reset_caret(&mut self, activity: bool, window: &Window, cx: &mut Context<Self>) {
        self.caret_timer = None;
        let was_visible = self.caret_visible;
        self.caret_visible = true;
        if !was_visible {
            cx.notify();
        }
        if !window.is_window_active() || !self.focus.is_focused(window) {
            return;
        }
        let policy = cx
            .try_global::<Theme>()
            .map(|theme| theme.cursor_blink)
            .unwrap_or_default();
        let Some(interval) = policy.interval() else {
            return;
        };
        let executor = cx.background_executor().clone();
        let idle_at = policy
            .idle_timeout()
            .map(|timeout| executor.now() + timeout);
        let mut delay = if activity { INPUT_PAUSE } else { interval };
        self.caret_timer = Some(cx.spawn(async move |owner, cx| {
            loop {
                let wait = idle_at.map_or(delay, |end| {
                    delay.min(end.saturating_duration_since(executor.now()))
                });
                executor.timer(wait).await;
                let idle = idle_at.is_some_and(|end| executor.now() >= end);
                if owner
                    .update(cx, |editor, cx| {
                        editor.caret_visible = idle || !editor.caret_visible;
                        cx.notify();
                    })
                    .is_err()
                    || idle
                {
                    break;
                }
                delay = interval;
            }
        }));
    }
}
