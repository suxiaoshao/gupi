//! Session-bound desktop resource navigation; Pi never executes these opens.
use super::*;
use fluent_bundle::FluentArgs;
use gpui_kit::component::notification::Notification;
use gupi_resources::links;
use gupi_settings::i18n::t_with_args;
use std::io;
use std::path::Path;

#[derive(Clone)]
pub(super) struct Context {
    owner: WeakEntity<HomeView>,
    key: String,
    binding: u64,
    pub(super) cwd: PathBuf,
}

impl Context {
    pub(super) fn open(&self, path: PathBuf, keyboard: bool, window: &mut Window, cx: &mut App) {
        let request = self.clone();
        let _ = self.owner.update(cx, |home, cx| {
            home.open_resource(request, path, keyboard, window, cx);
        });
    }

    pub(super) fn is_current(&self, home: &HomeView, cx: &App) -> bool {
        home.notification_visible
            && home.shown_key.as_ref() == Some(&self.key)
            && home.state.read(cx).selected().as_ref() == Some(&self.key)
            && home
                .state
                .read(cx)
                .sessions()
                .get(&self.key)
                .is_some_and(|session| {
                    session.binding() == self.binding && session.info().cwd == self.cwd
                })
    }
}

pub(super) fn open_link(
    context: Option<(&Context, &Path)>,
    value: &str,
    event: &ClickEvent,
    window: &mut Window,
    cx: &mut App,
) {
    if value.starts_with('#') || !links::activates_link(event) {
        return;
    }
    if let Some(url) = links::external_url(value) {
        cx.open_url(url.as_str());
    } else if let Some((context, base)) = context
        && let Some(path) = local_path(value, base)
    {
        context.open(path, matches!(event, ClickEvent::Keyboard(_)), window, cx);
    } else {
        link_not_opened(window, cx);
    }
}

fn link_not_opened(window: &mut Window, cx: &mut App) {
    window.push_notification(Notification::warning(t(cx, "link-not-opened")), cx);
}

/// URL resolution strips fragments and decodes escaped paths without shell expansion.
pub(super) fn local_path(value: &str, base: &Path) -> Option<PathBuf> {
    let path = Path::new(value);
    if value.starts_with('#') || !links::is_local_path(path) {
        return None;
    }
    // Windows drive paths use native path syntax, even though `C:` looks like a URI scheme.
    #[cfg(windows)]
    if path.is_absolute() {
        return Some(path.to_path_buf());
    }
    let url = url::Url::parse(value)
        .or_else(|_| {
            url::Url::from_directory_path(base)
                .map_err(|_| url::ParseError::RelativeUrlWithoutBase)?
                .join(value)
        })
        .ok()?;
    // The URL parser normalizes excess slashes in file URLs. Reject a
    // network-style spelling before that normalization changes its meaning.
    let excess_file_separators = value
        .trim_start_matches(|ch: char| ch <= ' ')
        .split_once(':')
        .is_some_and(|(scheme, rest)| {
            scheme.eq_ignore_ascii_case("file")
                && rest
                    .bytes()
                    .filter(|byte| !matches!(byte, b'\t' | b'\r' | b'\n'))
                    .take_while(|byte| matches!(byte, b'/' | b'\\'))
                    .take(4)
                    .count()
                    == 4
        });
    if url.host_str().is_some_and(|host| host != "localhost")
        || url.path().starts_with("//")
        || excess_file_separators
    {
        return None;
    }
    let path = url.to_file_path().ok()?;
    links::is_local_path(&path).then_some(path)
}

enum Target {
    File(PathBuf),
    Directory(PathBuf),
    ExternalFile(PathBuf),
    ExternalDirectory(PathBuf),
    RunnableFile(PathBuf),
}

fn resolve(cwd: Option<&Path>, path: &Path) -> io::Result<Target> {
    let real = path.canonicalize()?;
    if !links::is_local_path(&real) {
        return Err(io::Error::other("reference resolves to a network location"));
    }
    let metadata = real.metadata()?;
    if let Some(cwd) = cwd.filter(|cwd| links::is_local_path(cwd))
        && let Ok(root) = cwd.canonicalize()
        && let Ok(relative) = real.strip_prefix(root)
    {
        // Map the resolved identity back to the existing tree's spelling.
        let tree_path = cwd.join(relative);
        return Ok(if metadata.is_dir() {
            Target::Directory(tree_path)
        } else {
            Target::File(tree_path)
        });
    }
    if metadata.is_dir() {
        Ok(Target::ExternalDirectory(real))
    } else if !metadata.is_file() {
        Err(io::Error::other(
            "reference does not resolve to a regular file",
        ))
    } else if links::could_run(path, &real, &metadata) {
        Ok(Target::RunnableFile(real))
    } else {
        Ok(Target::ExternalFile(real))
    }
}

