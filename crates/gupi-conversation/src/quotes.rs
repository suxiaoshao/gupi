//! Immutable displayed selections owned by a session draft, never source-file handles.
use markdown::mdast::Node;
use serde::{Deserialize, Serialize};
use std::{ops::Range, path::PathBuf};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Origin {
    Message {
        role: String,
    },
    File {
        path: PathBuf,
        start: usize,
        end: usize,
        language: String,
        kind: FileKind,
        original: bool,
    },
    /// An immutable snapshot reconstructed from a saved message.
    Restored {
        language: Option<String>,
    },
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum FileKind {
    Source,
    Turn,
    Staged,
    Unstaged,
    Untracked,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Selection {
    pub origin: Origin,
    pub text: String,
}
impl Selection {
    pub fn new(origin: Origin, text: String) -> Self {
        Self { origin, text }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct QuoteAttachment {
    pub id: String,
    pub selection: Selection,
    /// Localized once at capture; restoration never consults the source or locale.
    pub title: String,
    pub short_title: String,
    pub comment_label: String,
    pub comment: String,
}
impl QuoteAttachment {
    pub fn new(
        selection: Selection,
        title: String,
        short_title: String,
        comment_label: String,
    ) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            selection,
            title,
            short_title,
            comment_label,
            comment: String::new(),
        }
    }
    /// B1 representation for a new or edited card.
    pub(crate) fn blockquote(&self) -> String {
        let selection = &self.selection.text;
        let mut text = format!("**{}**\n\n", escape_label(&self.title));
        match &self.selection.origin {
            Origin::Message { .. } | Origin::Restored { language: None } => {
                text.push_str(&quoted_lines(selection));
            }
            Origin::File { language, .. }
            | Origin::Restored {
                language: Some(language),
            } => {
                let fence = code_fence(selection);
                let language = if matches!(language.as_str(), "text" | "plaintext") {
                    ""
                } else {
                    language
                };
                text.push_str(&fence);
                text.push_str(language);
                text.push('\n');
                text.push_str(selection);
                if !selection.ends_with('\n') {
                    text.push('\n');
                }
                text.push_str(&fence);
            }
        }
        if !self.comment.is_empty() {
            let label = self.comment_label.trim_end();
            text.push_str("\n\n**");
            text.push_str(&escape_label(label));
            text.push_str("**");
            let separator = &self.comment_label[label.len()..];
            // Strong markers after punctuation need whitespace before prose.
            text.push_str(if separator.is_empty() { " " } else { separator });
            text.push_str(&self.comment);
        }
        quoted_lines(&text)
    }
}

fn escape_label(label: &str) -> String {
    let mut escaped = String::new();
    for ch in label.chars() {
        if ch.is_ascii_punctuation() {
            escaped.push('\\');
        }
        escaped.push(ch);
    }
    escaped
}

fn quoted_lines(text: &str) -> String {
    text.split('\n')
        .map(|line| {
            if line.is_empty() {
                ">".into()
            } else {
                format!("> {line}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn unquote_lines(text: &str) -> Option<String> {
    let mut result = String::new();
    for line in text.split_inclusive('\n') {
        let line = line.trim_start_matches(' ').strip_prefix('>')?;
        result.push_str(line.strip_prefix(' ').unwrap_or(line));
    }
    Some(result)
}

fn plain_strong(node: &Node) -> Option<String> {
    let Node::Strong(strong) = node else {
        return None;
    };
    let mut label = String::new();
    for child in &strong.children {
        let Node::Text(text) = child else { return None };
        label.push_str(&text.value);
    }
    (!label.is_empty()).then_some(label)
}

pub(crate) fn span(node: &Node) -> Option<Range<usize>> {
    let position = node.position()?;
    Some(position.start.offset..position.end.offset)
}

pub(crate) fn top_level(text: &str) -> Vec<Node> {
    match markdown::to_mdast(text, &markdown::ParseOptions::gfm()) {
        Ok(Node::Root(root)) => root.children,
        _ => Vec::new(),
    }
}

fn closed_fence(source: &str) -> bool {
    let mut lines = source.lines();
    let Some(opening) = lines.next().map(str::trim_start) else {
        return false;
    };
    let Some(marker @ ('`' | '~')) = opening.chars().next() else {
        return false;
    };
    let depth = opening.chars().take_while(|&ch| ch == marker).count();
    let Some(closing) = lines.next_back().map(str::trim) else {
        return false;
    };
    depth >= 3 && closing.len() >= depth && closing.chars().all(|ch| ch == marker)
}

pub(crate) fn restore_block(text: &str) -> Option<QuoteAttachment> {
    let inner = unquote_lines(text)?;
    let nodes = top_level(&inner);
    let [Node::Paragraph(title), snapshot, remainder @ ..] = nodes.as_slice() else {
        return None;
    };
    let [title] = title.children.as_slice() else {
        return None;
    };
    let title = plain_strong(title)?;
    let (language, selection) = match snapshot {
        Node::Blockquote(_) => (None, unquote_lines(inner.get(span(snapshot)?)?)?),
        Node::Code(code) if closed_fence(inner.get(span(snapshot)?)?) => (
            Some(code.lang.clone().unwrap_or_default()),
            code.value.clone(),
        ),
        _ => return None,
    };
    let (comment_label, comment) = match remainder {
        [] => (String::new(), String::new()),
        [Node::Paragraph(paragraph), ..] => {
            let marker = paragraph.children.first()?;
            let mut label = plain_strong(marker)?;
            let comment = inner.get(span(marker)?.end..)?;
            let cleaned = comment.trim_start_matches([' ', '\t']);
            label.push_str(&comment[..comment.len() - cleaned.len()]);
            (label, cleaned.to_owned())
        }
        _ => return None,
    };
    let mut quote = QuoteAttachment::new(
        Selection::new(Origin::Restored { language }, selection),
        title.clone(),
        title,
        comment_label,
    );
    quote.comment = comment;
    Some(quote)
}
pub fn code_fence(text: &str) -> String {
    "`".repeat(
        text.split(|c| c != '`')
            .map(str::len)
            .max()
            .unwrap_or(0)
            .max(2)
            + 1,
    )
}
