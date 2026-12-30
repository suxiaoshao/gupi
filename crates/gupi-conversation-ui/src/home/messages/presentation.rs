use super::activity::Tool;
use super::viewport::ActivityViewport;
use super::*;
use crate::components::trace::{
    Trace, TraceCollapsible, TraceCollapsibleContent, TraceCollapsibleTrigger, TraceDescription,
    TraceIcon, TraceLine, TraceStatus, TraceTitle,
};
use crate::tool_icon::ToolIcon as _;
use fluent_bundle::FluentArgs;
use gpui_kit::base::{A11yDisabledExt as _, LogicalStyledExt as _};
use gpui_kit::component::Icon;
use gpui_kit::component::button::{Button, ButtonCustomVariant, ButtonVariants as _};
use gpui_kit::component::collapsible::Collapsible;
use gpui_kit::component::marker::Marker;
use gpui_kit::component::marker::MarkerContent;
use gpui_kit::component::marker::MarkerIcon;
use gpui_kit::component::marker::MarkerLoadingStyle;
use gpui_kit::component::marker::MarkerVariant;
use gpui_kit::prelude::FluentBuilder;
use gupi_conversation::tool_presentation::ToolKind;
use gupi_settings::i18n::t_with_args;
use std::cell::RefCell;
use std::collections::BTreeSet;

pub(super) type MarkerAction = Rc<dyn Fn(&mut Window, &mut App)>;

pub(super) fn activity_marker(
    content: MarkerContent,
    icon: Option<IconName>,
    loading: bool,
    failed: bool,
    cx: &App,
) -> Marker {
    Marker::new()
        .with_variant(MarkerVariant::Plain)
        .loading(loading)
        .with_loading_style(MarkerLoadingStyle::Shimmer)
        .min_w_0()
        .gap_1()
        .when(failed, |marker| marker.text_color(cx.theme().danger))
        .when_some(icon, |marker, icon| {
            marker.icon(MarkerIcon::new().child(Icon::new(icon).size_4()))
        })
        .content(content)
}

pub(super) fn marker_trigger(
    id: String,
    title: String,
    marker: impl IntoElement,
    expanded: Option<bool>,
    action: Option<MarkerAction>,
    cx: &App,
) -> impl IntoElement {
    let selector = id.clone();
    let group = SharedString::from(format!("disclosure-{id}"));
    match action {
        Some(action) => Button::new(id)
            .custom(ButtonCustomVariant::new(cx))
            .debug_selector(move || selector.clone())
            .group(group)
            .w_full()
            .min_w_0()
            .h_auto()
            .p_0()
            .accessibility_label(title)
            .when_some(expanded, |button, open| button.aria_expanded(open))
            .when(expanded.is_none(), |button| {
                button.tooltip(t(cx, "message-details-open"))
            })
            .child(div().w_full().min_w_0().child(marker))
            .on_click(move |_, window, cx| action(window, cx))
            .into_any_element(),
        None => div()
            .id(id)
            .debug_selector(move || selector.clone())
            .test_support()
            .group(group)
            .w_full()
            .min_w_0()
            .child(marker)
            .into_any_element(),
    }
}

pub(super) struct Disclosure {
    title: String,
}

pub(super) struct TraceHeading {
    pub label: String,
    pub line: TraceLine,
    pub locked: bool,
    group: Option<GroupScroll>,
}

impl TraceHeading {
    pub fn run(label: String, line: TraceLine, locked: bool) -> Self {
        Self {
            label,
            line,
            locked,
            group: None,
        }
    }

    fn activity(title: String, icon: Option<IconName>, status: Option<TraceStatus>) -> Self {
        Self::with_title(TraceTitle::new(title.clone()), title, icon, status)
    }

    fn with_title(
        title: TraceTitle,
        label: String,
        icon: Option<IconName>,
        status: Option<TraceStatus>,
    ) -> Self {
        Self {
            line: TraceLine::new()
                .status(status)
                .when_some(icon, |line, icon| {
                    line.child(TraceIcon::new().child(Icon::new(icon)))
                })
                .title(title),
            label,
            locked: false,
            group: None,
        }
    }

