pub(super) mod canvas;
mod graph;
mod presentation;
use super::*;
use gpui_kit::component::IndexPath;
use gpui_kit::component::list::List;
use gpui_kit::component::list::ListDelegate;
use gpui_kit::component::menu::ContextMenuExt;
use gpui_kit::component::menu::DropdownMenu;
use gpui_kit::component::menu::PopupMenuItem;
use gpui_kit::component::tag::Tag;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{Icon, StyledExt as _};
use gpui_kit::prelude::FluentBuilder;
use gupi_conversation::history::HistoryGraph;
use gupi_conversation::history::HistoryRow;
pub(super) struct HistoryDelegate {
    pub rows: Rc<Vec<HistoryRow>>,
    pub graph: Rc<HistoryGraph>,
    pub lane_offset: usize,
    pub preview_id: Option<String>,
    wheel_remainder: f32,
    pub session: String,
    pub selected_id: Option<String>,
    pub forkable: HashSet<String>,
    pub can_fork: bool,
    pub can_navigate: bool,
    pub owner: WeakEntity<HomeView>,
}
impl HistoryDelegate {
    pub fn new(owner: WeakEntity<HomeView>) -> Self {
        Self {
            rows: Rc::new(vec![]),
            graph: Rc::default(),
            lane_offset: 0,
            preview_id: None,
            wheel_remainder: 0.,
            session: String::new(),
            selected_id: None,
            forkable: HashSet::new(),
            can_fork: false,
            can_navigate: false,
            owner,
        }
    }
    fn reveal_selected(&mut self) {
        if let Some(lane) = self
            .selected_id
            .as_ref()
            .and_then(|id| self.rows.iter().position(|row| &row.id == id))
            .and_then(|ix| self.graph.nodes.get(ix))
            .copied()
        {
            if lane < self.lane_offset {
                self.lane_offset = lane;
            }
            if lane >= self.lane_offset + graph::VISIBLE_LANES {
                self.lane_offset = lane + 1 - graph::VISIBLE_LANES;
            }
        }
        self.lane_offset = self
            .lane_offset
            .min(self.graph.lanes.len().saturating_sub(graph::VISIBLE_LANES));
    }
    pub(super) fn pan(&mut self, delta: isize) {
        self.lane_offset = self
            .lane_offset
            .saturating_add_signed(delta)
            .min(self.graph.lanes.len().saturating_sub(graph::VISIBLE_LANES));
    }
}
impl ListDelegate for HistoryDelegate {
    type Item = presentation::HistoryListItem;
    fn items_count(&self, _: usize, _: &App) -> usize {
        self.rows.len()
    }
    fn set_selected_index(
        &mut self,
        ix: Option<IndexPath>,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) {
        self.selected_id = ix.and_then(|i| self.rows.get(i.row)).map(|r| r.id.clone());
        self.reveal_selected();
    }
    fn render_item(
        &mut self,
        ix: IndexPath,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Option<Self::Item> {
        let row = self.rows.get(ix.row)?.clone();
        let id = row.id.clone();
        let owner = self.owner.clone();
        let session = self.session.clone();
        let forkable = self.can_fork && self.forkable.contains(&id);
        let can_navigate = self.can_navigate;
        let mut content = h_flex().w_full().min_w_0().h(px(graph::ROW_HEIGHT));
        let history_graph = self.graph.clone();
        let start = self.lane_offset;
        let current = row.current;
        let preview = self.preview_id.as_deref() == Some(id.as_str());
        content = content.child(
            div()
                .id(format!("history-graph-{}", id))
                .w(px(graph::column_width(history_graph.lanes.len())))
                .h(px(graph::ROW_HEIGHT))
                .flex_shrink_0()
                .overflow_hidden()
                .on_scroll(cx.listener(|list, event: &ScrollEvent, window, cx| {
                    let delta = event.delta.pixel_delta(window.line_height());
                    let horizontal = if event.modifiers.shift {
                        delta.x + delta.y
                    } else {
                        delta.x
                    };
                    if horizontal.abs() > delta.y.abs() || event.modifiers.shift {
                        let delegate = list.delegate_mut();
                        delegate.wheel_remainder -= f32::from(horizontal);
                        let steps = (delegate.wheel_remainder / graph::LANE_WIDTH).trunc() as isize;
                        delegate.wheel_remainder -= steps as f32 * graph::LANE_WIDTH;
                        delegate.pan(steps);
                        cx.stop_propagation();
                        cx.notify();
                    }
                }))
                .child(
                    canvas(
                        move |_, _, _| (),
                        move |bounds, (), window, cx| {
                            graph::paint_row(
                                &history_graph,
                                ix.row,
                                start,
                                current,
                                preview,
                                bounds,
                                window,
                                cx,
                            );
                        },
                    )
                    .size_full(),
                ),
        );
        let (icon, color, role_label) = presentation::role(&row, cx);
        let title = if row.title.is_empty() {
            role_label.clone()
        } else {
            row.title.clone()
        };
        let timestamp =
            presentation::tooltip(&row, self.preview_id.as_deref() == Some(id.as_str()), cx);
        let accessible_title = format!("{role_label}: {title}");
        let mut message = h_flex()
            .pl_2()
            .flex_1()
            .min_w_0()
            .items_center()
            .gap_2()
            .child(Icon::new(icon).size_4().flex_none().text_color(color))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_sm()
                    .text_color(if presentation::is_process(row.kind) {
                        cx.theme().muted_foreground
                    } else {
                        cx.theme().foreground
                    })
                    .truncate()
                    .child(title),
            );
        if let Some(label) = &row.label {
            message = message.child(
                Tag::secondary()
                    .small()
                    .max_w(px(80.))
                    .child(div().truncate().child(label.clone())),
            );
        }
        content = content.child(message);
        Some(presentation::HistoryListItem::new(
            id.clone(),
            div()
                .id(format!("history-menu-{id}"))
                .aria_label(accessible_title)
                .tooltip(move |window, cx| Tooltip::new(timestamp.clone()).build(window, cx))
                .w_full()
                .h(px(graph::ROW_HEIGHT))
                .pr_2()
                .child(content)
                .context_menu(move |menu, _, cx| {
                    let owner = owner.clone();
                    let key = session.clone();
                    let id = id.clone();
                    let navigate_owner = owner.clone();
                    let navigate_key = key.clone();
                    let navigate_id = id.clone();
                    menu.item(
                        PopupMenuItem::new(t(cx, "conversation-continue"))
                            .disabled(!can_navigate)
                            .on_click(move |_, window, cx| {
                                let _ = navigate_owner.update(cx, |this, cx| {
                                    this.continue_from(
                                        &navigate_key,
                                        navigate_id.clone(),
                                        window,
                                        cx,
                                    );
                                });
                            }),
                    )
                    .item(
                        PopupMenuItem::new(t(cx, "conversation-fork"))
                            .disabled(!forkable)
                            .on_click(move |_, _, cx| {
                                let _ = owner.update(cx, |this, cx| {
                                    this.state.update(cx, |s, cx| s.fork(&key, id.clone(), cx))
                                });
                            }),
                    )
                }),
        ))
    }
}
impl HomeView {
    fn refresh_history_options(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(view) = self.shown_key.as_ref().and_then(|key| self.views.get(key)) {
            view.history_canvas
                .update(cx, |canvas, cx| canvas.clear_pointer(cx));
        }
        self.sync(true, window, cx);
        if self.history_view == HistoryView::List {
            self.history_list
                .update(cx, |list, cx| list.scroll_to_selected_item(window, cx));
        }
        cx.notify();
    }
    pub(super) fn history_focus_handle(&self, cx: &App) -> FocusHandle {
        if self.history_view == HistoryView::Tree
            && let Some(view) = self.shown_key.as_ref().and_then(|key| self.views.get(key))
        {
            view.history_canvas.focus_handle(cx)
        } else {
            self.history_list.focus_handle(cx)
        }
    }
    pub(super) fn render_history_card(
        &self,
        active: bool,
        width: Pixels,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        div()
            .size_full()
            .p_2()
            .child(
                div()
                    .size_full()
                    .min_h_0()
                    .rounded(cx.theme().radius_lg)
                    .border_1()
                    .border_color(cx.theme().border)
                    .bg(cx.theme().popover)
                    .text_color(cx.theme().popover_foreground)
                    .shadow_md()
                    .child(
                        div()
                            .size_full()
                            .rounded(cx.theme().radius_lg)
                            .overflow_hidden()
                            .child(if active {
                                self.render_history(width, cx)
                            } else {
                                self.render_history_exit(cx).into_any_element()
                            }),
                    ),
            )
            .into_any_element()
    }

