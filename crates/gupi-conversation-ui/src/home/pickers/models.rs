use super::*;
use gpui_kit::component::IndexPath;
use gpui_kit::component::list::ListDelegate;
use gpui_kit::component::list::ListItem;
use pi_rpc::protocol::Model;
use serde_json::{Number, Value};

#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ModelKey {
    pub provider: String,
    pub id: String,
}
impl From<&Model> for ModelKey {
    fn from(model: &Model) -> Self {
        Self {
            provider: model.provider.clone(),
            id: model.id.clone(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum MatchQuality {
    Qualified,
    Exact,
    Prefix,
    WordStart,
    Contains,
}

/// Search metadata for one Pi model. The caller owns candidate scope and selection.
#[derive(Clone, PartialEq, Eq)]
pub struct ModelSearch {
    label: Option<String>,
    rank: Option<Number>,
    fields: [String; 5],
    across_fields: [String; 2],
}

impl ModelSearch {
    pub fn new(model: &Model) -> Self {
        let label = model
            .extra
            .get("label")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|label| !label.is_empty())
            .map(str::to_owned);
        Self {
            fields: [
                format!("{}/{}", model.provider, model.id),
                model.id.clone(),
                model.name.clone(),
                model.provider.clone(),
                label.clone().unwrap_or_default(),
            ]
            .map(|field| field.to_lowercase()),
            across_fields: [
                format!("{} {} {}", model.provider, model.id, model.name).to_lowercase(),
                format!("{} · {}", model.name, model.provider).to_lowercase(),
            ],
            rank: model.extra.get("rank").and_then(Value::as_number).cloned(),
            label,
        }
    }

    pub fn label(&self) -> Option<&str> {
        self.label.as_deref()
    }

    pub fn rank(&self) -> f64 {
        self.rank
            .as_ref()
            .and_then(Number::as_f64)
            .filter(|rank| rank.is_finite() && *rank != 0.)
            .unwrap_or(0.)
    }

    /// Takes a trimmed, lowercased query. Empty queries match every candidate equally.
    pub fn quality(&self, query: &str) -> Option<MatchQuality> {
        if query.is_empty() || self.fields[0] == query {
            return Some(MatchQuality::Qualified);
        }
        if self.fields.iter().any(|field| field == query) {
            return Some(MatchQuality::Exact);
        }
        if self.fields.iter().any(|field| field.starts_with(query)) {
            return Some(MatchQuality::Prefix);
        }
        if self.fields.iter().any(|field| {
            field.char_indices().any(|(index, previous)| {
                (previous.is_whitespace() || matches!(previous, '-' | '_' | '/' | '.' | ':'))
                    && field[index + previous.len_utf8()..].starts_with(query)
            })
        }) {
            return Some(MatchQuality::WordStart);
        }
        self.fields
            .iter()
            .chain(&self.across_fields)
            .any(|field| field.contains(query))
            .then_some(MatchQuality::Contains)
    }
}

#[derive(Clone, PartialEq, Eq)]
pub(super) struct ModelOption {
    pub key: ModelKey,
    pub title: String,
    search: ModelSearch,
    reasoning: bool,
    vision: bool,
}
impl From<&Model> for ModelOption {
    fn from(model: &Model) -> Self {
        Self {
            key: ModelKey::from(model),
            title: model.name.clone(),
            search: ModelSearch::new(model),
            reasoning: model.reasoning,
            vision: model
                .extra
                .get("input")
                .and_then(|v| v.as_array())
                .is_some_and(|v| v.iter().any(|v| v == "image")),
        }
    }
}
#[derive(Default)]
pub(super) struct ModelList {
    all: Vec<ModelOption>,
    groups: Vec<(String, Vec<(MatchQuality, usize)>)>,
    query: String,
    current: Option<ModelKey>,
    disabled: bool,
    cursor: Option<ModelKey>,
}

#[derive(Clone)]
pub(super) struct ModelConfirmed(pub ModelKey);

impl EventEmitter<ModelConfirmed> for ListState<ModelList> {}

impl ModelList {
    pub fn replace(
        &mut self,
        all: Vec<ModelOption>,
        current: Option<ModelKey>,
        disabled: bool,
    ) -> bool {
        if self.all == all && self.current == current && self.disabled == disabled {
            return false;
        }
        self.current = current;
        self.disabled = disabled;
        if self.all != all {
            self.all = all;
            self.filter();
        }
        true
    }
    fn filter(&mut self) {
        let mut groups = BTreeMap::<String, Vec<(MatchQuality, usize)>>::new();
        for (index, model) in self.all.iter().enumerate() {
            if let Some(quality) = model.search.quality(&self.query) {
                groups
                    .entry(model.key.provider.clone())
                    .or_default()
                    .push((quality, index));
            }
        }
        for items in groups.values_mut() {
            items.sort_by(|(a_quality, a), (b_quality, b)| {
                let (a, b) = (&self.all[*a], &self.all[*b]);
                a_quality
                    .cmp(b_quality)
                    .then_with(|| a.search.rank().total_cmp(&b.search.rank()))
                    .then_with(|| a.title.cmp(&b.title))
                    .then_with(|| a.key.id.cmp(&b.key.id))
            });
        }
        self.groups = groups.into_iter().collect();
        if !self.query.is_empty() {
            self.groups.sort_by(|(a_provider, a), (b_provider, b)| {
                let ((a_quality, a), (b_quality, b)) = (a[0], b[0]);
                a_quality
                    .cmp(&b_quality)
                    .then_with(|| {
                        self.all[a]
                            .search
                            .rank()
                            .total_cmp(&self.all[b].search.rank())
                    })
                    .then_with(|| a_provider.cmp(b_provider))
            });
        }
    }
    pub fn item(&self, ix: IndexPath) -> Option<&ModelOption> {
        let (_, index) = self.groups.get(ix.section)?.1.get(ix.row)?;
        self.all.get(*index)
    }
    pub fn position(&self, key: &ModelKey) -> Option<IndexPath> {
        self.groups
            .iter()
            .enumerate()
            .find_map(|(section, (_, items))| {
                items
                    .iter()
                    .position(|(_, index)| &self.all[*index].key == key)
                    .map(|row| IndexPath::new(section).row(row))
            })
    }

    pub fn first(&self) -> Option<IndexPath> {
        (!self.disabled && !self.groups.is_empty()).then(IndexPath::default)
    }
}
impl ListDelegate for ModelList {
    type Item = ListItem;
    fn sections_count(&self, _: &App) -> usize {
        self.groups.len()
    }
    fn items_count(&self, section: usize, _: &App) -> usize {
        self.groups.get(section).map_or(0, |g| g.1.len())
    }
    fn set_selected_index(
        &mut self,
        index: Option<IndexPath>,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) {
        self.cursor = index
            .and_then(|index| self.item(index))
            .map(|item| item.key.clone());
    }
    fn confirm(&mut self, _: bool, _: &mut Window, cx: &mut Context<ListState<Self>>) {
        if !self.disabled
            && let Some(key) = self.cursor.clone()
        {
            cx.emit(ModelConfirmed(key));
        }
    }
    fn perform_search(
        &mut self,
        query: &str,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Task<()> {
        self.query = query.trim().to_lowercase();
        self.filter();
        cx.notify();
        Task::ready(())
    }
    fn render_section_header(
        &mut self,
        section: usize,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Option<impl IntoElement> {
        Some(
            div()
                .px_2()
                .py_1()
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .child(self.groups.get(section)?.0.clone()),
        )
    }
    fn render_item(
        &mut self,
        ix: IndexPath,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Option<Self::Item> {
        let model = self.item(ix)?;
        let tags = [
            model
                .reasoning
                .then(|| t(cx, "conversation-model-reasoning")),
            model.vision.then(|| t(cx, "conversation-model-vision")),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" · ");
        let mut full = format!(
            "{}{} · {}/{}",
            model.title,
            model
                .search
                .label()
                .map_or_else(String::new, |label| format!(" · {label}")),
            model.key.provider,
            model.key.id,
        );
        if !tags.is_empty() {
            full.push_str(" · ");
            full.push_str(&tags);
        }
        let key = format!(
            "{}:{}/{}",
            model.key.provider.len(),
            model.key.provider,
            model.key.id
        );
        Some(
            ListItem::new(format!("model-option-{key}"))
                .h(rems(3.375))
                .disabled(self.disabled)
                .confirmed(self.current.as_ref() == Some(&model.key))
                .accessibility_label(full.clone())
                .child(
                    h_flex()
                        .id(format!("model-option-content-{key}"))
                        .gap_2()
                        .min_w_0()
                        .tooltip(move |window, cx| Tooltip::new(full.clone()).build(window, cx))
                        .child(
                            gupi_settings::assets::provider_icon(&model.key.provider)
                                .size_4()
                                .flex_none(),
                        )
                        .child(
                            v_flex()
                                .min_w_0()
                                .flex_1()
                                .gap_0p5()
                                .child(
                                    h_flex()
                                        .min_w_0()
                                        .gap_2()
                                        .child(
                                            div()
                                                .min_w_0()
                                                .text_sm()
                                                .truncate()
                                                .child(model.title.clone()),
                                        )
                                        .when_some(model.search.label(), |row, label| {
                                            row.child(
                                                div()
                                                    .max_w(relative(0.4))
                                                    .min_w_0()
                                                    .text_xs()
                                                    .text_color(cx.theme().muted_foreground)
                                                    .truncate()
                                                    .child(label.to_owned()),
                                            )
                                        }),
                                )
                                .child(
                                    h_flex()
                                        .min_w_0()
                                        .gap_2()
                                        .text_xs()
                                        .text_color(cx.theme().muted_foreground)
                                        .child(
                                            div()
                                                .min_w_0()
                                                .overflow_hidden()
                                                .whitespace_nowrap()
                                                .text_ellipsis_start()
                                                .child(model.key.id.clone()),
                                        )
                                        .when(!tags.is_empty(), |row| {
                                            row.child(
                                                div()
                                                    .max_w(relative(0.34))
                                                    .min_w_0()
                                                    .truncate()
                                                    .child(tags),
                                            )
                                        }),
                                ),
                        ),
                ),
        )
    }
    fn render_empty(
        &mut self,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> impl IntoElement {
        div()
            .p_3()
            .text_sm()
            .text_color(cx.theme().muted_foreground)
            .child(t(cx, "conversation-model-empty"))
    }
}
