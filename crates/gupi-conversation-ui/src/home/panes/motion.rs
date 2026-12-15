use super::*;
use gpui_kit::base::motion::{Interpolate, Transition, TransitionState};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::home) struct Edges {
    pub left: f32,
    pub title_left: f32,
    pub conversation_end: f32,
    pub navigator_start: f32,
}

impl Interpolate for Edges {
    fn interpolate(&self, to: &Self, progress: f32) -> Self {
        Self {
            left: self.left.interpolate(&to.left, progress),
            title_left: self.title_left.interpolate(&to.title_left, progress),
            conversation_end: self
                .conversation_end
                .interpolate(&to.conversation_end, progress),
            navigator_start: self
                .navigator_start
                .interpolate(&to.navigator_start, progress),
        }
    }
}

#[derive(Clone, Copy)]
pub(in crate::home) struct Frame {
    pub edges: Edges,
    pub width: f32,
    pub overlay: f32,
    pub conversation_offset: Pixels,
    pub workspace_offset: Pixels,
    pub body_origin: f32,
    pub body_width: f32,
    pub list_measure_width: f32,
    pub workspace_content_width: f32,
}

impl Frame {
    pub fn workspace_width(self) -> f32 {
        (self.width - self.edges.conversation_end).max(0.)
    }

    pub fn navigator_width(self) -> f32 {
        (self.width - self.edges.navigator_start).clamp(0., self.workspace_content_width)
    }
}

#[derive(PartialEq)]
struct Environment {
    viewport: Size<Pixels>,
    rem: Pixels,
    session: Option<String>,
}

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Conversation,
    Split,
    Workspace,
}

#[derive(Clone, Copy, PartialEq)]
struct Target {
    edges: Edges,
    overlay: bool,
    page: Page,
    compact_list: bool,
}

#[derive(Default)]
pub(in crate::home) struct PaneMotion {
    // The live workspace loses its allocation as soon as it closes.
    pub(in crate::home) last_workspace: workspace::layout::Layout,
    split: TransitionState<Edges>,
    overlay: TransitionState<f32>,
    page: TransitionState<f32>,
    list_measure_width: f32,
    list_wrap_changed: bool,
    workspace_content_width: f32,
    page_offset: f32,
    page_in_workspace: bool,
    target: Option<Target>,
    environment: Option<Environment>,
    tab: Option<String>,
    preview: Option<String>,
    requested: bool,
    keyboard: bool,
}

impl PaneMotion {
    pub fn transition(&mut self) {
        self.requested = true;
    }
}

