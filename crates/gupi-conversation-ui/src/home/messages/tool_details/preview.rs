use super::{
    Detail, Document, RESULT_FIELDS, Section, Tool, ToolKind, ToolStatus, Value, argument_fields,
    read_path,
};
use unicode_segmentation::UnicodeSegmentation as _;

fn recorded_value(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Object(fields) => !fields.is_empty(),
        Value::Array(items) => !items.is_empty(),
        Value::String(text) => !text.trim().is_empty(),
        _ => true,
    }
}

fn title_contains(tool: &Tool, value: &str) -> bool {
    tool.summary() == Some(value) && !value.contains(['\r', '\n'])
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TitleInput<'a> {
    Path(&'a str),
    Query(&'a str),
}

impl TitleInput<'_> {
    fn matches(self, detail: &Detail) -> bool {
        match (self, detail) {
            (Self::Path(input), Detail::Path(value))
            | (Self::Query(input), Detail::Query(value)) => input == value,
            _ => false,
        }
    }

    fn can_fit(self) -> bool {
        let value = match self {
            Self::Path(value) | Self::Query(value) => value,
        };
        value.trim() == value && !value.contains(['\r', '\n', '\u{2028}', '\u{2029}'])
    }
}

fn title_input(tool: &Tool) -> Option<TitleInput<'_>> {
    let summary = tool.summary()?;
    let args = tool.args.as_ref()?;
    match tool.kind() {
        ToolKind::Search | ToolKind::Find => {
            (args["pattern"].as_str() == Some(summary)).then_some(TitleInput::Query(summary))
        }
        ToolKind::Shell | ToolKind::Other => None,
        _ => (read_path(args) == Some(summary)).then_some(TitleInput::Path(summary)),
    }
}

pub(in crate::home::messages) fn can_repeat_title_input(tool: &Tool) -> bool {
    title_input(tool).is_some_and(TitleInput::can_fit)
}

fn adds_input(value: &str, covered: bool) -> bool {
    !value.is_empty() && (!covered || Excerpt::input(value).omitted)
}

fn recorded_patch(tool: &Tool) -> bool {
    tool.kind() == ToolKind::Edit
        && ["patch", "diff"].into_iter().any(|field| {
            tool.result["details"][field]
                .as_str()
                .is_some_and(|text| !text.is_empty())
        })
}

pub(in crate::home::messages) fn failure_excerpt(tool: &Tool) -> Option<&str> {
    if tool.status != ToolStatus::Failed {
        return None;
    }
    let content = &tool.result["content"];
    let texts = content.as_array().into_iter().flatten().filter_map(|part| {
        (part["type"] == "text")
            .then(|| part["text"].as_str())
            .flatten()
    });
    texts
        .chain(content.as_str())
        .flat_map(str::lines)
        .find(|line| !line.trim().is_empty())
        .map(|line| Excerpt::input(line.trim()).text)
}

pub(in crate::home::messages) fn has_detail(tool: &Tool, title_fits: bool) -> bool {
    let args = tool.args.as_ref().unwrap_or(&Value::Null);
    let kind = tool.kind();
    let details = &tool.result["details"];
    let covered = title_input(tool).filter(|input| title_fits && input.can_fit());
    let has_input = match kind {
        ToolKind::Other => recorded_value(args),
        ToolKind::Shell => args["command"]
            .as_str()
            .is_some_and(|command| !command.trim().is_empty()),
        ToolKind::Search | ToolKind::Find => args["pattern"].as_str().is_some_and(|pattern| {
            adds_input(pattern, covered == Some(TitleInput::Query(pattern)))
        }),
        ToolKind::Write => recorded_value(&args["content"]),
        ToolKind::Edit => {
            recorded_patch(tool)
                || ["edits", "oldText", "newText"]
                    .iter()
                    .any(|field| recorded_value(&args[*field]))
        }
        _ => false,
    };
    has_input
        || read_path(args)
            .is_some_and(|path| adds_input(path, covered == Some(TitleInput::Path(path))))
        || argument_fields(kind)
            .iter()
            .any(|(field, _)| args.get(field).is_some_and(recorded_value))
        || match &tool.result["content"] {
            Value::Array(parts) => parts
                .iter()
                .any(|part| part["type"] != "text" || recorded_value(&part["text"])),
            content => content.as_str().is_some_and(|text| !text.trim().is_empty()),
        }
        || if kind == ToolKind::Other {
            recorded_value(details)
        } else {
            details["truncation"]["truncated"] == true
                || details["linesTruncated"] == true
                || RESULT_FIELDS
                    .iter()
                    .any(|(field, _)| details.get(field).is_some_and(recorded_value))
        }
        || !tool.nested.calls.is_empty()
        || tool.nested.complete == Some(false)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::home::messages) enum Direction {
    Start,
    End,
}

