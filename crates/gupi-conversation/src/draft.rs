//! The ordered document shared by draft editing, storage, and submission.
use crate::quotes::{self, QuoteAttachment};
use gpui_kit::component::input::{InlineToken, InputContent};
use markdown::mdast::Node;
use serde::{Deserialize, Serialize};
use std::{ops::Range, sync::Arc};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Draft {
    nodes: Vec<DraftNode>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DraftNode {
    Text {
        text: String,
    },
    Reference {
        id: String,
        text: String,
        label: String,
    },
    Quote {
        quote: Arc<QuoteAttachment>,
        /// The exact source span of a restored card, until it is edited.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        source: Option<Arc<str>>,
    },
}

impl DraftNode {
    pub fn reference(token: &InlineToken) -> Self {
        Self::Reference {
            id: token.id().to_string(),
            text: token.text().to_string(),
            label: token.label().to_string(),
        }
    }

    pub fn token(&self) -> Option<InlineToken> {
        let Self::Reference { id, text, label } = self else {
            return None;
        };
        Some(InlineToken::new(id.clone(), text.clone()).with_label(label.clone()))
    }

    pub fn quote(quote: QuoteAttachment) -> Self {
        Self::Quote {
            quote: Arc::new(quote),
            source: None,
        }
    }

    pub fn editing_len(&self) -> usize {
        match self {
            Self::Text { text } => text.len(),
            Self::Reference { .. } | Self::Quote { .. } => '\u{fffc}'.len_utf8(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InvalidQuoteBoundary(pub Vec<String>);

impl Draft {
    pub fn nodes(&self) -> &[DraftNode] {
        &self.nodes
    }

    pub fn quotes(&self) -> impl Iterator<Item = &Arc<QuoteAttachment>> {
        self.nodes.iter().filter_map(|node| match node {
            DraftNode::Quote { quote, .. } => Some(quote),
            _ => None,
        })
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    pub fn editing_len(&self) -> usize {
        self.nodes.iter().map(DraftNode::editing_len).sum()
    }

    pub(crate) fn restore_first_reference(&mut self, commands: &[pi_rpc::protocol::SlashCommand]) {
        let Some(DraftNode::Text { text }) = self.nodes.first() else {
            return;
        };
        let restored =
            gupi_resources::composer_resources::restore(&InputContent::new(text), commands);
        if !restored.tokens().is_empty() {
            self.replace(0..text.len(), restored.into());
        }
    }

    /// Restore only complete B1 spans. Text between them retains its original bytes.
    pub fn from_recorded(text: &str) -> Self {
        let mut draft = Self::default();
        let mut offset = 0;
        for node in quotes::top_level(text) {
            let Node::Blockquote(_) = node else { continue };
            let Some(range) = quotes::span(&node) else {
                continue;
            };
            let Some(source) = text.get(range.clone()) else {
                continue;
            };
            let Some(quote) = quotes::restore_block(source) else {
                continue;
            };
            draft.push_text(&text[offset..range.start]);
            draft.nodes.push(DraftNode::Quote {
                quote: Arc::new(quote),
                source: Some(Arc::from(source)),
            });
            offset = range.end;
        }
        draft.push_text(&text[offset..]);
        draft
    }

    pub(crate) fn from_legacy(text: &str, quotes: Vec<QuoteAttachment>) -> Self {
        let mut draft = Self::default();
        draft.nodes.extend(quotes.into_iter().map(DraftNode::quote));
        draft.push_text(text);
        draft
    }

    /// Pi replaces all ordinary text. Previously held cards keep their order.
    pub(crate) fn with_editor_text(&self, text: &str) -> Self {
        let mut result = Self::default();
        for node in self
            .nodes
            .iter()
            .filter(|node| matches!(node, DraftNode::Quote { .. }))
        {
            if !result.is_empty() {
                result.push_text("\n\n");
            }
            result.nodes.push(node.clone());
        }
        if !result.is_empty() && !text.is_empty() {
            result.push_text("\n\n");
        }
        result.append(Self::from_recorded(text));
        result
    }

    pub(crate) fn retain_quotes(&mut self, retain: impl Fn(&QuoteAttachment) -> bool) {
        self.nodes
            .retain(|node| !matches!(node, DraftNode::Quote { quote, .. } if !retain(quote)));
    }

    pub fn set_comment(&mut self, id: &str, comment: String, fallback_label: &str) -> bool {
        let Some((quote, source)) = self.nodes.iter_mut().find_map(|node| match node {
            DraftNode::Quote { quote, source } if quote.id == id => Some((quote, source)),
            _ => None,
        }) else {
            return false;
        };
        if quote.comment != comment {
            let quote = Arc::make_mut(quote);
            if quote.comment_label.is_empty() {
                quote.comment_label = fallback_label.to_string();
            }
            quote.comment = comment;
            *source = None;
        }
        true
    }

    pub fn append(&mut self, other: Self) {
        for node in other.nodes {
            self.push(node);
        }
    }

    pub fn push(&mut self, node: DraftNode) {
        if let DraftNode::Text { text } = node {
            self.push_text(&text);
        } else {
            self.nodes.push(node);
        }
    }

    fn push_text(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        if let Some(DraftNode::Text { text: previous }) = self.nodes.last_mut() {
            previous.push_str(text);
        } else {
            self.nodes.push(DraftNode::Text {
                text: text.to_owned(),
            });
        }
    }

    /// Coordinates count text as UTF-8 and each atomic node as one U+FFFC.
    pub fn editing_text(&self) -> String {
        let mut content = String::new();
        for node in &self.nodes {
            match node {
                DraftNode::Text { text } => content.push_str(text),
                _ => content.push('\u{fffc}'),
            }
        }
        content
    }

    pub fn edit_slice(&self, range: Range<usize>) -> Self {
        let mut result = Self::default();
        let mut offset = 0;
        for node in &self.nodes {
            let end = offset + node.editing_len();
            let start_cut = range.start.max(offset);
            let end_cut = range.end.min(end);
            if start_cut < end_cut {
                match node {
                    DraftNode::Text { text } => {
                        result.push_text(&text[start_cut - offset..end_cut - offset]);
                    }
                    _ => result.push(node.clone()),
                }
            }
            offset = end;
        }
        result
    }

    pub fn replace(&mut self, range: Range<usize>, replacement: Self) {
        let mut result = self.edit_slice(0..range.start);
        result.append(replacement);
        result.append(self.edit_slice(range.end..self.editing_len()));
        *self = result;
    }

    /// Projection for Pi command classification and its file argument checks.
    pub(crate) fn command_content(&self) -> InputContent {
        let mut text = String::new();
        let mut tokens = Vec::new();
        let mut after_quote = false;
        for node in &self.nodes {
            let part = match node {
                DraftNode::Quote { .. } => {
                    after_quote = true;
                    continue;
                }
                DraftNode::Text { text } | DraftNode::Reference { text, .. } => text,
            };
            if after_quote && !text.is_empty() {
                add_boundary(&mut text, part);
            }
            after_quote = false;
            let start = text.len();
            text.push_str(part);
            if let Some(token) = node.token() {
                tokens.push((start..text.len(), token));
            }
        }
        let mut content = InputContent::new(text);
        for (range, token) in tokens {
            if let Ok(result) = content.clone().with_token(range, token) {
                content = result;
            }
        }
        content
    }

    pub fn markdown(&self) -> String {
        self.serialize("").0
    }

    pub(crate) fn prompt_text(&self, prefix: &str) -> Result<String, InvalidQuoteBoundary> {
        let (text, ranges) = self.serialize(prefix);
        if ranges.is_empty() {
            return Ok(text);
        }
        let top_level = quotes::top_level(&text);
        let quote_spans = top_level
            .iter()
            .filter(|node| matches!(node, Node::Blockquote(_)))
            .filter_map(quotes::span)
            .collect::<Vec<_>>();
        let invalid: Vec<_> = self
            .quotes()
            .zip(ranges)
            .filter(|(_, range)| !quote_spans.contains(range))
            .map(|(quote, _)| quote.id.clone())
            .collect();
        if invalid.is_empty() {
            Ok(text)
        } else {
            Err(InvalidQuoteBoundary(invalid))
        }
    }

    fn serialize(&self, prefix: &str) -> (String, Vec<Range<usize>>) {
        let mut result = prefix.to_owned();
        let mut ranges = Vec::new();
        let mut after_generated = false;
        for node in &self.nodes {
            let generated;
            let rendered;
            let part = match node {
                DraftNode::Text { text } | DraftNode::Reference { text, .. } => {
                    generated = false;
                    text.as_str()
                }
                DraftNode::Quote { quote, source } => {
                    generated = source.is_none();
                    if let Some(source) = source {
                        source.as_ref()
                    } else {
                        rendered = quote.blockquote();
                        rendered.as_str()
                    }
                }
            };
            if generated || after_generated {
                add_boundary(&mut result, part);
            }
            let start = result.len();
            result.push_str(part);
            if matches!(node, DraftNode::Quote { .. }) {
                ranges.push(start..result.len());
            }
            after_generated = generated;
        }
        (result, ranges)
    }
}

fn add_boundary(before: &mut String, after: &str) {
    if before.is_empty() || after.is_empty() {
        return;
    }
    let end = before
        .chars()
        .rev()
        .take_while(|c| matches!(c, '\r' | '\n'));
    let start = after.chars().take_while(|c| matches!(c, '\r' | '\n'));
    let lines = end.chain(start).filter(|c| *c == '\n').count();
    before.extend(std::iter::repeat_n('\n', 2_usize.saturating_sub(lines)));
}

impl From<InputContent> for Draft {
    fn from(content: InputContent) -> Self {
        let mut result = Self::default();
        let mut offset = 0;
        for span in content.tokens() {
            let range = span.range();
            result.push_text(&content.text()[offset..range.start]);
            result.nodes.push(DraftNode::reference(span.token()));
            offset = range.end;
        }
        result.push_text(&content.text()[offset..]);
        result
    }
}

impl From<String> for Draft {
    fn from(text: String) -> Self {
        let mut result = Self::default();
        result.push_text(&text);
        result
    }
}

impl From<&str> for Draft {
    fn from(text: &str) -> Self {
        text.to_owned().into()
    }
}
