//! Compact, composable activity lines and disclosures.

mod disclosure;
mod title_truncation;

pub use disclosure::{TraceCollapsible, TraceCollapsibleContent, TraceCollapsibleTrigger};

use std::sync::Arc;

use gpui_kit::base::{LogicalStyledExt as _, StyledExt as _, TestSupportExt as _};
use gpui_kit::component::{
    ActiveTheme as _,
    shimmer::{ShimmerStyle, ShimmerText},
    v_flex,
};
use gpui_kit::{
    AnyElement, App, Div, ElementId, Hsla, InteractiveElement as _, IntoElement, ParentElement,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, StyleRefinement, Styled,
    StyledText, Window, div, prelude::FluentBuilder as _, rems,
};
use title_truncation::TruncationObserver;

/// A borderless vertical container for activity lines and arbitrary groups.
#[derive(IntoElement)]
pub struct Trace(Div);

impl Trace {
    pub fn new() -> Self {
        Self(v_flex().w_full().min_w_0().gap_2())
    }
}

impl Default for Trace {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for Trace {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.0.extend(elements);
    }
}

impl Styled for Trace {
    fn style(&mut self) -> &mut StyleRefinement {
        self.0.style()
    }
}

impl RenderOnce for Trace {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.0
    }
}

/// Visual status of an activity line. Callers supply meaningful status text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TraceStatus {
    Running,
    Error,
    Pending,
}

enum LinePart {
    Element(AnyElement),
    Title(Box<TraceTitle>),
}

/// A presentation-only row. It can also be used as the content of a control.
#[derive(Default, IntoElement)]
pub struct TraceLine {
    style: StyleRefinement,
    parts: Vec<LinePart>,
    status: Option<TraceStatus>,
}

impl TraceLine {
    /// Set this group on an external button or link to emphasize the line on hover.
    pub const HOVER_GROUP: &'static str = "trace-disclosure-trigger";

    pub fn new() -> Self {
        Self::default()
    }

    /// Set the visual status, or pass `None` for neutral presentation.
    pub fn status(mut self, status: impl Into<Option<TraceStatus>>) -> Self {
        self.status = status.into();
        self
    }

    /// Append a title that participates in the row's Running treatment.
    ///
    /// Parts appear in builder order, including elements appended with
    /// `child`. Use `child` for a title that should always remain static.
    pub fn title(mut self, title: TraceTitle) -> Self {
        self.parts.push(LinePart::Title(Box::new(title)));
        self
    }

    fn has_error(&self) -> bool {
        self.status == Some(TraceStatus::Error)
    }

    fn into_row(self, trigger_color: Option<Hsla>, cx: &App) -> Div {
        let colors = cx.theme().semantic_tokens().colors;
        let error = self.has_error();
        let running = self.status == Some(TraceStatus::Running);
        let color = if error {
            colors.destructive
        } else {
            trigger_color.unwrap_or(colors.muted_foreground)
        };
        div()
            .flex_row_dir(cx)
            .items_center()
            .max_w_full()
            .min_w_0()
            .gap_2()
            .text_sm()
            .line_height(rems(1.25))
            .text_color(color)
            .when(!error && trigger_color.is_none(), |row| {
                row.group_hover(Self::HOVER_GROUP, |style| {
                    style.text_color(colors.foreground)
                })
            })
            .when(self.status == Some(TraceStatus::Pending), |row| {
                row.opacity(0.6)
            })
            .refine_style(&self.style)
            .children(self.parts.into_iter().map(|part| match part {
                LinePart::Element(element) => element,
                LinePart::Title(title) => title.render_text(running),
            }))
    }
}

impl ParentElement for TraceLine {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.parts
            .extend(elements.into_iter().map(LinePart::Element));
    }
}

impl Styled for TraceLine {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for TraceLine {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        self.into_row(None, cx)
    }
}