#[derive(Clone, Copy)]
pub(in crate::home::messages) struct Excerpt<'a> {
    pub text: &'a str,
    pub direction: Direction,
    pub omitted: bool,
    pub whole_lines: bool,
    pub total_lines: usize,
}

impl<'a> Excerpt<'a> {
    pub fn input(source: &'a str) -> Self {
        Self::new(source, Direction::Start, 1, 120)
    }

    fn output(source: &'a str, direction: Direction) -> Self {
        Self::new(source, direction, 4, 320)
    }

    fn new(source: &'a str, direction: Direction, lines: usize, graphemes: usize) -> Self {
        let total_lines = source.split_inclusive('\n').count();
        let chunks = source.split_inclusive('\n');
        let (mut start, mut end): (usize, usize) = match direction {
            Direction::Start => (0, chunks.take(lines).map(str::len).sum()),
            Direction::End => (
                chunks
                    .take(total_lines.saturating_sub(lines))
                    .map(str::len)
                    .sum(),
                source.len(),
            ),
        };
        let mut indices = source[start..end].grapheme_indices(true);
        match direction {
            Direction::Start => {
                if let Some((offset, _)) = indices.nth(graphemes) {
                    end = start + offset;
                }
            }
            Direction::End => {
                if let Some((offset, grapheme)) = indices.rev().nth(graphemes) {
                    start += offset + grapheme.len();
                }
            }
        }
        Self {
            text: &source[start..end],
            direction,
            omitted: start > 0 || end < source.len(),
            whole_lines: (start == 0 || source.as_bytes()[start - 1] == b'\n')
                && (end == source.len() || source.as_bytes()[end - 1] == b'\n'),
            total_lines,
        }
    }
}

#[derive(Clone, Copy)]
pub(in crate::home::messages) struct PreviewSection<'a> {
    pub section: &'a Section,
    pub text: Option<Excerpt<'a>>,
}

pub(in crate::home::messages) struct Preview<'a> {
    pub metadata: Vec<&'a Detail>,
    pub input: Option<PreviewSection<'a>>,
    pub output: Option<PreviewSection<'a>>,
    pub notices: Vec<&'a Detail>,
    pub image_count: usize,
    pub patch: bool,
    pub needs_record: bool,
    pub recovers_title_input: bool,
}