fn show_open_failure(error: io::Error, window: &mut Window, cx: &mut App) {
    tracing::warn!(%error, "resource open failed");
    window.push_notification(Notification::error(t(cx, "resource-open-failed")), cx);
}

pub(super) fn open_external(path: PathBuf, window: &mut Window, cx: &mut App) {
    let task = crate::host::open_file(path, cx);
    window
        .spawn(cx, async move |cx| {
            if let Err(error) = task.await {
                let _ = cx.update(|window, cx| show_open_failure(error, window, cx));
            }
        })
        .detach();
}

impl HomeView {
    pub(super) fn resource_context(&self, key: &str, cx: &App) -> Option<resource::Context> {
        let state = self.state.read(cx);
        let session = state.sessions().get(key)?;
        Some(resource::Context {
            owner: self.resource_owner.clone(),
            key: key.to_owned(),
            binding: session.binding(),
            cwd: session.info().cwd.clone(),
        })
    }

    pub(super) fn open_resource(
        &mut self,
        request: resource::Context,
        path: PathBuf,
        keyboard: bool,
        window: &mut Window,
        cx: &mut gpui_kit::Context<Self>,
    ) {
        if !request.is_current(self, cx) {
            return;
        }
        self.resource_open = None;
        if !links::is_local_path(&path) {
            link_not_opened(window, cx);
            return;
        }
        let path = if path.is_absolute() {
            path
        } else {
            request.cwd.join(path)
        };
        if !links::is_local_path(&path) {
            link_not_opened(window, cx);
            return;
        }
        if !path.is_absolute() {
            show_open_failure(
                io::Error::other("reference has no absolute base"),
                window,
                cx,
            );
            return;
        }
        let cwd = (!self.state.read(cx).is_temporary()).then(|| request.cwd.clone());
        let original = path.clone();
        let worker = cx.background_spawn(async move { resolve(cwd.as_deref(), &path) });
        self.resource_open = Some(cx.spawn_in(window, async move |home, cx| {
            let target = worker.await;
            let _ = home.update_in(cx, |home, window, cx| {
                if !request.is_current(home, cx) {
                    return;
                }
                match target {
                    Err(error) => show_open_failure(error, window, cx),
                    Ok(Target::ExternalFile(path)) => open_external(path, window, cx),
                    Ok(Target::ExternalDirectory(path)) => cx.reveal_path(&path),
                    Ok(Target::RunnableFile(path)) => {
                        cx.reveal_path(&path);
                        let name = original.file_name().unwrap_or(original.as_os_str());
                        let mut args = FluentArgs::new();
                        args.set("name", name.to_string_lossy().into_owned());
                        window.push_notification(
                            Notification::info(t_with_args(cx, "resource-shown-runnable", &args)),
                            cx,
                        );
                    }
                    Ok(Target::File(path)) => {
                        home.select_workspace_tab(None, window, cx);
                        home.ensure_panel(panes::Panel::Workspace, window, cx);
                        home.open_source(path, keyboard, window, cx);
                        if let Some(source) = home.source() {
                            source.update(cx, |source, cx| {
                                source.set_display_path(original.clone(), cx)
                            });
                        }
                    }
                    Ok(Target::Directory(path)) => {
                        home.select_workspace_tab(None, window, cx);
                        home.ensure_panel(panes::Panel::Workspace, window, cx);
                        home.reveal_file_tree(window, cx);
                        if let Some(files) = home.files() {
                            files.update(cx, |files, cx| files.reveal(path, window, cx));
                        }
                    }
                }
            });
        }));
    }
}

