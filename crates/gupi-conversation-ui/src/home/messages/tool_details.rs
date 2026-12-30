//! Tool-specific detail projection using captured RPC data only.
use super::activity::Tool;
use super::images::ImageSource;
use super::*;
use gupi_conversation::tool_presentation::ToolKind;
use gupi_conversation::tool_presentation::read_path;
use serde_json::Value;

mod preview;
pub(super) use preview::{
    Direction, Excerpt, PreviewSection, can_repeat_title_input, failure_excerpt, has_detail,
    preview,
};

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Detail {
    Path(String),
    Query(String),
    Field(&'static str, String),
    Output,
    Code { language: String, text: String },
    Notice(&'static str),
    Status(&'static str, Option<String>),
    Image(ImageSource),
}

impl Detail {
    fn code(language: &str, text: &str) -> Self {
        Self::Code {
            language: language.into(),
            text: text.into(),
        }
    }
}

pub(super) struct Section {
    pub id: &'static str,
    pub label: &'static str,
    pub parts: Vec<Detail>,
}
impl Section {
    pub fn copy_text(&self) -> String {
        self.parts
            .iter()
            .filter_map(|part| match part {
                Detail::Code { text, .. } => Some(text.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}
pub(super) struct Document {
    pub metadata: Vec<Detail>,
    pub sections: Vec<Section>,
}
pub(super) fn document(tool: &Tool) -> Document {
    let mut document = Document {
        metadata: vec![],
        sections: vec![],
    };
    let mut section = Section {
        id: "input",
        label: match tool.kind() {
            ToolKind::Shell => "tool-detail-command",
            ToolKind::Write => "tool-detail-content",
            ToolKind::Edit => "tool-detail-changes",
            _ => "tool-detail-input",
        },
        parts: vec![],
    };
    for part in project(tool) {
        let next = match part {
            Detail::Output => Some((
                "output",
                if matches!(tool.kind(), ToolKind::Read | ToolKind::Skill) {
                    "tool-detail-content"
                } else {
                    "tool-detail-output"
                },
            )),
            Detail::Notice("tool-detail-additional") => {
                Some(("additional", "tool-detail-additional"))
            }
            Detail::Notice("tool-detail-old-text") => Some(("old", "tool-detail-old-text")),
            Detail::Notice("tool-detail-new-text") => Some(("new", "tool-detail-new-text")),
            _ => None,
        };
        if let Some((id, label)) = next {
            if !section.parts.is_empty() {
                document.sections.push(section);
            }
            section = Section {
                id,
                label,
                parts: vec![],
            };
        } else {
            match part {
                Detail::Path(_) | Detail::Query(_) | Detail::Field(..) => {
                    document.metadata.push(part)
                }
                Detail::Notice("tool-detail-input" | "tool-detail-output") => {}
                _ => section.parts.push(part),
            }
        }
    }
    if !section.parts.is_empty() {
        document.sections.push(section);
    }
    document
}

fn project(tool: &Tool) -> Vec<Detail> {
    let mut body = vec![];
    let args = tool.args.as_ref().unwrap_or(&Value::Null);
    let kind = tool.kind();
    if kind == ToolKind::Other {
        if let Some(args) = &tool.args {
            body.push(Detail::Notice("tool-detail-input"));
            body.push(Detail::code("json", &pretty(args)));
        }
    } else {
        if let Some(path) = read_path(args) {
            body.push(Detail::Path(path.into()));
        }
        if matches!(kind, ToolKind::Search | ToolKind::Find)
            && let Some(pattern) = args["pattern"].as_str()
        {
            body.push(Detail::Query(pattern.into()));
        }
        for (field, label) in argument_fields(kind) {
            if let Some(value) = args.get(field) {
                body.push(Detail::Field(
                    label,
                    value
                        .as_str()
                        .map(str::to_owned)
                        .unwrap_or_else(|| value.to_string()),
                ));
            }
        }
        if kind == ToolKind::Shell {
            if let Some(command) = args["command"].as_str() {
                body.push(Detail::code(
                    if tool.name == "powershell" {
                        "powershell"
                    } else {
                        "bash"
                    },
                    command,
                ));
            }
        } else if kind == ToolKind::Write
            && let Some(content) = args["content"].as_str()
        {
            body.push(Detail::code(&file_language(args), content));
        }
    }

    let details = &tool.result["details"];
    let patch = (kind == ToolKind::Edit)
        .then(|| {
            details["patch"]
                .as_str()
                .filter(|s| !s.is_empty())
                .map(|text| Detail::code("diff", text))
                // Older results have Pi's display diff, not a unified patch.
                .or_else(|| {
                    details["diff"]
                        .as_str()
                        .filter(|s| !s.is_empty())
                        .map(|text| Detail::code("text", text))
                })
        })
        .flatten();
    let has_patch = patch.is_some();
    body.extend(patch);
    if kind == ToolKind::Edit && !has_patch {
        // Before execution (or when an extension returns no diff), keep the
        // requested edits inspectable without reading the current disk file.
        if let Some(edits) = args.get("edits") {
            body.push(Detail::code("json", &pretty(edits)));
        } else {
            for (field, label) in [
                ("oldText", "tool-detail-old-text"),
                ("newText", "tool-detail-new-text"),
            ] {
                if let Some(text) = args[field].as_str() {
                    body.push(Detail::Notice(label));
                    body.push(Detail::code(&file_language(args), text));
                }
            }
        }
    }

    // Content blocks retain their order. Updates are snapshots, never appended
    // to earlier tool results; history follows this same presentation path.
    let result_language =
        if matches!(kind, ToolKind::Read | ToolKind::Skill) && tool.status != ToolStatus::Failed {
            file_language(args)
        } else {
            "text".into()
        };
    body.push(Detail::Output);
    if tool.status == ToolStatus::Failed {
        body.push(Detail::Notice("tool-detail-error"));
    } else if kind == ToolKind::Other
        && tool.result["content"]
            .as_array()
            .is_some_and(|content| !content.is_empty())
    {
        body.push(Detail::Notice("tool-detail-output"));
    }
    if let Some(content) = tool.result["content"].as_array() {
        for (index, part) in content.iter().enumerate() {
            match part["type"].as_str() {
                Some("text") => {
                    if let Some(text) = part["text"].as_str().filter(|s| !s.is_empty()) {
                        body.push(if kind == ToolKind::Other {
                            match serde_json::from_str::<Value>(text) {
                                Ok(value) => Detail::code("json", &pretty(&value)),
                                Err(_) => Detail::code("text", text),
                            }
                        } else {
                            Detail::code(&result_language, text)
                        });
                    }
                }
                Some("image") => {
                    if part["mimeType"].is_string() && part["data"].is_string() {
                        body.push(Detail::Image(ImageSource::from_tool_result(
                            tool.result.clone(),
                            index,
                        )));
                    } else {
                        body.push(Detail::Notice("tool-detail-image-unavailable"));
                    }
                }
                _ => body.push(Detail::code("json", &pretty(part))),
            }
        }
    } else if let Some(text) = tool.result["content"].as_str().filter(|s| !s.is_empty()) {
        body.push(Detail::code(&result_language, text));
    }

    if kind == ToolKind::Other {
        if !details.is_null() {
            body.push(Detail::Notice("tool-detail-additional"));
            body.push(Detail::code("json", &pretty(details)));
        }
    } else {
        if details["truncation"]["truncated"] == true {
            body.push(Detail::Status("tool-detail-truncated", None));
        }
        if details["linesTruncated"] == true {
            body.push(Detail::Status("tool-detail-lines-truncated", None));
        }
        for (field, label) in RESULT_FIELDS {
            if let Some(value) = details.get(field).filter(|v| !v.is_null()) {
                body.push(Detail::Status(
                    label,
                    Some(
                        value
                            .as_str()
                            .map(str::to_owned)
                            .unwrap_or_else(|| value.to_string()),
                    ),
                ));
            }
        }
    }
    body
}

fn argument_fields(kind: ToolKind) -> &'static [(&'static str, &'static str)] {
    match kind {
        ToolKind::Read | ToolKind::Skill => &[
            ("offset", "tool-detail-offset"),
            ("limit", "tool-detail-line-limit"),
        ],
        ToolKind::Shell => &[("timeout", "tool-detail-timeout")],
        ToolKind::Search | ToolKind::Find | ToolKind::List => &[
            ("glob", "tool-detail-glob"),
            ("ignoreCase", "tool-detail-ignore-case"),
            ("literal", "tool-detail-literal"),
            ("context", "tool-detail-context"),
            ("limit", "tool-detail-result-limit"),
        ],
        _ => &[],
    }
}

const RESULT_FIELDS: [(&str, &str); 5] = [
    ("matchLimitReached", "tool-detail-match-limit"),
    ("resultLimitReached", "tool-detail-results-limited"),
    ("entryLimitReached", "tool-detail-entries-limited"),
    ("fullOutputPath", "tool-detail-full-output"),
    ("fullOutputError", "tool-detail-full-output-error"),
];

fn pretty(value: &Value) -> String {
    serde_json::to_string_pretty(value).unwrap_or_default()
}

fn file_language(args: &Value) -> String {
    let name = read_path(args)
        .unwrap_or_default()
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or_default();
    super::super::files::directory::language(std::path::Path::new(name)).to_owned()
}

#[cfg(test)]
mod tests {
    use super::Detail;
    use super::Tool;
    use super::ToolKind;
    use super::ToolStatus;
    use super::pretty;
    use super::project;
    use serde_json::Value;
    use serde_json::json;

    #[test]
    fn dialog_sections_copy_payloads_without_metadata_or_image_bytes() {
        let custom = tool(
            "plugin",
            json!({"value": 1}),
            json!({
                "content": [
                    {"type":"text", "text":"first"},
                    {"type":"image", "mimeType":"image/png", "data":"secret-image-bytes"},
                    {"type":"text", "text":"last"}
                ],
                "details": {"extra": true}
            }),
        );
        let document = super::document(&custom);
        assert_eq!(
            document.sections.iter().map(|s| s.id).collect::<Vec<_>>(),
            ["input", "output", "additional"]
        );
        assert_eq!(
            document.sections[0].copy_text(),
            pretty(&json!({"value":1}))
        );
        assert_eq!(document.sections[1].copy_text(), "first\nlast");
        assert!(matches!(document.sections[1].parts[1], Detail::Image(..)));
        assert_eq!(
            document.sections[2].copy_text(),
            pretty(&json!({"extra":true}))
        );

        let shell = tool(
            "bash",
            json!({"command":"printf hi", "timeout":30}),
            json!({"content":[{"type":"text", "text":"hi\n"}]}),
        );
        let document = super::document(&shell);
        assert_eq!(document.sections[0].copy_text(), "printf hi");
        assert_eq!(document.sections[1].copy_text(), "hi\n");
        assert_eq!(
            document.metadata,
            [Detail::Field("tool-detail-timeout", "30".into())]
        );
    }

    fn tool(name: &str, args: Value, result: Value) -> Tool {
        Tool {
            id: "call".into(),
            entries: vec![],
            name: name.into(),
            args: Some(args),
            result: result.into(),
            status: ToolStatus::Complete,
            duration_ms: None,
            nested: Default::default(),
        }
    }

    #[test]
    fn edit_prefers_actual_patch_and_retains_failure_output() {
        let patch = "--- a/a.rs\n+++ b/a.rs\n@@ -1 +1 @@\n-old\n+new\n";
        let mut edit = tool(
            "edit",
            json!({"path":"a.rs", "edits":[{"oldText":"requested", "newText":"replacement"}]}),
            json!({
                "content":[{"type":"text", "text":"Failed after editing"}],
                "details":{"patch":patch, "diff":"display-only"}
            }),
        );
        edit.status = ToolStatus::Failed;
        let body = project(&edit);
        assert!(body.contains(&Detail::code("diff", patch)));
        assert!(body.contains(&Detail::code("text", "Failed after editing")));
        assert!(!body.iter().any(|part| matches!(part, Detail::Code { text, .. } if text.contains("requested") || text == "display-only")));
        std::sync::Arc::make_mut(&mut edit.result)["details"] =
            json!({"diff":"+1 old Pi display format"});
        assert!(project(&edit).contains(&Detail::code("text", "+1 old Pi display format")));
    }

    #[test]
    fn read_skill_write_and_failed_read_use_the_right_content_language() {
        let read = tool(
            "read",
            json!({"file_path":"C:\\work\\a.rs", "offset":4, "limit":20}),
            json!({
                "content":[{"type":"text", "text":"fn main() {}"}]
            }),
        );
        let body = project(&read);
        assert!(body.contains(&Detail::Field("tool-detail-offset", "4".into())));
        assert!(body.contains(&Detail::Field("tool-detail-line-limit", "20".into())));
        assert!(body.contains(&Detail::code("rust", "fn main() {}")));
        let mut failed = read;
        failed.status = ToolStatus::Failed;
        assert!(project(&failed).contains(&Detail::code("text", "fn main() {}")));
        let skill = tool(
            "read",
            json!({"path":"skills/test/SKILL.md"}),
            json!({"content":[{"type":"text", "text":"# Skill"}]}),
        );
        assert_eq!(skill.kind(), ToolKind::Skill);
        assert!(project(&skill).contains(&Detail::code("markdown", "# Skill")));
        let write = tool(
            "write",
            json!({"path":"existing.py", "content":"print(1)"}),
            json!({"content":[{"type":"text", "text":"Written"}]}),
        );
        assert!(project(&write).contains(&Detail::code("python", "print(1)")));
        assert!(
            !project(&write)
                .iter()
                .any(|part| matches!(part, Detail::Code { language, .. } if language == "diff"))
        );
    }

    #[test]
    fn clipped_paths_and_patterns_remain_available_even_without_results() {
        let long = "directory/".repeat(15) + "end";
        for (name, field) in [
            ("read", "path"),
            ("ls", "path"),
            ("grep", "pattern"),
            ("find", "pattern"),
        ] {
            for output in ["ok", ""] {
                let call = tool(name, json!({(field): long}), json!({"content": output}));
                let document = super::document(&call);
                for title_fits in [false, true] {
                    let preview = super::preview(&call, &document, title_fits);
                    assert!(super::has_detail(&call, title_fits), "{name} must open");
                    assert!(preview.needs_record, "{name} lost the full record");
                    assert_eq!(preview.metadata.is_empty(), title_fits);
                    assert!(document.metadata.iter().any(|detail| matches!(
                        detail, Detail::Path(value) | Detail::Query(value) if value == &long
                    )));
                }
            }
            let call = tool(name, json!({(field): "src"}), Value::Null);
            let document = super::document(&call);
            for (title, opens) in [(false, true), (true, false)] {
                let preview = super::preview(&call, &document, title);
                assert_eq!(super::has_detail(&call, title), opens);
                assert_eq!(!preview.metadata.is_empty(), opens);
                assert!(!preview.needs_record);
            }
        }

        let search = tool("grep", json!({"path":"src", "pattern":"src"}), Value::Null);
        let document = super::document(&search);
        let clipped = super::preview(&search, &document, false);
        assert!(matches!(
            clipped.metadata.as_slice(),
            [Detail::Query(_), Detail::Path(_)]
        ));
        let complete = super::preview(&search, &document, true);
        assert!(matches!(complete.metadata.as_slice(), [Detail::Path(_)]));
        assert!(super::has_detail(&search, true));

        let multiline = tool("grep", json!({"pattern":"first\nsecond"}), Value::Null);
        let document = super::document(&multiline);
        let preview = super::preview(&multiline, &document, true);
        assert!(matches!(preview.metadata.as_slice(), [Detail::Query(_)]));
        assert!(preview.needs_record && super::has_detail(&multiline, true));
    }

    #[test]
    fn search_preserves_text_and_reports_upstream_limits_without_inventing_hits() {
        let search = tool(
            "grep",
            json!({"pattern":"a:b", "glob":"*.rs", "ignoreCase":true, "context":2}),
            json!({
                "content":[{"type":"text", "text":"C:\\work\\a.rs:10: a:b"}],
                "details":{"truncation":{"truncated":true},"linesTruncated":true,"matchLimitReached":100}
            }),
        );
        let body = project(&search);
        assert!(body.contains(&Detail::code("text", "C:\\work\\a.rs:10: a:b")));
        assert!(body.contains(&Detail::Query("a:b".into())));
        assert!(body.contains(&Detail::Status("tool-detail-truncated", None)));
        assert!(body.contains(&Detail::Status("tool-detail-lines-truncated", None)));
        assert!(body.contains(&Detail::Status(
            "tool-detail-match-limit",
            Some("100".into())
        )));
        let empty = tool(
            "find",
            json!({"pattern":"*.rs", "path":"src", "limit":5}),
            json!({"content":[{"type":"text", "text":"No matches found"}]}),
        );
        let listing = tool(
            "ls",
            json!({"path":"src", "limit":5}),
            json!({"content":[{"type":"text", "text":"lib.rs"}]}),
        );
        let found = super::document(&empty);
        assert!(found.metadata.contains(&Detail::Query("*.rs".into())));
        assert_eq!(
            super::preview(&empty, &found, false)
                .output
                .unwrap()
                .text
                .unwrap()
                .text,
            "No matches found"
        );
        let listed = super::document(&listing);
        assert_eq!(
            super::preview(&listing, &listed, false)
                .output
                .unwrap()
                .text
                .unwrap()
                .text,
            "lib.rs"
        );
        for doc in [found, listed] {
            assert!(doc.metadata.contains(&Detail::Path("src".into())));
            assert!(
                doc.metadata
                    .contains(&Detail::Field("tool-detail-result-limit", "5".into()))
            );
        }
    }

    #[test]
    fn shell_separates_command_from_cumulative_output_and_keeps_full_output_path() {
        let mut shell = tool(
            "powershell",
            json!({"command":"Get-ChildItem", "timeout":30}),
            json!({
                "content":[{"type":"text", "text":"one"}]
            }),
        );
        shell.status = ToolStatus::Running;
        assert!(project(&shell).contains(&Detail::code("powershell", "Get-ChildItem")));
        shell.result = json!({"content":[{"type":"text", "text":"one\ntwo"}], "details":{"fullOutputPath":"/tmp/output.txt"}}).into();
        let body = project(&shell);
        assert!(body.contains(&Detail::code("text", "one\ntwo")));
        assert!(!body.contains(&Detail::code("text", "one")));
        assert!(body.contains(&Detail::Status(
            "tool-detail-full-output",
            Some("/tmp/output.txt".into())
        )));
    }

    #[test]
    fn bash_save_failure_appears_in_preview_and_record_without_replacing_the_output() {
        let shell = tool(
            "bash",
            json!({"command":"run-report"}),
            json!({
                "content":[{"type":"text","text":"last captured lines"}],
                "details":{
                    "truncation":{"truncated":true},
                    "fullOutputError":"No space left on device"
                }
            }),
        );
        let document = super::document(&shell);
        let preview = super::preview(&shell, &document, true);
        let output = preview.output.unwrap().section;
        let notice = Detail::Status(
            "tool-detail-full-output-error",
            Some("No space left on device".into()),
        );
        assert!(preview.notices.contains(&&notice));
        assert!(output.parts.contains(&notice));
        assert!(!output.parts.contains(&Detail::Notice("tool-detail-error")));
        assert_eq!(output.copy_text(), "last captured lines");
    }

    #[test]
    fn tool_preview_omits_repeated_titles_and_copies_recorded_output_in_full() {
        let shell = tool("bash", json!({"command":"node --version"}), Value::Null);
        assert!(super::has_detail(&shell, false));
        let silent = super::document(&shell);
        let preview = super::preview(&shell, &silent, false);
        let command = preview.input.unwrap();
        assert_eq!(command.text.unwrap().text, "node --version");
        assert_eq!(command.section.copy_text(), "node --version");
        assert!(!preview.needs_record);
        assert!(!super::has_detail(
            &tool("bash", json!({"command":"  "}), Value::Null),
            false
        ));
        assert!(!super::has_detail(
            &tool("extension", json!({}), json!({"details": {}})),
            false
        ));

        let mut shell = shell;
        shell.result = json!({"content":[{"type":"text","text":"v24.18.0\n"}],"details":{"truncation":{"truncated":true}}}).into();
        assert!(super::has_detail(&shell, false));
        let document = super::document(&shell);
        let preview = super::preview(&shell, &document, false);
        let command = preview.input.unwrap();
        assert!(command.text.is_none());
        assert_eq!(command.section.copy_text(), "node --version");
        assert_eq!(preview.output.unwrap().text.unwrap().text, "v24.18.0\n");
        assert!(
            !preview.needs_record,
            "Pi truncation alone is not local omission"
        );

        let output = "first diagnostic\r\nsecond\r\nthird\r\nfourth\r\nfifth\r\n";
        shell.status = ToolStatus::Failed;
        shell.result = json!({"content":[{"type":"text","text":output}]}).into();
        assert_eq!(super::failure_excerpt(&shell), Some("first diagnostic"));
        let document = super::document(&shell);
        let preview = super::preview(&shell, &document, false);
        let excerpt = preview.output.unwrap();
        assert_eq!(
            excerpt.text.unwrap().text,
            "second\r\nthird\r\nfourth\r\nfifth\r\n"
        );
        assert_eq!(excerpt.section.copy_text(), output);
        assert!(preview.needs_record);
    }

    #[test]
    fn custom_tools_keep_mixed_content_order_and_details() {
        let custom = tool(
            "plugin",
            json!({"custom":1}),
            json!({"content":[
            {"type":"text", "text":"{\"count\":1}"},
            {"type":"image", "mimeType":"image/png", "data":"abc="},
            {"type":"text", "text":"after"}
        ], "details":{"customResult":true}}),
        );
        let body = project(&custom);
        assert_eq!(
            body,
            vec![
                Detail::Notice("tool-detail-input"),
                Detail::code("json", &pretty(&json!({"custom":1}))),
                Detail::Output,
                Detail::Notice("tool-detail-output"),
                Detail::code("json", &pretty(&json!({"count":1}))),
                Detail::Image(super::ImageSource::from_tool_result(
                    custom.result.clone(),
                    1,
                )),
                Detail::code("text", "after"),
                Detail::Notice("tool-detail-additional"),
                Detail::code("json", &pretty(&json!({"customResult":true}))),
            ]
        );
    }
}
