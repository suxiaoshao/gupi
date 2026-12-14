//! Shared tool semantics for the conversation and history views.
use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolKind {
    Read,
    Skill,
    Write,
    Edit,
    Shell,
    Search,
    Find,
    List,
    Other,
}
impl ToolKind {
    pub fn classify(name: &str, args: Option<&Value>) -> Self {
        match name {
            "read" if args.and_then(skill_name).is_some() => Self::Skill,
            "read" => Self::Read,
            "write" => Self::Write,
            "edit" => Self::Edit,
            "bash" | "powershell" => Self::Shell,
            "grep" => Self::Search,
            "find" => Self::Find,
            "ls" => Self::List,
            _ => Self::Other,
        }
    }
    pub fn action_key(self) -> &'static str {
        match self {
            Self::Read => "conversation-tool-action-read",
            Self::Skill => "conversation-tool-action-skill",
            Self::Write => "conversation-tool-action-write",
            Self::Edit => "conversation-tool-action-edit",
            Self::Shell => "conversation-tool-action-bash",
            Self::Search => "conversation-tool-action-search",
            Self::Find => "conversation-tool-action-find",
            Self::List => "conversation-tool-action-list",
            Self::Other => "conversation-tool-action-other",
        }
    }
}

pub fn read_path(args: &Value) -> Option<&str> {
    args["path"].as_str().or_else(|| args["file_path"].as_str())
}

pub fn skill_name(args: &Value) -> Option<&str> {
    // Match Pi TUI's file-name rule, including Windows paths on any host.
    let mut parts = read_path(args)?
        .rsplit(['/', '\\'])
        .filter(|part| !part.is_empty());
    (parts.next()? == "SKILL.md").then(|| parts.next().unwrap_or("SKILL.md"))
}