/// A fixed-size slot for a decorative graphic.
///
/// Pass a graphic without an accessible name. Put meaningful text in the
/// title or description so it is available to assistive technology.
#[derive(IntoElement)]
pub struct TraceIcon(Div);

impl TraceIcon {
    pub fn new() -> Self {
        Self(
            div()
                .flex()
                .items_center()
                .justify_center()
                .flex_none()
                .size_4()
                .text_base(),
        )
    }
}

impl Default for TraceIcon {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for TraceIcon {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.0.extend(elements);
    }
}

impl Styled for TraceIcon {
    fn style(&mut self) -> &mut StyleRefinement {
        self.0.style()
    }
}

impl RenderOnce for TraceIcon {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.0
    }
}

/// A single-line, ellipsized label that can shrink before adjacent metadata.
#[derive(IntoElement)]
pub struct TraceTitle {
    text: SharedString,
    style: StyleRefinement,
    id: Option<ElementId>,
    shimmer_style: Option<ShimmerStyle>,
    truncation: Option<TruncationObserver>,
}

impl TraceTitle {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            style: StyleRefinement::default(),
            id: None,
            shimmer_style: None,
            truncation: None,
        }
    }

    /// Set a stable accessibility and animation identity for changing or repeated titles.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Override the Running sweep appearance and timing.
    pub fn shimmer_style(mut self, style: ShimmerStyle) -> Self {
        self.shimmer_style = Some(style);
        self
    }

    /// Report the initial truncation result and subsequent changes after layout.
    /// A new title text or a remount receives its own initial result.
    pub fn on_truncation_change(
        mut self,
        callback: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.truncation = Some(TruncationObserver::new(callback));
        self
    }

    fn render_text(self, running: bool) -> AnyElement {
        let id = self
            .id
            .unwrap_or_else(|| (ElementId::from(self.text.clone()), "trace-title").into());
        let label = self.text.clone();
        let title = div().min_w_0().truncate().refine_style(&self.style);
        let observation = self
            .truncation
            .map(|observer| (observer, self.text.clone()));
        let title = if running {
            let shimmer = ShimmerText::new(self.text)
                .id("shimmer")
                .when_some(self.shimmer_style, ShimmerText::with_shimmer_style);
            let title = title.child(shimmer);
            match observation {
                Some((observer, source)) => observer.observe(title, source, None),
                None => title,
            }
        } else {
            let text = StyledText::new(self.text);
            match observation {
                Some((observer, source)) => {
                    let layout = text.layout().clone();
                    observer.observe(title.child(text), source, Some(layout))
                }
                None => title.child(text),
            }
        };
        title
            .id(id)
            .test_support()
            .role(Role::Label)
            .aria_label(label)
            .into_any_element()
    }
}

impl Styled for TraceTitle {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for TraceTitle {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.render_text(false)
    }
}

/// Auxiliary text that stays visible beside a truncated title.
#[derive(IntoElement)]
pub struct TraceDescription {
    text: SharedString,
    style: StyleRefinement,
    id: Option<ElementId>,
}

impl TraceDescription {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            style: StyleRefinement::default(),
            id: None,
        }
    }

    /// Set a stable accessibility identity for changing or repeated descriptions.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }
}

impl Styled for TraceDescription {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for TraceDescription {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut features = window.text_style().font_features;
        let features_list = Arc::make_mut(&mut features.0);
        features_list.retain(|(tag, _)| tag != "tnum");
        features_list.push(("tnum".into(), 1));
        let id = self
            .id
            .unwrap_or_else(|| (ElementId::from(self.text.clone()), "trace-description").into());
        div()
            .id(id)
            .test_support()
            .role(Role::Label)
            .aria_label(self.text.clone())
            .flex_none()
            .whitespace_nowrap()
            .font_features(features)
            .text_color(
                cx.theme()
                    .semantic_tokens()
                    .colors
                    .muted_foreground
                    .opacity(0.7),
            )
            .refine_style(&self.style)
            .child(self.text)
    }
}

#[cfg(test)]
mod tests;