    pub fn note(mut self, text: String) -> Self {
        self.label.push_str(" · ");
        self.label.push_str(&text);
        self.line = self.line.child(
            TraceDescription::new(text)
                .max_w(relative(0.4))
                .flex_shrink_1()
                .truncate(),
        );
        self
    }
}

#[derive(Clone, Default)]
struct GroupScroll(Rc<RefCell<Option<GroupScrollState>>>);

#[derive(Clone, Default)]
struct GroupScrollState {
    handle: ScrollHandle,
    target: Rc<RefCell<Option<String>>>,
}

#[derive(IntoElement)]
struct ToolGroup {
    id: String,
    items: AnyElement,
    scroll: GroupScroll,
}

impl RenderOnce for ToolGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window
            .use_keyed_state((ElementId::from(self.id.clone()), "scroll"), cx, |_, _| {
                GroupScrollState::default()
            })
            .read(cx)
            .clone();
        let viewport = ActivityViewport::new(self.id, self.items, state.handle.clone());
        self.scroll.0.replace(Some(state));
        viewport
    }
}

#[derive(Clone, PartialEq, Eq)]
struct ToolTitle {
    text: String,
    preview: Option<String>,
    status: ToolStatus,
    duration_ms: Option<u64>,
}

struct ToolTitleLayout {
    title: ToolTitle,
    generation: Rc<()>,
    fits: bool,
    stack_duration: bool,
}

impl ToolTitleLayout {
    fn new(title: ToolTitle) -> Self {
        Self {
            title,
            generation: Rc::new(()),
            fits: false,
            stack_duration: false,
        }
    }
}

enum ToolTitleChange {
    Fits(bool),
    StackDuration(bool),
}

#[derive(IntoElement)]
struct MeasuredToolStep {
    key: String,
    row: String,
    tool: Rc<Tool>,
    title: ToolTitle,
    group: Option<GroupScroll>,
    owner: WeakEntity<HomeView>,
}

impl RenderOnce for MeasuredToolStep {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = format!("tool-title-{}-{}-{}", self.key, self.row, self.tool.id);
        let layout = window.use_keyed_state((ElementId::from(id.clone()), "layout"), cx, |_, _| {
            ToolTitleLayout::new(self.title.clone())
        });
        if layout.read(cx).title != self.title {
            layout.update(cx, |layout, _| {
                *layout = ToolTitleLayout::new(self.title.clone())
            });
        }
        let state = layout.read(cx);
        let fits = state.fits;
        let stacked = state.stack_duration;
        let generation = state.generation.clone();
        let layout = layout.downgrade();
        let owner = self.owner.clone();
        let key = self.key.clone();
        let row = self.row.clone();
        let tool_id = self.tool.id.clone();
        let expected = self.title.clone();
        let title_id = format!(
            "{id}-{:?}-{:?}-{:?}",
            self.title.status, self.title.preview, self.title.duration_ms
        );
        let update = Rc::new(move |change, cx: &mut App| {
            let Ok(Some((scroller, positions))) = owner.read_with(cx, |home, cx| {
                let view = home.views.get(&key)?;
                if home.shown_key.as_deref() != Some(key.as_str())
                    || view.preview != expected.preview
                    || view.tools.owner(&tool_id) != Some(row.as_str())
                {
                    return None;
                }
                let current = view.tools.shared_tool(&tool_id)?;
                if current.status != expected.status
                    || current.duration_ms != expected.duration_ms
                    || tool_title(current, cx) != expected.text
                {
                    return None;
                }
                Some((view.scroller.downgrade(), view.row_positions.clone()))
            }) else {
                return;
            };
            let changed = layout
                .update(cx, |layout, cx| {
                    if !Rc::ptr_eq(&layout.generation, &generation) {
                        return false;
                    }
                    let (current, next) = match change {
                        ToolTitleChange::Fits(fits) => (&mut layout.fits, fits),
                        ToolTitleChange::StackDuration(stacked) => {
                            (&mut layout.stack_duration, stacked)
                        }
                    };
                    if *current == next {
                        return false;
                    }
                    *current = next;
                    cx.notify();
                    true
                })
                .unwrap_or(false);
            if changed {
                super::remeasure_row(&scroller, &positions, &row, cx);
            }
        });
        let recovers_input = tool_details::can_repeat_title_input(&self.tool);
        let title =
            TraceTitle::new(self.title.text.clone())
                .id(title_id)
                .when(recovers_input, |title| {
                    let update = update.clone();
                    title.on_truncation_change(move |truncated, _, cx| {
                        update(ToolTitleChange::Fits(!truncated), cx);
                    })
                });

