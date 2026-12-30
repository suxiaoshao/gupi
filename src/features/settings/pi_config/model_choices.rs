use super::*;
use gpui_kit::component::IndexPath;
use gpui_kit::component::searchable_list::SearchableListDelegate;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder;
use gupi_conversation_ui::home::pickers::ModelSearch;

#[derive(Clone, PartialEq, Eq)]
pub(super) struct ModelItem {
    key: (String, String),
    name: SharedString,
    search: ModelSearch,
}

impl From<&Model> for ModelItem {
    fn from(model: &Model) -> Self {
        Self {
            key: (model.provider.clone(), model.id.clone()),
            name: model.name.clone().into(),
            search: ModelSearch::new(model),
        }
    }
}

impl SearchableListItem for ModelItem {
    type Value = (String, String);

    fn title(&self) -> SharedString {
        let name = match self.search.label() {
            Some(label) => format!("{} · {label}", self.name),
            None => self.name.to_string(),
        };
        format!("{name} · {}/{}", self.key.0, self.key.1).into()
    }

    fn display_title(&self) -> Option<AnyElement> {
        Some(format!("{} · {}", self.name, self.key.0).into_any_element())
    }

    fn render(&self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let muted = cx.theme().muted_foreground;
        let full = self.title();
        v_flex()
            .id(format!(
                "model-choice-{}:{}/{}",
                self.key.0.len(),
                self.key.0,
                self.key.1
            ))
            .w_full()
            .min_w_0()
            .py_0p5()
            .gap_0p5()
            .tooltip(move |window, cx| Tooltip::new(full.clone()).build(window, cx))
            .child(
                h_flex()
                    .min_w_0()
                    .gap_2()
                    .child(
                        div()
                            .min_w_0()
                            .text_sm()
                            .truncate()
                            .child(self.name.clone()),
                    )
                    .when_some(self.search.label(), |row, label| {
                        row.child(
                            div()
                                .min_w_0()
                                .max_w(relative(0.4))
                                .truncate()
                                .text_xs()
                                .text_color(muted)
                                .child(label.to_owned()),
                        )
                    }),
            )
            .child(
                div()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis_start()
                    .text_xs()
                    .text_color(muted)
                    .child(format!("{}/{}", self.key.0, self.key.1)),
            )
    }

    fn value(&self) -> &Self::Value {
        &self.key
    }
}

#[derive(Default)]
pub(super) struct ModelChoices {
    all: Vec<ModelItem>,
    visible: Vec<usize>,
}

impl ModelChoices {
    pub(super) fn new(all: Vec<ModelItem>) -> Self {
        let mut choices = Self {
            all,
            visible: Vec::new(),
        };
        choices.filter("");
        choices
    }

    fn filter(&mut self, query: &str) {
        let query = query.trim().to_lowercase();
        let mut matches = self
            .all
            .iter()
            .enumerate()
            .filter_map(|(index, item)| Some((item.search.quality(&query)?, index)))
            .collect::<Vec<_>>();
        matches.sort_by(|(a_quality, a), (b_quality, b)| {
            let (a, b) = (&self.all[*a], &self.all[*b]);
            a_quality
                .cmp(b_quality)
                .then_with(|| a.search.rank().total_cmp(&b.search.rank()))
                .then_with(|| a.key.0.cmp(&b.key.0))
                .then_with(|| a.name.cmp(&b.name))
                .then_with(|| a.key.1.cmp(&b.key.1))
        });
        self.visible = matches.into_iter().map(|(_, index)| index).collect();
    }
}

impl SearchableListDelegate for ModelChoices {
    type Item = ModelItem;

    fn items_count(&self, section: usize) -> usize {
        if section == 0 { self.visible.len() } else { 0 }
    }

    fn item(&self, ix: IndexPath) -> Option<&Self::Item> {
        if ix.section != 0 {
            return None;
        }
        self.visible.get(ix.row).map(|index| &self.all[*index])
    }

    fn position<V>(&self, value: &V) -> Option<IndexPath>
    where
        Self::Item: SearchableListItem<Value = V>,
        V: PartialEq,
    {
        self.visible
            .iter()
            .position(|index| self.all[*index].value() == value)
            .map(IndexPath::new)
    }

    fn perform_search(&mut self, query: &str, _: &mut Window, _: &mut App) -> Task<()> {
        self.filter(query);
        Task::ready(())
    }
}

pub(super) fn model_menu_width(window: &Window) -> Pixels {
    let rem = window.rem_size();
    (window.viewport_size().width - rem * 2.).clamp(px(0.), rem * 21.)
}
