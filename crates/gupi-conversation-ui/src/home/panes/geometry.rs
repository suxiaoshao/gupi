//! Workspace allocation and the reading column inside the conversation.
//! All inputs and outputs are resolved pixels; preferences remain in rem.
pub(in crate::home) const BODY_MAX_REM: f32 = 51.25;
pub(in crate::home) const BODY_GUTTER_REM: f32 = 1.25;
pub(in crate::home) const CONVERSATION_MIN_REM: f32 = 24.;
pub(in crate::home) const WORKSPACE_MIN_REM: f32 = 20.;
pub(in crate::home) const HISTORY_MIN_REM: f32 = 15.;
// Keep the previous wide-window threshold for automatic history restoration.
pub(super) const HISTORY_RESTORE_MARGIN_REM: f32 = 25.;
// A physical border, independent of application zoom.
pub(in crate::home) const DIVIDER: f32 = 1.;

pub(in crate::home) fn clamp(value: f32, minimum: f32, maximum: f32) -> f32 {
    let maximum = maximum.max(0.);
    value.clamp(minimum.min(maximum), maximum)
}

pub(super) fn reading_column(conversation: f32, rem: f32) -> (f32, f32) {
    let width = ((BODY_MAX_REM + 2. * BODY_GUTTER_REM) * rem).min(conversation);
    let origin = (conversation - width) / 2.;
    (origin, width)
}

#[derive(Clone, Copy, Debug, Default)]
pub(in crate::home) struct Workspace {
    pub conversation: f32,
    pub width: f32,
    pub ratio_width: f32,
}
impl Workspace {
    pub fn dockable(available: f32, rem: f32) -> bool {
        available >= (CONVERSATION_MIN_REM + WORKSPACE_MIN_REM) * rem + DIVIDER
    }
    pub fn docked(available: f32, ratio: f32, rem: f32) -> Self {
        let ratio_width = (available - DIVIDER).max(0.);
        let conversation = clamp(
            ratio * ratio_width,
            CONVERSATION_MIN_REM * rem,
            ratio_width - WORKSPACE_MIN_REM * rem,
        );
        Self {
            conversation,
            width: (ratio_width - conversation).max(0.),
            ratio_width,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fixed_outer_boundary_and_inverse_ratio() {
        for rem in [12., 16., 24., 40.] {
            let edge = (CONVERSATION_MIN_REM + WORKSPACE_MIN_REM) * rem + DIVIDER;
            assert!(!Workspace::dockable(edge - 0.01, rem));
            assert!(Workspace::dockable(edge, rem));
            for available in [edge, edge + 500.] {
                for ratio in [0.01, 0.4, 0.99] {
                    let layout = Workspace::docked(available, ratio, rem);
                    assert!(layout.conversation >= CONVERSATION_MIN_REM * rem - 0.001);
                    assert!(layout.width >= WORKSPACE_MIN_REM * rem - 0.001);
                    let restored =
                        Workspace::docked(available, layout.conversation / layout.ratio_width, rem);
                    assert!((restored.conversation - layout.conversation).abs() < 0.001);
                }
            }
            for width in [0., 0.5, 10., 100.] {
                let (origin, body) = reading_column(width, rem);
                assert!([body, origin].into_iter().all(|n| n.is_finite() && n >= 0.));
            }
        }
    }
}