        let step = self
            .owner
            .read_with(cx, |home, cx| {
                home.render_tool_step(
                    (&self.key, &self.row),
                    &self.tool,
                    self.group,
                    (title, self.title.text),
                    (recovers_input.then_some(fits), stacked),
                    cx,
                )
            })
            .unwrap_or_else(|_| div().into_any_element());

        let Some(duration) = elapsed_tool_ms(&self.tool) else {
            return step;
        };
        let rem = window.rem_size();
        let style = window.text_style();
        let width = |text: String, size: Pixels| {
            let run = style.to_run(text.len());
            window
                .text_system()
                .shape_line(text.into(), size, &[run], None)
                .width
        };
        let action = width(tool_action(&self.tool, cx), rem * 0.875);
        let timing = width(super::metadata::tool_duration_label(duration), rem * 0.75);
        let nested = nested_failure_count(&self.tool, cx)
            .map_or(px(0.), |label| width(label, rem * 0.875) + rem * 0.5);
        // Reserve the icon, disclosure, and gaps before deciding that the
        // shortest useful title can share a line with the elapsed time.
        let minimum_inline = action + timing + nested + rem * 3.5;
        div()
            .relative()
            .w_full()
            .min_w_0()
            .child(step)
            .child(
                canvas(
                    move |bounds, window, cx| {
                        let next = bounds.size.width < minimum_inline;
                        if next != stacked {
                            let update = update.clone();
                            window.defer(cx, move |_, cx| {
                                update(ToolTitleChange::StackDuration(next), cx);
                            });
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full(),
            )
            .into_any_element()
    }
}

fn elapsed_tool_ms(tool: &Tool) -> Option<u64> {
    tool.duration_ms
        .filter(|_| matches!(tool.status, ToolStatus::Complete | ToolStatus::Failed))
}

fn nested_failure_count(tool: &Tool, cx: &App) -> Option<String> {
    let failed = tool
        .nested
        .calls
        .iter()
        .filter(|call| call.status == ToolStatus::Failed)
        .count();
    (failed > 0).then(|| super::tool_preview::count(cx, "tool-preview-nested-failed", failed))
}

fn reveal_group_step(
    id: String,
    group: GroupScroll,
    history: Rc<RefCell<Option<String>>>,
    landing: Option<Rc<landing::Request>>,
) -> impl IntoElement {
    canvas(
        move |bounds, window, cx| {
            let Some(state) = group.0.borrow().clone() else {
                return;
            };
            let viewport = state
                .handle
                .bounds()
                .intersect(&window.content_mask().bounds);
            let opening = (window.rem_size() * 2.5).min(viewport.size.height);
            let historical = history.borrow().as_deref() == Some(&id);
            if !historical && state.target.borrow().as_deref() != Some(&id) {
                return;
            }
            if opening.is_zero() || bounds.size.height < opening {
                if historical && let Some(request) = &landing {
                    request.wait_for_inner_scroll();
                }
                return;
            }
            let offset = state.handle.offset();
            let delta = if bounds.top() < viewport.top() {
                viewport.top() - bounds.top()
            } else {
                (viewport.bottom() - (bounds.top() + opening)).min(Pixels::ZERO)
            };
            let y = (offset.y + delta).clamp(-state.handle.max_offset().y, Pixels::ZERO);
            if y == offset.y && !delta.is_zero() {
                return;
            }
            if historical {
                history.borrow_mut().take();
            } else {
                state.target.borrow_mut().take();
            }
            if y != offset.y {
                if historical && let Some(request) = &landing {
                    request.wait_for_inner_scroll();
                }
                window.defer(cx, move |window, _| {
                    if state.handle.offset() == offset {
                        state.handle.set_offset(point(offset.x, y));
                        window.refresh();
                    }
                });
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

pub(super) fn tool_preview_id(tool: &Tool) -> String {
    format!("tool-preview-{}", tool.id)
}

fn activity_open(open: &HashMap<String, bool>, item: &Activity) -> bool {
    match item {
        Activity::Tool(tool) => open.get(&tool_preview_id(tool)).copied(),
        Activity::Text { id, .. } => open.get(id).copied(),
    }
    .unwrap_or(false)
}

pub(super) fn block_open(open: &HashMap<String, bool>, block: &ActivityBlock<'_>) -> bool {
    match block {
        ActivityBlock::Group { items: [item], .. } => activity_open(open, item),
        ActivityBlock::Group { id, items } => open
            .get(id)
            .copied()
            .unwrap_or_else(|| items.iter().any(|item| activity_open(open, item))),
        ActivityBlock::Message(_) => false,
    }
}

pub(super) fn tool_failed(tool: &Tool) -> bool {
    tool.status == ToolStatus::Failed
        || tool
            .nested
            .calls
            .iter()
            .any(|call| call.status == ToolStatus::Failed)
}
impl Disclosure {
    pub fn resource(title: String) -> Self {
        Self { title }
    }
}

impl HomeView {
    pub(super) fn fold(
        &self,
        location: (&str, &str),
        id: &str,
        heading: Disclosure,
        default: bool,
        content: AnyElement,
        cx: &App,
    ) -> AnyElement {
        let (key, row) = location;
        let open = self
            .views
            .get(key)
            .and_then(|v| v.process_open.get(id))
            .copied()
            .unwrap_or(default);
        let owner = self.history_list.read(cx).delegate().owner.clone();
        let key = key.to_owned();
        let id = id.to_owned();
        let target = id.clone();
        let row = row.to_owned();
        let action = Rc::new(move |_: &mut Window, cx: &mut App| {
            let _ = owner.update(cx, |this, cx| {
                this.toggle_process(&key, &row, &target, open, cx)
            });
        });
        let arrow = div().flex_none().child(
            Icon::new(if open {
                IconName::ChevronDown
            } else {
                IconName::ChevronRight
            })
            .size_3(),
        );
        let marker_content = MarkerContent::new()
            .min_w_0()
            .whitespace_nowrap()
            .text_ellipsis()
            .text(heading.title.clone());
        let marker = activity_marker(marker_content, None, false, false, cx).child(arrow);
        #[cfg(feature = "performance")]
        let marker = crate::performance::measure("resource_marker", false, marker);
        let trigger = marker_trigger(
            id,
            heading.title,
            marker,
            Some(open),
            Some(action as MarkerAction),
            cx,
        );
        v_flex()
            .w_full()
            .min_w_0()
            .when(open, |s| s.gap_1())
            .child(trigger)
            .child(
                Collapsible::new()
                    .w_full()
                    .min_w_0()
                    .open(open)
                    .content(content),
            )
            .into_any_element()
    }

    pub(super) fn trace_fold(
        &self,
        (key, row): (&str, &str),
        id: &str,
        mut heading: TraceHeading,
        default: bool,
        build_body: impl FnOnce() -> AnyElement,
        cx: &App,
    ) -> AnyElement {
        let view = &self.views[key];
        let landing = view
            .history_landing
            .current(view.preview.as_deref())
            .filter(|request| request.matches(row, Some(id)))
            .cloned();
        if let Some(request) = landing.clone() {
            let group = heading.group.clone();
            heading.line = heading.line.relative().child(
                canvas(
                    move |bounds, window, _| {
                        let offset = group.as_ref().and_then(|group| {
                            group
                                .0
                                .borrow()
                                .as_ref()
                                .map(|state| state.handle.offset().y)
                        });
                        request.measure(bounds, offset, window);
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full(),
            );
        }
        let open = heading.locked || view.process_open.get(id).copied().unwrap_or(default);
        let body = TraceCollapsibleContent::new().when(open, |body| body.child(build_body()));
        if heading.locked {
            return v_flex()
                .w_full()
                .min_w_0()
                .child(heading.line)
                .child(body)
                .into_any_element();
        }

        let owner = self.history_list.read(cx).delegate().owner.clone();
        let preview = view.preview.clone();
        let history = view.history_tool_reveal.clone();
        let key = key.to_owned();
        let row = row.to_owned();
        let id = id.to_owned();
        let reveal = heading.group.clone();
        let reveal_id = id.clone();
        let disclosure = TraceCollapsible::new(format!("{key}-{id}"))
            .open(open, move |next, _, cx| {
                let _ = owner.update(cx, |home, cx| {
                    if home.shown_key.as_deref() != Some(&key)
                        || !home
                            .views
                            .get(&key)
                            .is_some_and(|view| view.preview == preview)
                    {
                        return;
                    }
                    if let Some(tool_id) = id.strip_prefix("tool-preview-")
                        && home.views[&key].tools.owner(tool_id) != Some(row.as_str())
                    {
                        return;
                    }
                    let view = &home.views[&key];
                    if next && view.row_positions.borrow().contains_key(&row) {
                        view.scroller.update(cx, |scroller, cx| {
                            if scroller.is_following_tail() {
                                // Hold the current reading offset before the expanded row grows.
                                scroller.scroll_to_offset(scroller.logical_scroll_top(), cx);
                            }
                        });
                    }
                    home.set_process_open(&key, &row, &id, default, next, cx);
                    if let Some(view) = home.views.get_mut(&key) {
                        view.history_tool_reveal.borrow_mut().take();
                        view.history_landing.clear();
                    }
                    if let Some(group) = &heading.group
                        && let Some(scroll) = group.0.borrow().as_ref()
                    {
                        let mut target = scroll.target.borrow_mut();
                        if next {
                            *target = Some(id.clone());
                        } else if target.as_deref() == Some(&id) {
                            *target = None;
                        }
                    }
                });
            })
            .trigger(
                TraceCollapsibleTrigger::new()
                    .accessibility_label(heading.label)
                    .line(heading.line),
            )
            .content(body);
        div()
            .relative()
            .w_full()
            .min_w_0()
            .child(disclosure)
            .when_some(reveal, |step, group| {
                step.child(reveal_group_step(reveal_id, group, history, landing))
            })
            .into_any_element()
    }

    pub(super) fn render_block(
        &self,
        key: &str,
        row: &str,
        block: ActivityBlock<'_>,
        current: bool,
        cx: &App,
    ) -> AnyElement {
        match block {
            ActivityBlock::Message(Activity::Text { id, text, .. }) => Message::new()
                .content(
                    MessageContent::new().child(
                        self.text_view(key, row, id.clone(), text.clone(), cx)
                            .stream_fade(),
                    ),
                )
                .into_any_element(),
            ActivityBlock::Message(_) => unreachable!("Only assistant prose separates groups"),
            ActivityBlock::Group { id, items } => {
                if let [item] = items {
                    return self.render_activity(key, row, item, None, cx);
                }
                let tools: Vec<_> = items
                    .iter()
                    .filter_map(|a| {
                        if let Activity::Tool(tool) = a {
                            Some(tool)
                        } else {
                            None
                        }
                    })
                    .collect();
                let running_tool = current
                    .then(|| {
                        tools
                            .iter()
                            .rev()
                            .find(|tool| tool.status == ToolStatus::Running)
                    })
                    .flatten();
                let thinking = items.iter().any(|item| {
                    matches!(
                        item,
                        Activity::Text {
                            thinking: true,
                            running: true,
                            ..
                        }
                    )
                });
                let title = if let Some(tool) = running_tool {
                    tool_title(tool, cx)
                } else if thinking {
                    t(cx, "conversation-thinking-running")
                } else if tools.is_empty() {
                    t(cx, "conversation-thinking-content")
                } else {
                    group_summary(&tools, cx)
                };
                let failed = tools.iter().filter(|tool| tool_failed(tool)).count();
                let status = if running_tool.is_some() || thinking {
                    Some(TraceStatus::Running)
                } else if failed > 0 {
                    Some(TraceStatus::Error)
                } else {
                    None
                };
                let mut heading = TraceHeading::activity(
                    title,
                    (failed > 0).then_some(IconName::CircleAlert),
                    status,
                );
                if failed > 0 {
                    heading = heading.note(super::tool_preview::count(
                        cx,
                        "tool-preview-failed-steps",
                        failed,
                    ));
                }
                let open = &self.views[key].process_open;
                let keep_visible =
                    !open.is_empty() && items.iter().any(|item| activity_open(open, item));
                let group = self.trace_fold(
                    (key, row),
                    &id,
                    heading,
                    keep_visible,
                    || {
                        let scroll = GroupScroll::default();
                        let items = Trace::new()
                            .children(items.iter().map(|item| {
                                self.render_activity(key, row, item, Some(scroll.clone()), cx)
                            }))
                            .into_any_element();
                        ToolGroup {
                            id: format!("{key}-{id}"),
                            items,
                            scroll,
                        }
                        .into_any_element()
                    },
                    cx,
                );
                #[cfg(feature = "performance")]
                let group = crate::performance::measure(
                    "group_trace",
                    running_tool.is_some() || thinking,
                    group,
                );
                group
            }
        }
    }

    fn render_activity(
        &self,
        key: &str,
        row: &str,
        item: &Activity,
        group: Option<GroupScroll>,
        cx: &App,
    ) -> AnyElement {
        match item {
            Activity::Tool(tool) => {
                let step = self.render_tool(key, row, tool, group, cx);
                #[cfg(feature = "performance")]
                let step = crate::performance::measure(
                    "tool_trace",
                    tool.status == ToolStatus::Running,
                    step,
                );
                step
            }
            Activity::Text {
                id, text, running, ..
            } => {
                let mut heading = TraceHeading::activity(
                    t(
                        cx,
                        if *running {
                            "conversation-thinking-running"
                        } else {
                            "conversation-thinking-content"
                        },
                    ),
                    Some(IconName::Lightbulb),
                    (*running).then_some(TraceStatus::Running),
                );
                if text.trim().is_empty() {
                    return heading.line.into_any_element();
                }
                heading.group = group;
                self.trace_fold(
                    (key, row),
                    id,
                    heading,
                    false,
                    || {
                        self.text_view(key, row, id.clone(), text.clone(), cx)
                            .stream_fade()
                            .into_any_element()
                    },
                    cx,
                )
            }
        }
    }

    fn render_tool(
        &self,
        key: &str,
        row: &str,
        tool: &Tool,
        group: Option<GroupScroll>,
        cx: &App,
    ) -> AnyElement {
        let title = tool_title(tool, cx);
        if (tool_details::can_repeat_title_input(tool) || elapsed_tool_ms(tool).is_some())
            && let Some(tool) = self.views[key].tools.shared_tool(&tool.id)
        {
            return MeasuredToolStep {
                key: key.to_owned(),
                row: row.to_owned(),
                tool: tool.clone(),
                title: ToolTitle {
                    text: title,
                    preview: self.views[key].preview.clone(),
                    status: tool.status,
                    duration_ms: tool.duration_ms,
                },
                group,
                owner: self.history_list.read(cx).delegate().owner.clone(),
            }
            .into_any_element();
        }
        self.render_tool_step(
            (key, row),
            tool,
            group,
            (TraceTitle::new(title.clone()), title),
            (None, false),
            cx,
        )
    }

    fn render_tool_step(
        &self,
        (key, row): (&str, &str),
        tool: &Tool,
        group: Option<GroupScroll>,
        (title, label): (TraceTitle, String),
        (title_fits, stack_duration): (Option<bool>, bool),
        cx: &App,
    ) -> AnyElement {
        let status = match tool.status {
            ToolStatus::Running => Some(TraceStatus::Running),
            ToolStatus::Failed => Some(TraceStatus::Error),
            ToolStatus::Complete | ToolStatus::Unfinished => None,
        };
        let nested = nested_failure_count(tool, cx);
        let icon = if nested.is_some() && tool.status != ToolStatus::Failed {
            IconName::CircleAlert
        } else {
            tool.kind().icon()
        };
        let mut heading = TraceHeading::with_title(title, label, Some(icon), status);
        if let Some(nested) = nested {
            heading = heading.note(nested);
        }
        if let Some(diagnostic) = tool_details::failure_excerpt(tool) {
            heading = heading.note(diagnostic.to_owned());
        }
        if let Some(duration) = elapsed_tool_ms(tool) {
            let mut args = FluentArgs::new();
            args.set("milliseconds", duration.to_string());
            let description = t_with_args(cx, "tool-trace-duration", &args);
            heading.label.push_str(" · ");
            heading.label.push_str(&description);
            let timing = div()
                .id(format!("tool-duration-{}", tool.id))
                .test_support()
                .role(Role::Label)
                .aria_label(description)
                .flex_none()
                .max_w_full()
                .child(
                    div()
                        .id("formatted")
                        .child(
                            TraceDescription::new(super::metadata::tool_duration_label(duration))
                                .text_xs(),
                        )
                        .a11y_disabled(true),
                );
            heading.line = if stack_duration {
                TraceLine::new()
                    .status(status)
                    .flex_col()
                    .items_start()
                    .gap_0()
                    .child(heading.line)
                    .child(timing)
            } else {
                heading.line.child(timing)
            };
        }
        let fits = title_fits.unwrap_or(false);
        if !tool_details::has_detail(tool, fits) {
            return if title_fits.is_some() {
                // Measure against the same trailing space as the interactive row.
                // The disclosure itself must not change the truncation decision.
                div()
                    .flex_row_dir(cx)
                    .max_w_full()
                    .min_w_0()
                    .items_center()
                    .gap_1()
                    .child(heading.line)
                    .child(TraceIcon::new())
                    .into_any_element()
            } else {
                heading.line.into_any_element()
            };
        }
        heading.group = group;
        self.trace_fold(
            (key, row),
            &tool_preview_id(tool),
            heading,
            false,
            || self.render_tool_preview(key, tool, fits, cx),
            cx,
        )
    }
}

pub(super) fn tool_action(tool: &Tool, cx: &App) -> String {
    let mut args = FluentArgs::new();
    args.set(
        "state",
        match tool.status {
            ToolStatus::Running => "running",
            ToolStatus::Complete => "complete",
            ToolStatus::Failed => "failed",
            ToolStatus::Unfinished => "unfinished",
        },
    );
    args.set("name", tool.name.clone());
    t_with_args(cx, tool.kind().action_key(), &args)
}

pub(super) fn tool_title(tool: &Tool, cx: &App) -> String {
    let mut args = FluentArgs::new();
    args.set("action", tool_action(tool, cx));
    args.set(
        "summary",
        tool.summary().unwrap_or_default().replace('\n', " "),
    );
    if tool.kind() == ToolKind::Shell {
        args.set(
            "shell",
            if tool.name == "powershell" {
                "PowerShell"
            } else {
                "Bash"
            },
        );
        t_with_args(cx, "conversation-shell-line", &args)
            .trim()
            .to_owned()
    } else {
        t_with_args(cx, "conversation-tool-line", &args)
            .trim()
            .to_owned()
    }
}

fn group_summary(tools: &[&Tool], cx: &App) -> String {
    let categories = [
        (ToolKind::Skill, "conversation-tool-group-skill"),
        (ToolKind::Read, "conversation-tool-group-read"),
        (ToolKind::Search, "conversation-tool-group-search"),
        (ToolKind::Shell, "conversation-tool-group-bash"),
        (ToolKind::Edit, "conversation-tool-group-edit"),
        (ToolKind::Other, "conversation-tool-group"),
    ];
    let category = |tool: &&Tool| match tool.kind() {
        ToolKind::Find | ToolKind::List => ToolKind::Search,
        ToolKind::Write => ToolKind::Edit,
        kind => kind,
    };
    let mut parts = vec![];
    for (kind, key) in categories {
        let count = tools.iter().filter(|tool| category(tool) == kind).count();
        if count == 0 {
            continue;
        }
        let mut args = FluentArgs::new();
        args.set("count", count);
        parts.push(t_with_args(cx, key, &args));
    }
    let failures: BTreeSet<_> = tools
        .iter()
        .filter(|tool| tool.status == ToolStatus::Failed)
        .map(|tool| tool_action(tool, cx))
        .collect();
    parts.extend(failures);
    // Independent category labels, not fragments of a translated sentence.
    parts.join(" · ")
}
pub(in crate::home) use gupi_conversation::quotes::code_fence;

#[cfg(test)]
mod tests {
    use super::MarkerAction;
    use super::activity_marker;
    use super::group_summary;
    use super::marker_trigger;
    use super::tool_action;
    use crate::home::messages::activity::Tool;
    use crate::home::messages::activity::ToolStatus;
    use gpui_kit::AppContext;
    use gpui_kit::Context;
    use gpui_kit::InteractiveElement;
    use gpui_kit::IntoElement;
    use gpui_kit::Modifiers;
    use gpui_kit::ParentElement;
    use gpui_kit::Render;
    use gpui_kit::Styled;
    use gpui_kit::TestAppContext;
    use gpui_kit::Window;
    use gpui_kit::component::Root;
    use gpui_kit::component::marker::MarkerContent;
    use gpui_kit::div;
    use gpui_kit::px;
    use gpui_kit::size;
    use gpui_kit::test::TestWindowExt as _;
    use std::cell::Cell;
    use std::rc::Rc;

    struct MarkerFixture(Rc<Cell<usize>>);

    impl Render for MarkerFixture {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let activations = self.0.clone();
            let action: MarkerAction = Rc::new(move |_, _| activations.set(activations.get() + 1));
            div().w(px(500.)).child(marker_trigger(
                "test-marker".into(),
                "Run command".into(),
                activity_marker(
                    MarkerContent::new().child(
                        div()
                            .id("marker-label")
                            .debug_selector(|| "marker-label".into())
                            .child("Run command"),
                    ),
                    None,
                    false,
                    false,
                    cx,
                ),
                None,
                Some(action),
                cx,
            ))
        }
    }

    #[gpui_kit::test]
    fn marker_is_left_aligned_and_activates_with_keyboard_and_pointer(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::host::install_headless(cx);
            gupi_settings::i18n::apply(Default::default(), cx);
        });
        let activations = Rc::new(Cell::new(0));
        let (_, visual) = cx.add_window_view(|window, cx| {
            let view = cx.new(|_| MarkerFixture(activations.clone()));
            Root::new(view, window, cx)
        });
        visual.simulate_resize(size(px(600.), px(200.)));
        visual.run_until_parked();
        visual.update(|window, cx| window.draw(cx).clear(cx));
        assert!(visual.debug_bounds("marker-label").unwrap().left() < px(30.));
        visual.update(|window, cx| {
            window.focus_next(cx);
            window.draw(cx).clear(cx);
        });
        visual.update(|window, cx| {
            window.press("enter", cx);
            window.press("space", cx);
        });
        assert_eq!(activations.get(), 2);
        let bounds = visual.debug_bounds("test-marker").unwrap();
        visual.simulate_click(bounds.center(), Modifiers::default());
        assert_eq!(activations.get(), 3);
    }

    #[gpui_kit::test]
    fn group_summary_identifies_failure_without_calling_successful_tools_failed(
        cx: &mut TestAppContext,
    ) {
        cx.update(|cx| gupi_settings::i18n::apply(Default::default(), cx));
        let tool = |id: &str, status| Tool {
            id: id.into(),
            entries: vec![],
            name: "bash".into(),
            args: None,
            result: serde_json::Value::Null.into(),
            status,
            duration_ms: None,
            nested: Default::default(),
        };
        let complete = tool("complete", ToolStatus::Complete);
        let failed = tool("failed", ToolStatus::Failed);
        cx.update(|cx| {
            let summary = group_summary(&[&complete, &failed], cx);
            assert!(summary.contains(&tool_action(&failed, cx)));
            assert!(!summary.contains(&tool_action(&complete, cx)));
            assert!(!group_summary(&[&complete], cx).contains(&tool_action(&failed, cx)));
        });
    }

    #[gpui_kit::test]
    fn group_summary_counts_search_find_and_list_together(cx: &mut TestAppContext) {
        cx.update(|cx| gupi_settings::i18n::apply(Default::default(), cx));
        let tools = ["grep", "find", "ls"].map(|name| Tool {
            id: name.into(),
            entries: vec![],
            name: name.into(),
            args: None,
            result: serde_json::Value::Null.into(),
            status: ToolStatus::Complete,
            duration_ms: None,
            nested: Default::default(),
        });
        cx.update(|cx| {
            let mut args = super::FluentArgs::new();
            args.set("count", tools.len());
            assert_eq!(
                group_summary(&tools.each_ref(), cx),
                super::t_with_args(cx, "conversation-tool-group-search", &args)
            );
        });
    }
}