#[cfg(test)]
pub(super) fn record_http_requests(cx: &mut App) -> std::sync::Arc<std::sync::Mutex<Vec<String>>> {
    use gpui_kit::http_client::{AsyncBody, FakeHttpClient, Response, StatusCode};
    use std::sync::{Arc, Mutex};

    let requests = Arc::new(Mutex::new(Vec::new()));
    let log = requests.clone();
    cx.set_http_client(FakeHttpClient::create(move |request| {
        log.lock().unwrap().push(request.uri().to_string());
        async {
            Ok(Response::builder()
                .status(StatusCode::NOT_FOUND)
                .body(AsyncBody::empty())?)
        }
    }));
    requests
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::prelude::v1::test;
    use gpui_kit::InputEvent as _;

    // Transcript and summary images must stay local, including when malformed
    // embedded images cannot be decoded.
    #[gpui_kit::test]
    fn message_images_never_request_remote_addresses(cx: &mut TestAppContext) {
        use super::super::panes::tests::setup_initialized;
        use base64::Engine as _;
        use gpui_kit::component::WindowExt as _;
        use gpui_kit::test::TestWindowExt as _;
        use gupi_conversation::history::DisplayMessage;
        use std::io::Cursor;
        use std::sync::Arc;

        let directory = tempfile::tempdir().unwrap();
        let local = directory.path().join("message-local.png");
        let pixels = image::RgbaImage::from_pixel(4, 3, image::Rgba([38, 114, 158, 255]));
        pixels.save(&local).unwrap();
        let mut bytes = Cursor::new(Vec::new());
        pixels
            .write_to(&mut bytes, image::ImageFormat::Png)
            .unwrap();
        let bytes = bytes.into_inner();
        let embedded = base64::engine::general_purpose::STANDARD.encode(&bytes);
        let image = Arc::new(Image::from_bytes(ImageFormat::Png, bytes));
        let inline = "https://example.invalid/inline.png";
        let standalone = "https://example.invalid/standalone.png";
        let reference = "https://example.invalid/reference.png";
        let html = "https://example.invalid/html.png";
        let linked = "https://example.invalid/linked.png";
        let user = "https://example.invalid/user.png";
        let summary = "https://example.invalid/summary.png";
        let malformed = "data:image/png;base64,A";
        let unsupported = "data:text/plain;base64,dGVzdA==";
        let mut requests = None;
        let (_, visual) = setup_initialized(
            cx,
            gupi_settings::layout::LayoutState::default(),
            false,
            |home, window, cx| {
                requests = Some(record_http_requests(cx));
                home.update(cx, |home, cx| {
                    home.state.update(cx, |state, _| {
                        let session = state.sessions_for_test().get_mut("empty").unwrap();
                        session.info_for_test().cwd = directory.path().to_owned();
                        *session.binding_for_test() = 1;
                        *session.state_for_test() = Some(
                            serde_json::from_value(serde_json::json!({
                                "sessionId": "empty",
                                "isStreaming": false,
                                "isCompacting": false,
                            }))
                            .unwrap(),
                        );
                        session.mark_transcript_message_for_test();
                        let assistant = [
                            format!("Inline ![picture]({inline})."),
                            format!("![standalone]({standalone})"),
                            "![reference][picture]".into(),
                            format!("<img src=\"{html}\" alt=\"html\">"),
                            format!("[![linked]({linked})](https://example.invalid/)"),
                            "![existing local file](message-local.png)".into(),
                            format!("![embedded](data:image/png;base64,{embedded})"),
                            format!("![malformed]({malformed})"),
                            format!("![unsupported]({unsupported})"),
                            format!("[picture]: {reference}"),
                        ]
                        .join("\n\n");
                        for (id, message) in [
                            (
                                "image-user",
                                serde_json::json!({
                                    "role": "user",
                                    "content": [{ "type": "text", "text": format!("![user]({user})") }],
                                }),
                            ),
                            (
                                "image-assistant",
                                serde_json::json!({
                                    "role": "assistant",
                                    "stopReason": "stop",
                                    "content": [{ "type": "text", "text": assistant }],
                                }),
                            ),
                            (
                                "image-summary",
                                serde_json::json!({
                                    "role": "compaction",
                                    "content": format!("![summary]({summary})"),
                                }),
                            ),
                        ] {
                            session.live_for_test().push(DisplayMessage::new(id.into(), message));
                        }
                        *session.content_revision_for_test() += 1;
                    });
                    home.sync(false, window, cx);
                });
            },
        );
        let requests = requests.unwrap();
        visual.run_until_parked();
        visual.update(|window, cx| {
            window.render_frame(cx);
            assert!(image.get_render_image(window, cx).is_some());
            assert!(!ImageSource::from(local).is_asset_cached(cx));
            assert!(!ImageSource::from(SharedUri::from(malformed)).is_asset_cached(cx));
            assert!(!ImageSource::from(SharedUri::from(unsupported)).is_asset_cached(cx));
            window.click("summary-details-image-summary", cx);
        });
        visual.run_until_parked();
        visual.update(|window, cx| {
            window.render_frame(cx);
            assert!(window.has_active_dialog(cx));
            for url in [inline, standalone, reference, html, linked, user, summary] {
                assert!(!ImageSource::from(SharedUri::from(url)).is_asset_cached(cx));
            }
        });
        visual.run_until_parked();
        let requests = requests.lock().unwrap();
        assert!(
            requests.is_empty(),
            "unexpected image requests: {requests:?}"
        );
    }

    #[gpui_kit::test]
    fn message_links_only_handoff_web_and_mail(cx: &mut TestAppContext) {
        use super::super::panes::tests::setup_initialized;
        use gpui_kit::base::test_support::texts;
        use gupi_conversation::history::DisplayMessage;

        let (_, visual) = setup_initialized(
            cx,
            gupi_settings::layout::LayoutState::default(),
            false,
            |home, window, cx| {
                home.update(cx, |home, cx| {
                    home.state.update(cx, |state, _| {
                        let session = state.sessions_for_test().get_mut("empty").unwrap();
                        *session.binding_for_test() = 1;
                        *session.state_for_test() = Some(
                            serde_json::from_value(serde_json::json!({
                                "sessionId": "empty",
                                "isStreaming": false,
                                "isCompacting": false,
                            }))
                            .unwrap(),
                        );
                        session.mark_transcript_message_for_test();
                        let text = [
                            "[Unsupported destination](gupi-test://example.invalid/reference)",
                            "[Web documents](https://example.invalid/docs)",
                            "[Email team](mailto:team@example.invalid)",
                        ]
                        .join("\n\n");
                        session.live_for_test().push(DisplayMessage::new(
                            "resource-links".into(),
                            serde_json::json!({
                                "role": "assistant",
                                "stopReason": "stop",
                                "content": [{"type": "text", "text": text}],
                            }),
                        ));
                        *session.content_revision_for_test() += 1;
                    });
                    home.sync(false, window, cx);
                });
            },
        );
        let click = |visual: &mut VisualTestContext, label| {
            let position = visual.update(|window, cx| {
                window.draw(cx).clear(cx);
                let bounds = texts(window)
                    .into_iter()
                    .find(|text| text.text() == label)
                    .unwrap_or_else(|| panic!("missing link {label}"))
                    .bounds();
                bounds.origin + point(px(4.), bounds.size.height / 2.)
            });
            visual.simulate_click(position, Default::default());
            visual.run_until_parked();
        };
        click(visual, "Unsupported destination");
        assert_eq!(visual.opened_url(), None);
        visual.update(|window, cx| assert_eq!(window.notifications(cx).len(), 1));
        click(visual, "Web documents");
        assert_eq!(
            visual.opened_url().as_deref(),
            Some("https://example.invalid/docs")
        );
        click(visual, "Email team");
        assert_eq!(
            visual.opened_url().as_deref(),
            Some("mailto:team@example.invalid")
        );
    }

    // Prevent project-prefix and symlink aliases from routing to the wrong owner.
    #[test]
    fn canonical_targets_and_file_urls_keep_project_boundaries() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("project");
        let other = directory.path().join("project-other");
        std::fs::create_dir_all(root.join("sub")).unwrap();
        std::fs::create_dir_all(&other).unwrap();
        let file = root.join("sub/a b.md");
        std::fs::write(&file, "# local").unwrap();
        let outside = other.join("file.md");
        std::fs::write(&outside, "outside").unwrap();
        assert!(matches!(resolve(Some(&root), &file), Ok(Target::File(path)) if path == file));
        assert!(
            matches!(resolve(Some(&root), &root.join("sub")), Ok(Target::Directory(path)) if path == root.join("sub"))
        );
        assert!(matches!(resolve(Some(&root), &root), Ok(Target::Directory(path)) if path == root));
        assert!(
            matches!(resolve(Some(&root), &outside), Ok(Target::ExternalFile(path)) if path == outside.canonicalize().unwrap())
        );
        assert_eq!(
            local_path("sub/a%20b.md#heading", &root),
            Some(file.clone())
        );
        assert_eq!(local_path("https://example.com/file.md", &root), None);
        assert_eq!(local_path("#heading", &root), None);
        assert_eq!(
            local_path("file://example.invalid/share/note.txt", &root),
            None
        );
        assert_eq!(local_path("//example.invalid/share/note.txt", &root), None);
        assert_eq!(
            local_path("file:////example.invalid/share/note.txt", &root),
            None
        );
        assert_eq!(
            local_path(
                &format!("{}#heading", url::Url::from_file_path(&file).unwrap()),
                &root
            ),
            Some(file.clone())
        );
        #[cfg(windows)]
        for value in [r"C:\project\file.md", "C:/project/file.md"] {
            assert_eq!(local_path(value, &root), Some(PathBuf::from(value)));
        }
        #[cfg(windows)]
        for value in [r"\\server\share\note.txt", r"\\?\UNC\server\share\note.txt"] {
            assert_eq!(local_path(value, &root), None);
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            symlink(&outside, root.join("outside")).unwrap();
            symlink(&root, directory.path().join("alias")).unwrap();
            symlink(&file, other.join("inside")).unwrap();
            assert!(matches!(
                resolve(Some(&root), &root.join("outside")),
                Ok(Target::ExternalFile(_))
            ));
            assert!(
                matches!(resolve(Some(&root), &other.join("inside")), Ok(Target::File(path)) if path == file)
            );
            let alias = directory.path().join("alias");
            assert!(
                matches!(resolve(Some(&alias), &file), Ok(Target::File(path)) if path == alias.join("sub/a b.md"))
            );
        }
    }

    #[test]
    fn external_references_route_documents_to_open_and_programs_to_reveal() {
        let root = tempfile::tempdir().unwrap();
        let document = root.path().join("report.pdf");
        let package = root.path().join("Tool.app");
        #[cfg(windows)]
        let script = root.path().join("fixture.bat");
        #[cfg(unix)]
        let script = root.path().join("fixture.sh");
        std::fs::create_dir(&package).unwrap();
        std::fs::File::create(&document).unwrap();
        std::fs::File::create(&script).unwrap();
        assert!(matches!(
            resolve(None, &document),
            Ok(Target::ExternalFile(_))
        ));
        assert!(matches!(
            resolve(None, &package),
            Ok(Target::ExternalDirectory(_))
        ));
        assert!(matches!(
            resolve(None, &script),
            Ok(Target::RunnableFile(_))
        ));
        assert!(resolve(None, &root.path().join("missing.pdf")).is_err());
        #[cfg(unix)]
        {
            use std::os::unix::fs::{PermissionsExt, symlink};
            let file = root.path().join("fixture");
            std::fs::File::create(&file).unwrap();
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o700)).unwrap();
            assert!(matches!(resolve(None, &file), Ok(Target::RunnableFile(_))));
            let alias = root.path().join("note.txt");
            symlink(&script, &alias).unwrap();
            assert!(matches!(resolve(None, &alias), Ok(Target::RunnableFile(_))));
        }
    }

    // Exercise the rendered resource button and the semantic command's async
    // ownership: an old session or an older open cannot change the visible file.
    #[gpui_kit::test]
    async fn resource_buttons_route_to_files_and_drop_obsolete_opens(cx: &mut TestAppContext) {
        use gpui_kit::component::Root;
        use gpui_kit::test::{TestAppContextExt as _, TestWindowExt as _};
        use gupi_conversation::{
            conversation::{ConversationState, Session},
            history::DisplayMessage,
            session_catalog::SessionInfo,
        };
        struct Opened(Vec<PathBuf>);
        impl Global for Opened {}

        let fixture = tempfile::tempdir().unwrap();
        let root = fixture.path().join("project");
        std::fs::create_dir_all(root.join("folder")).unwrap();
        let file = root.join("file.rs");
        let latest = root.join("latest.rs");
        let outside = fixture.path().join("outside.rs");
        for path in [&file, &latest, &outside] {
            std::fs::write(path, "fn main() {}\n").unwrap();
        }
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::host::install_headless(cx);
            app_theme::init(cx);
            gupi_settings::theme::init(cx);
            gupi_settings::i18n::apply(Default::default(), cx);
            gupi_settings::keybindings::apply(&Default::default(), cx);
            gupi_pi_runtime::init(cx);
            cx.set_global(gupi_settings::layout::LayoutState::default());
            cx.set_global(TestLayoutDirectory(fixture.path().join("settings")));
            cx.set_global(Opened(vec![]));
            cx.set_global(crate::host::Host::new(
                |path, cx| {
                    cx.global_mut::<Opened>().0.push(path);
                    Task::ready(Ok(()))
                },
                |_, _, _| {},
                |_, _| {},
                |_, _, _, _| {},
            ));
        });
        let state = cx.new(|cx| ConversationState::new("unused-pi".into(), cx));
        state.update(cx, |state, _| {
            for key in ["a", "b"] {
                let mut session = Session::new(SessionInfo::new(Default::default(), key.into(), root.clone()), String::new());
                *session.binding_for_test() = 1;
                *session.state_for_test() = Some(serde_json::from_value(serde_json::json!({"sessionId":key,"isStreaming":false,"isCompacting":false})).unwrap());
                session.mark_transcript_message_for_test();
                session.live_for_test().push(DisplayMessage::new("resource".into(), serde_json::json!({"role":"assistant","stopReason":"stop","content":[{"type":"text","text":format!("[Open file]({})", url::Url::from_file_path(&file).unwrap())}]})));
                *session.content_revision_for_test() += 1;
                state.sessions_for_test().insert(key.into(), session);
            }
            *state.selected_for_test() = Some("a".into());
        });
        let mut home = None;
        let (_, cx) = cx.add_window_view(|window, cx| {
            let view = cx.new(|cx| HomeView::with_state(state.clone(), window, cx));
            home = Some(view.clone());
            Root::new(view, window, cx)
        });
        let home = home.unwrap();
        let handle = cx.update(|window, _| window.window_handle());
        cx.simulate_resize(size(px(1728.), px(900.)));
        cx.update(|window, cx| window.click("file-link-0", cx));
        cx.condition(&home, |home, _| home.source().is_some()).await;
        cx.update(|window, cx| {
            let view = home.read(cx);
            assert_eq!(view.source().unwrap().read(cx).path, file);
            assert!(view.pane_layout.visible(panes::Panel::Workspace));
            assert!(cx.global::<Opened>().0.is_empty());
            let request = view.resource_context("a", cx).unwrap();
            request.open(root.join("folder"), true, window, cx);
        });
        cx.run_until_parked();
        cx.update(|window, cx| {
            let view = home.read(cx);
            assert_eq!(
                view.source().unwrap().read(cx).path,
                file,
                "directory open retains the preview"
            );
            assert!(view.files().unwrap().read(cx).is_focused(window, cx));
            let request = view.resource_context("a", cx).unwrap();
            // The later intent wins even if both background resolutions are queued.
            request.open(file.clone(), false, window, cx);
            request.open(latest.clone(), false, window, cx);
        });
        cx.condition(&home, |home, cx| {
            home.source()
                .is_some_and(|source| source.read(cx).path == latest)
        })
        .await;
        cx.update(|window, cx| {
            home.read(cx)
                .resource_context("a", cx)
                .unwrap()
                .open(file.clone(), false, window, cx);
            home.update(cx, |home, cx| {
                home.open_source(latest.clone(), false, window, cx)
            });
        });
        cx.run_until_parked();
        cx.update(|_, cx| assert_eq!(home.read(cx).source().unwrap().read(cx).path, latest));
        cx.update(|window, cx| {
            let request = home.read(cx).resource_context("a", cx).unwrap();
            request.open(outside.clone(), false, window, cx);
            state.update(cx, |state, _| *state.selected_for_test() = Some("b".into()));
            home.update(cx, |home, cx| home.sync(false, window, cx));
        });
        cx.run_until_parked();
        cx.update(|window, cx| {
            assert!(
                cx.global::<Opened>().0.is_empty(),
                "stale external open has no side effect"
            );
            assert!(home.read(cx).source().is_none());
            state.update(cx, |state, _| *state.selected_for_test() = Some("a".into()));
            home.update(cx, |home, cx| home.sync(false, window, cx));
            assert_eq!(home.read(cx).source().unwrap().read(cx).path, latest);
            let request = home.read(cx).resource_context("a", cx).unwrap();
            request.open(outside.clone(), false, window, cx);
            home.update(cx, |home, cx| {
                home.set_notification_visible(false, window, cx)
            });
        });
        cx.run_until_parked();
        cx.update(|window, cx| {
            assert!(cx.global::<Opened>().0.is_empty());
            home.update(cx, |home, cx| {
                home.set_notification_visible(true, window, cx)
            });
            let request = home.read(cx).resource_context("a", cx).unwrap();
            request.open(outside.clone(), false, window, cx);
        });
        cx.run_until_parked();
        let outside = outside.canonicalize().unwrap();
        cx.update(|_, cx| assert_eq!(cx.global::<Opened>().0, vec![outside.clone()]));
        cx.update(|window, cx| {
            let input = home.read(cx).input.clone();
            let token = gupi_resources::composer_resources::file_token(&file, false);
            let range = 0..'\u{fffc}'.len_utf8();
            input.update(cx, |input, cx| {
                input.insert_token(0..0, token, window, cx);
            });
            window.render_frame(cx);
            let bounds = input.read(cx).range_to_bounds(&range).unwrap();
            let composer = window.find("conversation-composer").bounds();
            window.click_at(
                "conversation-composer",
                bounds.center() - composer.origin,
                cx,
            );
        });
        cx.condition(&home, |home, cx| {
            home.source()
                .is_some_and(|source| source.read(cx).path == file)
        })
        .await;
        for (name, width, height) in [("picture.png", 1600, 400), ("small.png", 100, 100)] {
            let picture = root.join(name);
            image::RgbaImage::from_pixel(width, height, image::Rgba([0, 128, 255, 255]))
                .save(&picture)
                .unwrap();
            cx.update(|window, cx| {
                home.read(cx).resource_context("a", cx).unwrap().open(
                    picture.clone(),
                    false,
                    window,
                    cx,
                );
            });
            cx.wait_for(handle, std::time::Duration::from_secs(2), |window, cx| {
                home.read(cx)
                    .source()
                    .is_some_and(|source| source.read(cx).path == picture)
                    && window
                        .try_find("file-image-zoom-in")
                        .is_some_and(|button| button.disabled() != Some(true))
            })
            .await;
            cx.update(|window, cx| {
                if width == 100 {
                    assert_eq!(
                        window.find("image-preview-bitmap").bounds().size,
                        size(px(100.), px(100.)),
                        "initial Fit uses the small image's natural size before any controls"
                    );
                }
                for id in [
                    "file-image-original",
                    "file-image-zoom-out",
                    "file-image-zoom-in",
                    "file-image-fit",
                ] {
                    window.click(id, cx);
                }
                let before = window.find("image-preview-bitmap").bounds().size.width;
                assert!(
                    before <= px(width as f32),
                    "Fit never enlarges the natural image"
                );
                if width == 100 {
                    assert_eq!(before, px(100.), "small images fit at natural size");
                }
                window.click("file-image-zoom-in", cx);
                window.render_frame(cx);
                assert!(
                    window.find("image-preview-bitmap").bounds().size.width > before,
                    "zooming in from Fit must enlarge the displayed image"
                );
                window.click("file-image-fit", cx);
                window.render_frame(cx);
                let surface = window.find("file-image-canvas").bounds();
                // Fit can leave empty space around the image. Zoom at an off-center image point.
                let prior = window.find("image-preview-bitmap").bounds();
                let unit = point(0.35, 0.6);
                let position = prior.origin + point(prior.size.width * unit.x, prior.size.height * unit.y);
                let modifiers = Modifiers {
                    control: true,
                    ..Default::default()
                };
                window.dispatch_event(
                    MouseMoveEvent {
                        position,
                        pressed_button: None,
                        modifiers,
                    }
                    .to_platform_input(),
                    cx,
                );
                window.render_frame(cx);
                window.dispatch_event(
                    ScrollEvent {
                        source: ScrollSource::Pointer,
                        position,
                        delta: ScrollDelta::Pixels(point(px(0.), px(20.))),
                        modifiers,
                        touch_phase: TouchPhase::Moved,
                    }
                    .to_platform_input(),
                    cx,
                );
                window.render_frame(cx);
                let after = window.find("image-preview-bitmap").bounds().size.width;
                assert!(after > before, "modified wheel zooms the loaded image");
                let zoomed = window.find("image-preview-bitmap").bounds();
                let anchored =
                    zoomed.origin + point(zoomed.size.width * unit.x, zoomed.size.height * unit.y);
                assert!(
                    (anchored.x - position.x).abs() <= px(1. / window.scale_factor())
                        && (anchored.y - position.y).abs() <= px(1. / window.scale_factor()),
                    "wheel zoom keeps the image point under the pointer: {prior:?} -> {zoomed:?}, pointer={position:?}, actual={anchored:?}"
                );
                window.dispatch_event(
                    PinchEvent {
                        position,
                        delta: 0.1,
                        modifiers: Modifiers::default(),
                        phase: TouchPhase::Moved,
                    }
                    .to_platform_input(),
                    cx,
                );
                window.render_frame(cx);
                assert!(window.find("image-preview-bitmap").bounds().size.width > after);
                for _ in 0..10 {
                    if window.find("image-preview-bitmap").bounds().size.width > surface.size.width { break; }
                    window.click("file-image-zoom-in", cx);
                }
                assert!(window.find("image-preview-bitmap").bounds().size.width > surface.size.width);
                for direction in [1., -1.] {
                    for _ in 0..20 {
                        let image = window.find("image-preview-bitmap").bounds();
                        if (direction > 0. && image.left() >= surface.left())
                            || (direction < 0. && image.right() <= surface.right())
                        {
                            break;
                        }
                        window.drag(
                            surface.center(),
                            surface.center() + point(surface.size.width * 0.4 * direction, px(0.)),
                            cx,
                        );
                    }
                    let image = window.find("image-preview-bitmap").bounds();
                    let edge = if direction > 0. {
                        image.left()
                    } else {
                        image.right()
                    };
                    assert!(
                        edge >= surface.left() && edge <= surface.right(),
                        "both edges of an enlarged image can be reached by panning"
                    );
                }
                let position = surface.center();
                for button in [MouseButton::Left, MouseButton::Middle] {
                    let prior = window.find("image-preview-bitmap").bounds();
                    window.dispatch_event(MouseDownEvent {
                        button, position, click_count: 1, modifiers: Modifiers::default(), first_mouse: false,
                    }.to_platform_input(), cx);
                    window.dispatch_event(MouseMoveEvent {
                        position: position + point(px(35.), px(22.)), pressed_button: Some(button), modifiers: Modifiers::default(),
                    }.to_platform_input(), cx);
                    window.dispatch_event(MouseUpEvent {
                        button, position: position + point(px(55.), px(44.)), click_count: 1, modifiers: Modifiers::default(),
                    }.to_platform_input(), cx);
                    window.render_frame(cx);
                    let after = window.find("image-preview-bitmap").bounds();
                    assert_eq!(after.size, prior.size);
                    assert_eq!(after.origin - prior.origin, point(px(55.), px(44.)), "{button:?} drag pans through the final release position");
                }
                let prior = window.find("image-preview-bitmap").bounds();
                window.dispatch_event(ScrollEvent {
                    source: ScrollSource::Pointer,
                    position, delta: ScrollDelta::Pixels(point(px(37.), px(0.))), modifiers: Modifiers::default(), touch_phase: TouchPhase::Moved,
                }.to_platform_input(), cx);
                window.render_frame(cx);
                let after = window.find("image-preview-bitmap").bounds();
                assert_eq!(after.size, prior.size, "ordinary scrolling never zooms");
                assert_eq!(after.origin - prior.origin, point(px(37.), px(0.)), "horizontal scrolling pans the Files image");
            });
        }
        let broken = root.join("broken.png");
        std::fs::write(&broken, "not a bitmap").unwrap();
        cx.update(|window, cx| {
            home.read(cx).resource_context("a", cx).unwrap().open(
                broken.clone(),
                false,
                window,
                cx,
            );
        });
        cx.wait_for(handle, std::time::Duration::from_secs(2), |window, _| {
            window.try_find("preview-open-external").is_some()
        })
        .await;
        cx.update(|window, cx| window.click("preview-open-external", cx));
        cx.run_until_parked();
        cx.update(|_, cx| assert_eq!(cx.global::<Opened>().0, vec![outside, broken]));
        // A temporary Home must use the external opener even for its own cwd.
        cx.update(|window, cx| {
            state.update(cx, |state, cx| {
                let session = state.sessions_for_test().remove("a").unwrap();
                let mut temporary = ConversationState::temporary("unused-pi".into(), cx);
                temporary.sessions_for_test().insert("a".into(), session);
                *temporary.selected_for_test() = Some("a".into());
                *state = temporary;
            });
            home.update(cx, |home, cx| home.sync(false, window, cx));
            let request = home.read(cx).resource_context("a", cx).unwrap();
            request.open(file.clone(), false, window, cx);
        });
        cx.run_until_parked();
        cx.update(|_, cx| {
            assert_eq!(
                cx.global::<Opened>().0.last(),
                Some(&file.canonicalize().unwrap())
            );
            assert_ne!(home.read(cx).source().unwrap().read(cx).path, file);
        });
    }
}