pub(in crate::home::messages) fn preview<'a>(
    tool: &Tool,
    document: &'a Document,
    title_fits: bool,
) -> Preview<'a> {
    let kind = tool.kind();
    let title_input = title_input(tool);
    let covered = title_input.filter(|input| title_fits && input.can_fit());
    let recovers_title_input = title_input.is_some() && covered.is_none();
    let mut metadata: Vec<_> = document
        .metadata
        .iter()
        .filter(|part| match part {
            Detail::Path(value) | Detail::Query(value) => {
                !value.is_empty() && !covered.is_some_and(|input| input.matches(part))
            }
            Detail::Field(_, value) => !value.trim().is_empty(),
            _ => false,
        })
        .collect();
    if recovers_title_input && let Some(input) = title_input {
        metadata.sort_by_key(|part| !input.matches(part));
    }
    let mut preview = Preview {
        // A long parameter still has a selectable copy in the complete record.
        needs_record: document.metadata.iter().any(|part| match part {
            Detail::Path(value) | Detail::Query(value) | Detail::Field(_, value) => {
                Excerpt::input(value).omitted
            }
            _ => false,
        }),
        recovers_title_input,
        metadata,
        input: None,
        output: None,
        notices: vec![],
        image_count: 0,
        patch: recorded_patch(tool),
    };
    preview.needs_record |=
        preview.patch || !tool.nested.calls.is_empty() || tool.nested.complete == Some(false);

    for section in &document.sections {
        let mut code = section.parts.iter().filter_map(|detail| match detail {
            Detail::Code { text, .. } if !text.trim().is_empty() => Some(text.as_str()),
            _ => None,
        });
        let primary = code.next();
        preview.needs_record |= code.next().is_some();
        for part in &section.parts {
            match part {
                Detail::Image(_) => {
                    preview.image_count += 1;
                    preview.needs_record = true;
                }
                Detail::Notice("tool-detail-image-unavailable") => {
                    preview.needs_record = true;
                    preview.notices.push(part);
                }
                Detail::Status(..) => preview.notices.push(part),
                _ => {}
            }
        }

        let Some(source) = primary else {
            continue;
        };
        let section_view = |text| PreviewSection { section, text };
        match section.id {
            "input" | "old" | "new" if preview.patch => {}
            "input" | "old" | "new" if preview.input.is_none() => {
                if kind == ToolKind::Other && !tool.args.as_ref().is_some_and(recorded_value) {
                    continue;
                }
                let text = Excerpt::input(source);
                preview.needs_record |= text.omitted;
                preview.input = Some(section_view(Some(text)));
            }
            "output" if preview.output.is_none() => {
                let direction = if kind == ToolKind::Shell || tool.status == ToolStatus::Failed {
                    Direction::End
                } else {
                    Direction::Start
                };
                let text = Excerpt::output(source, direction);
                preview.needs_record |= text.omitted;
                preview.output = Some(section_view(Some(text)));
            }
            "additional" if !recorded_value(&tool.result["details"]) => {}
            _ => preview.needs_record = true,
        }
    }
    // A clipped title is never the only way to read a silent command. Short
    // commands with output can share the output header's copy actions.
    if kind == ToolKind::Shell
        && preview.output.is_some()
        && let Some(input) = &mut preview.input
        && input
            .text
            .is_some_and(|text| title_contains(tool, text.text))
    {
        input.text = None;
    }
    preview
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn previews_count_complete_lines_and_extended_graphemes_in_either_direction() {
        let full = "1\r\n\r\n  3\r\n4\r\n";
        assert!(!Excerpt::output(full, Direction::End).omitted);
        assert_eq!(Excerpt::input(full).text, "1\r\n");
        let long = format!("older\r\n{full}");
        let tail = Excerpt::output(&long, Direction::End);
        assert_eq!(tail.text, full);
        assert_eq!(tail.total_lines, 5);
        assert!(tail.omitted && tail.whole_lines);

        let glyph = "e\u{301}👩\u{200d}💻";
        let input = glyph.repeat(60);
        assert!(!Excerpt::input(&input).omitted);
        let larger = format!("{input}x");
        let prefix = Excerpt::input(&larger);
        assert_eq!(prefix.text, input);
        assert!(prefix.omitted && !prefix.whole_lines);
        let output = glyph.repeat(160);
        assert!(!Excerpt::output(&output, Direction::Start).omitted);
        let larger = format!("x{output}");
        let tail = Excerpt::output(&larger, Direction::End);
        assert_eq!(tail.text, output);
        assert!(tail.omitted && !tail.whole_lines);
    }
}
