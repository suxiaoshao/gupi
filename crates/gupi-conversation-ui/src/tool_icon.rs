use gupi_conversation::tool_presentation::ToolKind;
use gupi_settings::assets::IconName;
pub(crate) trait ToolIcon {
    fn icon(self) -> IconName;
}
impl ToolIcon for ToolKind {
    fn icon(self) -> IconName {
        match self {
            Self::Read => IconName::FileText,
            Self::Skill => IconName::BookOpen,
            Self::Write => IconName::FilePlus,
            Self::Edit => IconName::FilePenLine,
            Self::Shell => IconName::Terminal,
            Self::Search => IconName::TextSearch,
            Self::Find => IconName::FileSearch,
            Self::List => IconName::FolderOpen,
            Self::Other => IconName::Wrench,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_tools_have_distinct_icons_and_action_labels() {
        let grep = ToolKind::classify("grep", None);
        let find = ToolKind::classify("find", None);
        let list = ToolKind::classify("ls", None);
        assert!(matches!(grep.icon(), IconName::TextSearch));
        assert!(matches!(find.icon(), IconName::FileSearch));
        assert!(matches!(list.icon(), IconName::FolderOpen));
        assert_eq!(grep.action_key(), "conversation-tool-action-search");
        assert_eq!(find.action_key(), "conversation-tool-action-find");
        assert_eq!(list.action_key(), "conversation-tool-action-list");
    }
}