    fn render_history_exit(&self, cx: &App) -> impl IntoElement {
        let header = h_flex()
            .h_10()
            .px_3()
            .flex_none()
            .text_sm()
            .font_medium()
            .child(t(cx, "history-panel-title"));
        if self.history_view == HistoryView::Tree
            && let Some(view) = self.session_view()
        {
            return v_flex()
                .size_full()
                .child(header)
                .child(canvas::HistoryCanvas::render_exit(&view.history_canvas, cx));
        }
        let list = self.history_list.read(cx);
        let offset = -f32::from(list.scroll_handle().offset().y).min(0.);
        let first = (offset / graph::ROW_HEIGHT) as usize;
        let leading = offset % graph::ROW_HEIGHT;
        v_flex().size_full().child(header).child(
            v_flex().flex_1().min_h_0().overflow_hidden().child(
                v_flex().mt(px(-leading)).children(
                    list.delegate()
                        .rows
                        .iter()
                        .skip(first)
                        .take(
                            (f32::from(list.scroll_handle().bounds().size.height)
                                / graph::ROW_HEIGHT)
                                .ceil() as usize
                                + 2,
                        )
                        .map(|row| {
                            let (icon, color, fallback) = presentation::role(row, cx);
                            h_flex()
                                .h(px(graph::ROW_HEIGHT))
                                .flex_none()
                                .px_3()
                                .gap_2()
                                .when(row.current, |line| line.bg(cx.theme().tokens.list_hover))
                                .child(Icon::new(icon).size_4().text_color(color))
                                .child(div().text_sm().truncate().child(if row.title.is_empty() {
                                    fallback
                                } else {
                                    row.title.clone()
                                }))
                        }),
                ),
            ),
        )
    }

