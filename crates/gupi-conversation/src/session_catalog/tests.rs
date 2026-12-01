use super::*;
use serde_json::json;

fn scan_files(files: &[(&str, &str)]) -> (io::Result<Catalog>, Vec<ScanProgress>) {
    let root = tempfile::tempdir().unwrap();
    let sessions = root.path().join("custom-sessions");
    fs::create_dir(&sessions).unwrap();
    let mut options = Discovery::fallback();
    options.home = root.path().to_path_buf();
    options.current = options.home.clone();
    options.agent = options.home.join("agent");
    options.session_override = Some(sessions.clone());
    for (filename, contents) in files {
        let contents = contents.replace("$CWD", &json!(options.current).to_string());
        fs::write(sessions.join(filename), contents).unwrap();
    }
    let mut progress = Vec::new();
    let result = scan(&options, &[], &AtomicBool::new(false), |value| {
        progress.push(value);
    });
    (result, progress)
}

#[test]
fn invalid_session_files_do_not_hide_history_or_stall_progress() {
    let (result, progress) = scan_files(&[
        ("empty.jsonl", ""),
        ("unrelated.jsonl", "{\"type\":\"event\"}\n"),
        (
            "good.jsonl",
            "{\"type\":\"session\",\"id\":\"good\",\"cwd\":$CWD}\n",
        ),
        (
            "recoverable.jsonl",
            "\n{\"truncated\":\n{\"type\":\"session\",\"id\":\"recoverable\",\"cwd\":$CWD}\n",
        ),
    ]);

    let catalog = result.unwrap();
    let ids: BTreeSet<_> = catalog
        .sessions
        .iter()
        .map(|info| info.id.as_str())
        .collect();
    assert_eq!(ids, BTreeSet::from(["good", "recoverable"]));
    assert_eq!(
        progress.last(),
        Some(&ScanProgress::Reading {
            completed: 4,
            total: 4
        })
    );
}

#[test]
fn a_broken_record_does_not_hide_later_session_metadata() {
    let (result, _) = scan_files(&[(
        "recoverable.jsonl",
        concat!(
            "{\"type\":\"session\",\"id\":\"recoverable\",\"cwd\":$CWD}\n",
            "{\"type\":\"mess\n",
            "{\"type\":\"message\",\"timestamp\":\"2026-01-02T03:04:05Z\",",
            "\"message\":{\"role\":\"user\",\"content\":\"Visible message\"}}\n",
            "{\"type\":\"session_info\",\"name\":\"Visible title\"}\n",
            "{\"type\":"
        ),
    )]);

    let catalog = result.unwrap();
    let [info] = catalog.sessions.as_slice() else {
        panic!("expected one recoverable session");
    };
    assert_eq!(info.title(), "Visible title");
    assert_eq!(info.first_message, "Visible message");
    assert_eq!(info.activity, "2026-01-02T03:04:05Z");
}