impl HomeView {
    pub(in crate::home) fn pane_frame(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Frame {
        let left = if self.show_sidebar {
            self.pane_layout.left
        } else {
            0.
        };
        let recovery_width = if self.state.read(cx).workspace_recovery().is_some() {
            window.rem_size() * 1.75
        } else {
            px(0.)
        };
        let viewport = window.viewport_size();
        let width = f32::from(viewport.width);
        let rem = f32::from(window.rem_size());
        let page = if self.pane_layout.conversation == 0. {
            Page::Workspace
        } else if self.pane_layout.workspace_docked {
            Page::Split
        } else {
            Page::Conversation
        };
        let conversation_end = if page == Page::Conversation {
            width
        } else {
            left + self.pane_layout.conversation
        };
        let target = Target {
            edges: Edges {
                left,
                title_left: if self.show_sidebar {
                    left
                } else {
                    f32::from(crate::chrome::leading_space(window) + px(72.) + recovery_width)
                },
                conversation_end,
                navigator_start: width - self.workspace_layout.navigator_width,
            },
            overlay: self.pane_layout.history_overlay && self.pane_layout.conversation > 0.,
            page,
            compact_list: self.temporary_list(),
        };
        let environment = Environment {
            viewport,
            rem: window.rem_size(),
            session: self.shown_key.clone(),
        };
        let view = self.session_view();
        let tab = view.and_then(|view| view.workspace.active.clone());
        let preview = view.and_then(|view| view.preview.clone());
        let editing = view.is_some_and(|view| {
            let input = view.input.read(cx);
            input.is_composing() || input.has_pointer_selection()
        });
        let dragging = self.pane_drag.is_some() || self.workspace_tab_drag_active();
        let keyboard = window.last_input_was_keyboard();
        let motion = &mut self.pane_motion;
        if self.pane_layout.workspace_docked {
            motion.last_workspace = self.workspace_layout;
        }
        let requested = std::mem::take(&mut motion.requested);
        let previous = motion.target.unwrap_or(target);
        let focus_entering_panel = target.edges.left > previous.edges.left
            || target.edges.navigator_start < previous.edges.navigator_start
            || (!previous.overlay && target.overlay)
            || (previous.page != target.page && target.page != Page::Conversation)
            || previous.compact_list != target.compact_list;
        // GPUI refreshes before dispatch when the input modality changes. Adopt
        // final bounds on that draw so traversal uses the fully visible controls.
        let keyboard_focus = keyboard && (!motion.keyboard || focus_entering_panel);
        let instant = motion.environment.as_ref() != Some(&environment)
            || (!requested && (previous != target || motion.tab != tab))
            || motion.preview != preview
            || dragging
            || editing
            || keyboard_focus;
        let changed_page = previous.page != target.page
            && (previous.page == Page::Workspace || target.page == Page::Workspace);
        let changed_compact = previous.compact_list != target.compact_list;
        motion.environment = Some(environment);
        motion.target = Some(target);
        motion.tab = tab;
        motion.preview = preview;
        motion.keyboard = keyboard;

        let tokens = cx.theme().motion_tokens().clone();
        let split_instant = instant || changed_page || changed_compact;
        let split_duration = if split_instant {
            tokens.duration_instant
        } else {
            tokens.duration_normal
        };
        let edges = motion
            .split
            .sample(
                target.edges,
                Transition::new(split_duration).easing(tokens.easing_move),
                window,
                cx,
            )
            .value;
        let target_workspace_width = (width - target.edges.conversation_end).max(0.);
        if edges == target.edges || split_instant {
            motion.workspace_content_width = target_workspace_width;
        } else {
            motion.workspace_content_width =
                motion.workspace_content_width.max(target_workspace_width);
        }
        let conversation = (edges.conversation_end - edges.left).max(0.);
        let (body_origin, body_width) = geometry::reading_column(conversation, rem);
        let mut refresh_list = false;
        if edges == target.edges || split_instant {
            // Returning to the same width also needs to discard any heights
            // measured between the initial click and its reversal.
            refresh_list = motion.list_wrap_changed && motion.list_measure_width == body_width;
            motion.list_measure_width = body_width;
            motion.list_wrap_changed = false;
        } else {
            motion.list_wrap_changed |= motion.list_measure_width != body_width;
        }
        let overlay_duration = if instant || changed_page {
            tokens.duration_instant
        } else {
            tokens.duration_normal
        };
        let overlay = motion
            .overlay
            .sample(
                if target.overlay { 1. } else { 0. },
                Transition::new(overlay_duration).easing(if target.overlay {
                    tokens.easing_enter.clone()
                } else {
                    tokens.easing_exit
                }),
                window,
                cx,
            )
            .value;
        let mut page_duration = if instant {
            tokens.duration_instant
        } else {
            tokens.duration_fast
        };
        if !instant && (changed_page || changed_compact) {
            if motion.page_offset != 0. {
                page_duration = tokens.duration_instant;
            } else {
                motion.page_in_workspace = !changed_page || target.page == Page::Workspace;
                let forward = if changed_page {
                    motion.page_in_workspace
                } else {
                    !target.compact_list
                };
                motion.page.sample(
                    if forward { 1. } else { -1. },
                    Transition::new(tokens.duration_instant),
                    window,
                    cx,
                );
            }
        }
        motion.page_offset = motion
            .page
            .sample(
                0.,
                Transition::new(page_duration).easing(tokens.easing_enter.clone()),
                window,
                cx,
            )
            .value;
        let distance = tokens.distance_medium.to_pixels(window.rem_size());
        let offset = distance * motion.page_offset;
        let frame = Frame {
            edges,
            width,
            overlay,
            conversation_offset: if motion.page_in_workspace {
                px(0.)
            } else {
                offset
            },
            workspace_offset: if motion.page_in_workspace {
                offset
            } else {
                px(0.)
            },
            body_origin,
            body_width,
            list_measure_width: motion.list_measure_width,
            workspace_content_width: motion.workspace_content_width,
        };
        if refresh_list && let Some(view) = self.session_view() {
            view.scroller.update(cx, |scroller, cx| {
                scroller.remeasure_items(0..scroller.item_count(), cx);
            });
        }
        frame
    }
}