    fn render_history(&self, width: Pixels, cx: &mut Context<Self>) -> AnyElement {
        #[cfg(feature = "performance")]
        let _span = tracing::debug_span!(target: "gupi::performance", "history.render").entered();
        let toolbar = h_flex().px_3().h_10().gap_2().child(
            div()
                .text_sm()
                .font_medium()
                .child(t(cx, "history-panel-title")),
        );
        let display = self.history_view;
        let detail = self.history_detail;
        let scope = self.history_scope;
        let list = self.history_view == HistoryView::List;
        let owner = cx.weak_entity();
        let mut summary = format!(
            "{} · {}",
            t(
                cx,
                if list {
                    "history-view-list"
                } else {
                    "history-view-tree"
                }
            ),
            t(
                cx,
                match detail {
                    HistoryDetail::Brief => "history-level-brief",
                    HistoryDetail::Detailed => "history-level-detailed",
                    HistoryDetail::All => "history-level-all",
                }
            )
        );
        if list && scope == HistoryScope::Branch {
            summary.push_str(" · ");
            summary.push_str(&t(cx, "history-scope-branch"));
        }
        let options = format!("{} · {summary}", t(cx, "history-panel-options"));
        let menu = Button::new("history-options")
            .small()
            .ghost()
            .min_w_0()
            .child(div().min_w_0().text_ellipsis().child(summary))
            .child(Icon::new(IconName::ChevronDown).small().flex_shrink_0())
            .tooltip(options.clone())
            .accessibility_label(options)
            .dropdown_menu(move |mut menu, _, cx| {
                for (value, key) in [
                    (HistoryView::List, "history-view-list"),
                    (HistoryView::Tree, "history-view-tree"),
                ] {
                    let owner = owner.clone();
                    menu = menu.item(
                        PopupMenuItem::new(t(cx, key))
                            .checked(value == display)
                            .on_click(move |_, window, cx| {
                                let _ = owner.update(cx, |this, cx| {
                                    this.history_view = value;
                                    this.refresh_history_options(window, cx);
                                });
                            }),
                    );
                }
                menu = menu.separator();
                for (value, key) in [
                    (HistoryDetail::Brief, "history-level-brief"),
                    (HistoryDetail::Detailed, "history-level-detailed"),
                    (HistoryDetail::All, "history-level-all"),
                ] {
                    let owner = owner.clone();
                    menu = menu.item(
                        PopupMenuItem::new(t(cx, key))
                            .checked(value == detail)
                            .on_click(move |_, window, cx| {
                                let _ = owner.update(cx, |this, cx| {
                                    this.history_detail = value;
                                    this.refresh_history_options(window, cx);
                                });
                            }),
                    );
                }
                if list {
                    menu = menu.separator();
                    for (value, key) in [
                        (HistoryScope::All, "history-scope-all"),
                        (HistoryScope::Branch, "history-scope-branch"),
                    ] {
                        let owner = owner.clone();
                        menu = menu.item(
                            PopupMenuItem::new(t(cx, key))
                                .checked(value == scope)
                                .on_click(move |_, window, cx| {
                                    let _ = owner.update(cx, |this, cx| {
                                        this.history_scope = value;
                                        this.refresh_history_options(window, cx);
                                    });
                                }),
                        );
                    }
                }
                menu
            });
        let toolbar = toolbar.child(div().flex_1()).child(menu);
        let mut panel = v_flex().size_full().min_h_0().child(toolbar);
        if let Some(session) = self.state.read(cx).current() {
            use gupi_conversation::conversation::BodyState;
            match session.body_state() {
                BodyState::New => {
                    return panel
                        .track_focus(&self.history_focus_handle(cx))
                        .child(
                            div()
                                .p_3()
                                .text_sm()
                                .text_color(cx.theme().muted_foreground)
                                .child(t(cx, "history-canvas-empty")),
                        )
                        .into_any_element();
                }
                BodyState::Loading(stage) => {
                    return panel
                        .track_focus(&self.history_focus_handle(cx))
                        .child(content::skeleton(stage, width, cx))
                        .into_any_element();
                }
                BodyState::Failed(error) => {
                    return panel
                        .track_focus(&self.history_focus_handle(cx))
                        .child(self.render_content_error(
                            "retry-history-panel",
                            "history-load-failed",
                            error,
                            cx,
                        ))
                        .into_any_element();
                }
                BodyState::Ready => {}
                BodyState::Refreshing(stage) => panel = panel.child(content::refreshing(stage, cx)),
                BodyState::RefreshFailed(error) => {
                    panel = panel.child(self.render_content_error(
                        "retry-history-panel",
                        "history-refresh-failed",
                        error,
                        cx,
                    ))
                }
            }
        }
        if let Some(source) = self
            .state
            .read(cx)
            .current()
            .and_then(|s| s.info().parent_session.clone())
        {
            panel = panel.child(
                Button::new("fork-source")
                    .ghost()
                    .small()
                    .label(t(cx, "conversation-source"))
                    .tooltip(source.clone())
                    .on_click(move |_, _, cx| cx.reveal_path(std::path::Path::new(&source))),
            );
        }
        if let Some(session) = self.state.read(cx).current() {
            if let Some(error) = session.fork_messages().error() {
                let owner = self.state.clone();
                let key = self.shown_key.clone().unwrap_or_default();
                panel = panel.child(
                    Button::new("fork-options-error")
                        .ghost()
                        .small()
                        .icon(IconName::CircleAlert)
                        .label(t(cx, "conversation-fork-options-retry"))
                        .tooltip(error.to_owned())
                        .on_click(move |_, _, cx| {
                            owner.update(cx, |state, cx| state.refresh_fork_messages(&key, cx))
                        }),
                );
            } else if session.fork_messages().running() {
                panel = panel.child(
                    h_flex()
                        .px_2()
                        .gap_2()
                        .child(gpui_kit::component::spinner::Spinner::new().small())
                        .child(
                            div()
                                .text_xs()
                                .child(t(cx, "conversation-fork-options-loading")),
                        ),
                );
            }
        }
        if self.history_view == HistoryView::Tree {
            if let Some(view) = self.shown_key.as_ref().and_then(|key| self.views.get(key)) {
                return panel
                    .child(div().flex_1().min_h_0().child(view.history_canvas.clone()))
                    .into_any_element();
            }
            return panel
                .child(
                    div()
                        .p_3()
                        .text_sm()
                        .text_color(cx.theme().muted_foreground)
                        .child(t(cx, "history-canvas-empty")),
                )
                .into_any_element();
        }
        let delegate = self.history_list.read(cx).delegate();
        let lanes = delegate.graph.lanes.len();
        let offset = delegate.lane_offset;
        if lanes > graph::VISIBLE_LANES {
            panel = panel.child(
                h_flex()
                    .px_2()
                    .gap_1()
                    .border_b_1()
                    .border_color(cx.theme().border)
                    .child(
                        Button::new("graph-left")
                            .ghost()
                            .xsmall()
                            .icon(IconName::ArrowLeft)
                            .disabled(offset == 0)
                            .tooltip(t(cx, "conversation-graph-left"))
                            .accessibility_label(t(cx, "conversation-graph-left"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.history_list.update(cx, |list, cx| {
                                    list.delegate_mut().pan(-4);
                                    cx.notify();
                                });
                            })),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child(format!(
                                "{}–{} / {}",
                                offset + 1,
                                (offset + graph::VISIBLE_LANES).min(lanes),
                                lanes
                            )),
                    )
                    .child(
                        Button::new("graph-right")
                            .ghost()
                            .xsmall()
                            .icon(IconName::ArrowRight)
                            .disabled(offset + graph::VISIBLE_LANES >= lanes)
                            .tooltip(t(cx, "conversation-graph-right"))
                            .accessibility_label(t(cx, "conversation-graph-right"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.history_list.update(cx, |list, cx| {
                                    list.delegate_mut().pan(4);
                                    cx.notify();
                                });
                            })),
                    )
                    .child(div().flex_1())
                    .child(
                        Button::new("graph-reveal")
                            .ghost()
                            .xsmall()
                            .label(t(cx, "conversation-graph-reveal"))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.history_list.update(cx, |list, cx| {
                                    list.delegate_mut().reveal_selected();
                                    list.scroll_to_selected_item(window, cx);
                                    cx.notify();
                                });
                            })),
                    ),
            );
        }
        panel = panel.child(
            h_flex()
                .h_7()
                .border_b_1()
                .border_color(cx.theme().border)
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .child(
                    div()
                        .w(px(graph::column_width(lanes)))
                        .flex_shrink_0()
                        .pl_2()
                        .child(t(cx, "conversation-graph-column")),
                )
                .child(div().pl_2().child(t(cx, "conversation-graph-message"))),
        );
        panel
            .child(
                List::new(&self.history_list)
                    .p_0()
                    .py(px(12.))
                    .flex_1()
                    .min_h_0(),
            )
            .into_any_element()
    }
}
