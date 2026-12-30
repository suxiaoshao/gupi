use super::Field;
use super::Load;
use super::Page;
use super::PiConfig;
use super::Support;
use super::Trust;
use super::fields;
use super::forms::Slot;
use super::model_scope;
use super::supports;
use gpui_kit::AppContext as _;
use gpui_kit::Context;
use gpui_kit::Entity;
use gpui_kit::EntityInputHandler as _;
use gpui_kit::IntoElement;
use gpui_kit::Render;
use gpui_kit::TestAppContext;
use gpui_kit::Window;
use gpui_kit::component::input::InputState;
use gpui_kit::div;
use gupi_pi_runtime::PiProbeController;
use gupi_resources::pi_settings::Scope;
use gupi_resources::pi_settings::trust;
use serde_json::Value;
use serde_json::json;
use std::fs;
use std::path::Path;

impl crate::features::settings::SettingsView {
    pub(crate) fn seed_quit_draft_for_test(&self, saving: bool, cx: &mut gpui_kit::App) {
        self.pi_config.update(cx, |config, cx| {
            super::forms::ConversationDraft::STEERING
                .set(&config.conversation, Slot::Set("all".into()), cx)
                .expect("scalar steering path");
            if saving {
                config.saving = Some(gpui_kit::Task::ready(()));
            }
        });
    }

    pub(crate) fn quit_waits_for_save_for_test(&self, cx: &gpui_kit::App) -> bool {
        self.pi_config.read(cx).leave_after_save.is_some()
    }
}

#[test]
fn version_gate_accepts_1_1_and_later() {
    for version in ["1.1.0", "v1.1.3", "1.2.0-beta.1", "2.0.0"] {
        assert!(supports(version), "{version}");
    }
    for version in ["1.0.9", "0.9.0", "", "unknown", "1"] {
        assert!(!supports(version), "{version}");
    }
}

/// Keeps the config entity alive for the window's lifetime.
struct Host {
    _config: Entity<PiConfig>,
}
impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

/// A config entity over a temporary agent directory and a Pi 1.1.0 probe.
fn setup<'a>(
    cx: &'a mut TestAppContext,
    agent: &Path,
) -> (Entity<PiConfig>, &'a mut gpui_kit::VisualTestContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::app::init_capability_hosts(cx);
        gupi_settings::i18n::apply(gupi_settings::config::AppLanguage::English, cx);
    });
    let agent = agent.to_owned();
    let mut config = None;
    let (_, window) = cx.add_window_view(|window, cx| {
        let probe = cx.new(|_| {
            let mut probe = PiProbeController::new();
            assert!(
                probe
                    .operation_mut_for_test()
                    .settle(Ok(pi_rpc::probe::PiProbeData {
                        command: "/missing/pi".into(),
                        version: "1.1.0".into(),
                    }))
            );
            probe
        });
        let entity = cx.new(|cx| {
            let mut this = PiConfig::new(probe, window, cx);
            this.set_agent_for_test(agent, cx);
            this.activate(cx);
            this
        });
        config = Some(entity.clone());
        Host { _config: entity }
    });
    window.run_until_parked();
    (config.unwrap(), window)
}

fn read(path: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

fn save(config: &Entity<PiConfig>, page: Page, window: &mut gpui_kit::VisualTestContext) {
    window
        .update(|window, cx| config.update(cx, |this, cx| this.save(Some(page), None, window, cx)));
    window.run_until_parked();
}

#[gpui_kit::test]
fn upgrading_pi_preserves_saved_install_telemetry_when_saving_other_tools(cx: &mut TestAppContext) {
    let agent = tempfile::tempdir().unwrap();
    let global = agent.path().join("settings.json");
    fs::write(&global, r#"{"enableInstallTelemetry":true}"#).unwrap();
    let (config, window) = setup(cx, agent.path());
    config.update(window, |this, cx| {
        assert!(this.supports_install_telemetry(cx));
        this.set_values(Field::Telemetry, vec![Slot::Set(json!(false))], cx);
        assert!(this.pending(Field::Telemetry, cx));
        this.applied_pi
            .update(cx, |probe, _| *probe = PiProbeController::new());
        assert!(!this.supports_install_telemetry(cx));
        this.applied_pi.update(cx, |probe, _| {
            assert!(
                probe
                    .operation_mut_for_test()
                    .settle(Ok(pi_rpc::probe::PiProbeData {
                        command: "/missing/pi".into(),
                        version: "1.7.0".into(),
                    }))
            );
        });
        assert!(!this.supports_install_telemetry(cx));
        this.set_values(Field::ShellPrefix, vec![Slot::Set(json!("custom"))], cx);
    });
    save(&config, Page::Tools, window);
    assert_eq!(
        read(&global),
        json!({"enableInstallTelemetry":true,"shellCommandPrefix":"custom"})
    );
}

// Drive the same edit entry as native typing; set_value is silent projection.
fn native_input(
    input: &mut InputState,
    text: &str,
    window: &mut Window,
    cx: &mut Context<InputState>,
) {
    let range = 0..input.value().encode_utf16().count();
    input.replace_text_in_range(Some(range), text, window, cx);
}

fn input_text(
    config: &Entity<PiConfig>,
    field: Field,
    text: &str,
    visual: &mut gpui_kit::VisualTestContext,
) {
    visual.update(|window, cx| {
        let input = config.update(cx, |this, cx| this.input(field, window, cx));
        input.update(cx, |input, cx| {
            native_input(input, text, window, cx);
        });
    });
    visual.run_until_parked();
}

fn append(config: &Entity<PiConfig>, text: &str, visual: &mut gpui_kit::VisualTestContext) {
    visual.update(|window, cx| {
        config.update(cx, |this, cx| {
            this.append_pattern(text.to_owned(), window, cx)
        })
    });
    visual.run_until_parked();
}

fn remove_all(config: &Entity<PiConfig>, visual: &mut gpui_kit::VisualTestContext) {
    visual.update(|window, cx| {
        config.update(cx, |this, cx| {
            while let Some(key) = this.row_keys(cx).into_iter().next() {
                this.remove_pattern(&key, window, cx);
            }
        })
    });
    visual.run_until_parked();
}

#[gpui_kit::test]
fn page_save_writes_only_that_page_and_keeps_other_drafts(cx: &mut TestAppContext) {
    let agent = tempfile::tempdir().unwrap();
    let global = agent.path().join("settings.json");
    fs::write(
        &global,
        r#"{"theme":"dark","compaction":{"enabled":true,"custom":1}}"#,
    )
    .unwrap();
    let (config, window) = setup(cx, agent.path());
    config.update(window, |this, cx| {
        assert_eq!(this.support(cx), Support::Ready);
        this.set_values(Field::Compaction, vec![Slot::Set(json!(false))], cx);
        this.set_values(Field::MaxRetries, vec![Slot::Set(json!(5))], cx);
    });
    save(&config, Page::Conversation, window);
    assert_eq!(
        read(&global),
        json!({"theme":"dark","compaction":{"enabled":false,"custom":1}})
    );
    config.update(window, |this, cx| {
        assert_eq!(
            Field::ALL
                .into_iter()
                .filter(|f| this.pending(*f, cx))
                .collect::<Vec<_>>(),
            [Field::MaxRetries]
        );
        assert!(this.error.is_none());
    });
}

#[gpui_kit::test]
fn invalid_drafts_block_saving_and_writing_back_the_stored_value_clears_a_draft(
    cx: &mut TestAppContext,
) {
    let agent = tempfile::tempdir().unwrap();
    let global = agent.path().join("settings.json");
    fs::write(&global, r#"{"retry":{"maxRetries":2}}"#).unwrap();
    let (config, window) = setup(cx, agent.path());
    input_text(&config, Field::MaxRetries, "-1", window);
    config.update(window, |this, cx| {
        assert_eq!(
            this.snapshot(cx).value(Field::MaxRetries),
            vec![Slot::Set(json!(2))]
        );
        assert!(this.invalid(Field::MaxRetries, cx));
    });
    save(&config, Page::Network, window);
    config.update(window, |this, _| {
        assert!(
            this.error.is_some(),
            "invalid text is reported, not written"
        );
    });
    input_text(&config, Field::MaxRetries, "2", window);
    config.update(window, |this, cx| {
        assert!(
            !this.has_unsaved(cx),
            "typing the stored value is no change"
        );
        assert!(
            this.error.is_none(),
            "correcting the input clears the old save error"
        );
    });
    assert_eq!(read(&global), json!({"retry":{"maxRetries":2}}));
}

#[gpui_kit::test]
fn same_field_external_change_is_a_conflict_that_keeps_the_draft(cx: &mut TestAppContext) {
    let agent = tempfile::tempdir().unwrap();
    let global = agent.path().join("settings.json");
    fs::write(&global, r#"{"steeringMode":"all"}"#).unwrap();
    let (config, window) = setup(cx, agent.path());
    config.update(window, |this, cx| {
        this.set_values(Field::Steering, vec![Slot::Set(json!("one-at-a-time"))], cx);
    });
    fs::write(&global, r#"{"steeringMode":"all","followUpMode":"all"}"#).unwrap();
    // A different leaf changed: the save still succeeds and keeps it.
    save(&config, Page::Conversation, window);
    assert_eq!(
        read(&global),
        json!({"steeringMode":"one-at-a-time","followUpMode":"all"})
    );

    config.update(window, |this, cx| {
        this.set_values(Field::Steering, vec![Slot::Set(json!("all"))], cx);
    });
    fs::write(&global, r#"{"followUpMode":"all"}"#).unwrap();
    save(&config, Page::Conversation, window);
    assert_eq!(
        read(&global),
        json!({"followUpMode":"all"}),
        "nothing overwritten"
    );
    config.update(window, |this, cx| {
        assert_eq!(this.conflicts, [Field::Steering]);
        assert!(this.pending(Field::Steering, cx), "the draft survives");
    });
}

#[gpui_kit::test]
fn project_scope_writes_the_project_file_and_reports_trust(cx: &mut TestAppContext) {
    let agent = tempfile::tempdir().unwrap();
    let project = tempfile::tempdir().unwrap();
    let global = agent.path().join("settings.json");
    fs::write(
        &global,
        r#"{"compaction":{"enabled":false},"httpProxy":"http://p"}"#,
    )
    .unwrap();
    let (config, window) = setup(cx, agent.path());
    config.update(window, |this, cx| {
        this.set_scope(Scope::Project(project.path().to_owned()), cx)
    });
    window.run_until_parked();
    config.update(window, |this, cx| {
        assert_eq!(this.trust, Some(Trust::Untrusted));
        let Load::Ready(files) = &this.files else {
            panic!("loaded")
        };
        let inherited = files.resolve(Field::Compaction, None);
        assert_eq!(inherited.source, fields::Source::Global);
        // Editing a value writes it to this project without granting trust.
        this.set_values(Field::Compaction, vec![Slot::Set(json!(false))], cx);
    });
    save(&config, Page::Conversation, window);
    assert_eq!(
        read(&project.path().join(".pi/settings.json")),
        json!({"compaction":{"enabled":false}})
    );
    assert_eq!(
        read(&global),
        json!({"compaction":{"enabled":false},"httpProxy":"http://p"}),
        "the global file is untouched"
    );
    assert!(
        !trust::file(agent.path()).exists(),
        "saving grants no trust"
    );

    window.update(|window, cx| config.update(cx, |this, cx| this.trust(window, cx)));
    window.run_until_parked();
    config.update(window, |this, _| {
        assert_eq!(this.trust, Some(Trust::Trusted))
    });
    let records = read(&trust::file(agent.path()));
    let key = trust::canonical(project.path())
        .to_string_lossy()
        .into_owned();
    assert_eq!(records, json!({ key: true }));
}

#[gpui_kit::test]
fn discarding_restores_the_files_as_read(cx: &mut TestAppContext) {
    let agent = tempfile::tempdir().unwrap();
    let (config, window) = setup(cx, agent.path());
    config.update(window, |this, cx| {
        this.set_values(Field::Proxy, vec![Slot::Set(json!("http://x"))], cx);
        this.set_values(Field::Compaction, vec![Slot::Set(json!(false))], cx);
        this.discard(Some(Page::Network), cx);
        assert_eq!(
            Field::ALL
                .into_iter()
                .filter(|f| this.pending(*f, cx))
                .collect::<Vec<_>>(),
            [Field::Compaction]
        );
        this.discard(None, cx);
        assert!(!this.has_unsaved(cx));
    });
    assert!(!agent.path().join("settings.json").exists());
}

struct PageHost(Entity<PiConfig>, Page);
struct Outer(Entity<PageHost>);
impl Render for Outer {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.0.clone()
    }
}
impl Render for PageHost {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        PiConfig::page(&self.0, self.1, cx).content(
            String::new(),
            crate::features::settings::composition::PageLayout::new(
                window.viewport_size().width,
                window.rem_size(),
            ),
        )
    }
}

#[gpui_kit::test]
fn all_three_pages_render_fields_in_each_scope(cx: &mut TestAppContext) {
    let agent = tempfile::tempdir().unwrap();
    let project = tempfile::tempdir().unwrap();
    fs::write(
        agent.path().join("settings.json"),
        r#"{"defaultProvider":"p","defaultModel":"m","defaultThinkingLevel":"xhigh","httpProxy":"http://p","enabledModels":["p/m","*sonnet*:high"]}"#,
    )
    .unwrap();
    let (config, _) = setup(cx, agent.path());
    // Rendering would otherwise start a model query with a real Pi process.
    config.update(cx, |this, _| {
        this.models = super::Models::Failed("offline".into())
    });
    // One window, like the settings screen: the model picker is shared state.
    let mut host = None;
    let (_, window) = cx.add_window_view(|_, cx| {
        let view = cx.new(|_| PageHost(config.clone(), Page::Conversation));
        host = Some(view.clone());
        Outer(view)
    });
    let host = host.unwrap();
    for scope in [Scope::Global, Scope::Project(project.path().to_owned())] {
        config.update(window, |this, cx| {
            this.set_scope(scope.clone(), cx);
            this.models = super::Models::Failed("offline".into());
        });
        window.run_until_parked();
        for page in [Page::Conversation, Page::Network, Page::Tools] {
            host.update(window, |host, cx| {
                host.1 = page;
                cx.notify();
            });
            window.simulate_resize(gpui_kit::size(gpui_kit::px(480.), gpui_kit::px(900.)));
            window.run_until_parked();
        }
        host.update(window, |host, cx| {
            host.1 = Page::Conversation;
            cx.notify();
        });
        window.update(|window, cx| {
            config.update(cx, |this, cx| {
                let key = this.row_keys(cx)[1].clone();
                this.move_pattern(&key, false, window, cx);
            })
        });
        window.run_until_parked();
        config.update(window, |this, cx| {
            assert_eq!(
                this.snapshot(cx).value(Field::ModelScope),
                vec![Slot::Set(json!(["*sonnet*:high", "p/m"]))]
            );
            this.discard(None, cx);
        });
        window.run_until_parked();
        config.update(window, |this, cx| {
            assert!(
                !this.has_unsaved(cx),
                "input synchronization must not pin inherited values"
            );
        });
    }
    config.update(cx, |this, cx| {
        assert!(matches!(this.files, Load::Ready(_)));
        assert!(!this.has_unsaved(cx), "rendering never creates drafts");
    });
}

#[gpui_kit::test]
async fn reload_keeps_the_model_query_and_its_cleanup(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    cx.update(gpui_tokio::init);
    cx.update(gupi_pi_runtime::init);
    let agent = tempfile::tempdir().unwrap();
    let (config, cx) = setup(cx, agent.path());
    let id = cx.update(|window, cx| {
        config.update(cx, |this, cx| {
            this.load_models(window, cx);
            let id = this.model_instance.unwrap();
            this.reload(cx);
            assert_eq!(this.model_instance, Some(id));
            assert!(this.model_task.is_some());
            id
        })
    });
    // The missing executable fails the real query, which must still settle
    // and remove its temporary runtime instance after the settings reload.
    cx.condition(&config, |this, _| {
        matches!(this.models, super::Models::Failed(_))
    })
    .await;
    cx.update(|_, cx| {
        assert!(config.read(cx).model_instance.is_none());
        assert!(matches!(
            gupi_pi_runtime::global(cx).read(cx).client(id),
            Err(pi_rpc::Error::Closed)
        ));
    });
}

#[gpui_kit::test]
async fn changing_scope_closes_the_previous_model_query(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    cx.update(gpui_tokio::init);
    cx.update(gupi_pi_runtime::init);
    let agent = tempfile::tempdir().unwrap();
    let project = tempfile::tempdir().unwrap();
    let (config, cx) = setup(cx, agent.path());
    cx.update(|window, cx| {
        config.update(cx, |this, cx| {
            this.load_models(window, cx);
            let id = this.model_instance.unwrap();
            this.set_scope(Scope::Project(project.path().to_owned()), cx);
            assert!(this.model_instance.is_none());
            assert!(this.model_task.is_none());
            assert!(matches!(this.models, super::Models::Idle));
            assert!(matches!(
                gupi_pi_runtime::global(cx).read(cx).client(id),
                Err(pi_rpc::Error::Closed)
            ));
        });
    });
    cx.run_until_parked();
    config.read_with(cx, |this, _| {
        assert!(matches!(this.models, super::Models::Idle))
    });
    cx.update(|_, cx| gupi_pi_runtime::global(cx).update(cx, |pi, cx| pi.close_all(cx)))
        .await;
}

#[gpui_kit::test]
fn invalid_project_scope_preserves_the_current_scope_and_drafts(cx: &mut TestAppContext) {
    let agent = tempfile::tempdir().unwrap();
    let (config, cx) = setup(cx, agent.path());
    config.update(cx, |this, cx| {
        this.set_values(Field::Steering, vec![Slot::Set(json!("all"))], cx);
        for path in [
            agent.path().join("missing"),
            std::path::PathBuf::from("relative"),
        ] {
            this.set_scope(Scope::Project(path), cx);
            assert_eq!(this.scope, Scope::Global);
            assert!(this.pending(Field::Steering, cx));
            assert!(this.error.is_some());
        }
    });
}

#[gpui_kit::test]
fn saving_a_deleted_project_keeps_the_draft_without_recreating_the_folder(cx: &mut TestAppContext) {
    let agent = tempfile::tempdir().unwrap();
    let project = agent.path().join("project");
    fs::create_dir(&project).unwrap();
    let (config, cx) = setup(cx, agent.path());
    config.update(cx, |this, cx| {
        this.set_scope(Scope::Project(project.clone()), cx)
    });
    cx.run_until_parked();
    config.update(cx, |this, cx| {
        this.set_values(Field::Steering, vec![Slot::Set(json!("all"))], cx)
    });
    fs::remove_dir(&project).unwrap();
    save(&config, Page::Conversation, cx);
    assert!(!project.exists());
    config.read_with(cx, |this, cx| {
        assert!(this.pending(Field::Steering, cx));
        assert!(this.error.is_some());
    });
}

#[gpui_kit::test]
fn leaving_and_reloading_during_save_wait_for_the_result(cx: &mut TestAppContext) {
    for fail in [false, true] {
        let agent = tempfile::tempdir().unwrap();
        let (config, cx) = setup(cx, agent.path());
        let left = std::rc::Rc::new(std::cell::Cell::new(false));
        cx.update(|window, cx| {
            config.update(cx, |this, cx| {
                this.set_values(Field::Steering, vec![Slot::Set(json!("all"))], cx);
                if fail {
                    fs::write(agent.path().join("settings.json"), "invalid JSON").unwrap();
                }
                this.save(Some(Page::Conversation), None, window, cx);
                assert!(this.is_saving());
                let generation = this.generation;
                this.reload(cx);
                this.discard(None, cx);
                assert_eq!(this.generation, generation);
                assert!(this.has_unsaved(cx));
            });
            let left = left.clone();
            PiConfig::confirm_leave(&config, move |_, _| left.set(true), window, cx);
            assert!(config.read(cx).leave_after_save.is_some());
        });
        assert!(!left.get());
        cx.run_until_parked();
        config.read_with(cx, |this, cx| {
            assert!(!this.is_saving());
            assert!(this.leave_after_save.is_none());
            assert_eq!(this.has_unsaved(cx), fail);
            assert_eq!(this.error.is_some(), fail);
        });
        assert_eq!(left.get(), !fail);
        if !fail {
            assert_eq!(
                read(&agent.path().join("settings.json"))["steeringMode"],
                "all"
            );
        }
    }
}

#[gpui_kit::test]
fn model_scope_round_trips_and_preserves_scope_and_conflict_rules(cx: &mut TestAppContext) {
    let agent = tempfile::tempdir().unwrap();
    let project = tempfile::tempdir().unwrap();
    let path = agent.path().join("settings.json");
    fs::write(
        &path,
        r#"{"enabledModels":["p/a"],"unknown":{"keep":true}}"#,
    )
    .unwrap();
    let (config, cx) = setup(cx, agent.path());
    append(&config, " p/*:high ", cx);
    save(&config, Page::Conversation, cx);
    assert_eq!(read(&path)["enabledModels"], json!(["p/a", " p/*:high "]));
    assert_eq!(read(&path)["unknown"], json!({"keep":true}));
    append(&config, " ", cx);
    save(&config, Page::Conversation, cx);
    assert_eq!(read(&path)["enabledModels"], json!(["p/a", " p/*:high "]));
    config.update(cx, |this, cx| this.discard(None, cx));
    config.update(cx, |this, cx| {
        this.set_scope(Scope::Project(project.path().to_owned()), cx)
    });
    cx.run_until_parked();
    remove_all(&config, cx);
    save(&config, Page::Conversation, cx);
    assert_eq!(
        read(&project.path().join(".pi/settings.json"))["enabledModels"],
        json!([])
    );
    config.update(cx, |this, cx| {
        this.set_values(Field::ModelScope, vec![Slot::Unset], cx)
    });
    save(&config, Page::Conversation, cx);
    assert!(
        read(&project.path().join(".pi/settings.json"))
            .get("enabledModels")
            .is_none()
    );
    config.update(cx, |this, cx| this.set_scope(Scope::Global, cx));
    cx.run_until_parked();
    append(&config, "p/b", cx);
    fs::write(&path, r#"{"enabledModels":["external"]}"#).unwrap();
    save(&config, Page::Conversation, cx);
    assert_eq!(read(&path)["enabledModels"], json!(["external"]));
    assert!(config.read_with(cx, |this, _| this.conflicts.contains(&Field::ModelScope)));
    config.update(cx, |this, cx| {
        this.discard(None, cx);
        this.reload(cx);
    });
    cx.run_until_parked();
    remove_all(&config, cx);
    save(&config, Page::Conversation, cx);
    assert!(read(&path).get("enabledModels").is_none());
}

#[gpui_kit::test]
fn malformed_model_scope_is_not_overwritten(cx: &mut TestAppContext) {
    let agent = tempfile::tempdir().unwrap();
    let path = agent.path().join("settings.json");
    fs::write(&path, r#"{"enabledModels":[4]}"#).unwrap();
    let (config, cx) = setup(cx, agent.path());
    append(&config, "p/a", cx);
    assert!(!config.read_with(cx, |this, cx| this.has_unsaved(cx)));
    assert_eq!(read(&path)["enabledModels"], json!([4]));
}

#[gpui_kit::test]
fn model_scope_row_actions_follow_the_row(cx: &mut TestAppContext) {
    let agent = tempfile::tempdir().unwrap();
    let path = agent.path().join("settings.json");
    fs::write(&path, r#"{"enabledModels":["p/a","p/b","p/c"]}"#).unwrap();
    let (config, cx) = setup(cx, agent.path());
    let a = config.read_with(cx, |this, cx| this.row_keys(cx)[0].clone());
    for _ in 0..2 {
        cx.update(|window, cx| {
            config.update(cx, |this, cx| this.move_pattern(&a, true, window, cx))
        });
    }
    let input =
        cx.update(|window, cx| config.update(cx, |this, cx| this.row_input(&a, "p/a", window, cx)));
    cx.update(|window, cx| {
        input.update(cx, |input, cx| {
            native_input(input, "p/x", window, cx);
        })
    });
    cx.run_until_parked();
    save(&config, Page::Conversation, cx);
    assert_eq!(read(&path)["enabledModels"], json!(["p/b", "p/c", "p/x"]));
}

#[gpui_kit::test]
fn discarded_row_paths_stay_retired(cx: &mut TestAppContext) {
    let agent = tempfile::tempdir().unwrap();
    fs::write(
        agent.path().join("settings.json"),
        r#"{"enabledModels":["p/a","p/b"]}"#,
    )
    .unwrap();
    let (config, cx) = setup(cx, agent.path());
    let before = config.read_with(cx, |this, cx| this.row_keys(cx));
    cx.update(|window, cx| {
        config.update(cx, |this, cx| {
            this.move_pattern(&before[0], true, window, cx);
            this.discard(None, cx);
        })
    });
    cx.update(|window, cx| {
        config.update(cx, |this, cx| this.remove_pattern(&before[0], window, cx))
    });
    assert_eq!(
        config.read_with(cx, |this, cx| this.model_scope_rows(cx)),
        Some(vec!["p/a".into(), "p/b".into()])
    );
}

#[gpui_kit::test]
fn page_save_reconciles_both_forms_using_the_newly_read_file(cx: &mut TestAppContext) {
    for dirty in [false, true] {
        let agent = tempfile::tempdir().unwrap();
        let path = agent.path().join("settings.json");
        fs::write(&path, r#"{"retry":{"maxRetries":1}}"#).unwrap();
        let (config, window) = setup(cx, agent.path());
        config.update(window, |this, cx| {
            this.set_values(Field::Compaction, vec![Slot::Set(json!(false))], cx);
            if dirty {
                this.set_values(Field::MaxRetries, vec![Slot::Set(json!(3))], cx);
            }
        });
        fs::write(&path, r#"{"retry":{"maxRetries":4},"unknown":true}"#).unwrap();
        save(&config, Page::Conversation, window);
        config.read_with(window, |this, cx| {
            assert_eq!(
                this.snapshot(cx).value(Field::MaxRetries),
                vec![Slot::Set(json!(if dirty { 3 } else { 4 }))]
            );
            assert_eq!(this.has_page_drafts(Page::Network, cx), dirty);
        });
        save(&config, Page::Network, window);
        assert_eq!(
            read(&path)["retry"]["maxRetries"],
            if dirty { 3 } else { 4 }
        );
        assert_eq!(read(&path)["unknown"], true);
    }
}

#[gpui_kit::test]
fn bound_invalid_input_survives_reload_and_other_page_save_and_reverts(cx: &mut TestAppContext) {
    let agent = tempfile::tempdir().unwrap();
    let path = agent.path().join("settings.json");
    fs::write(&path, r#"{"retry":{"maxRetries":1}}"#).unwrap();
    let (config, window) = setup(cx, agent.path());
    let input = window.update(|window, cx| {
        config.update(cx, |this, cx| this.input(Field::MaxRetries, window, cx))
    });
    window.update(|window, cx| {
        input.update(cx, |input, cx| {
            native_input(input, "-", window, cx);
            native_input(input, "1", window, cx);
        });
    });
    window.run_until_parked();
    assert!(
        !config.read_with(window, |this, cx| this.has_unsaved(cx)),
        "a newer native edit back to the loaded value supersedes queued invalid text"
    );
    window.update(|window, cx| {
        input.update(cx, |input, cx| {
            native_input(input, "-", window, cx);
        })
    });
    window.run_until_parked();
    config.read_with(window, |this, cx| {
        assert!(this.needs_leave_guard(cx));
        assert!(this.invalid(Field::MaxRetries, cx));
    });
    config.update(window, |this, cx| {
        this.set_values(Field::Compaction, vec![Slot::Set(json!(false))], cx)
    });
    save(&config, Page::Conversation, window);
    assert_eq!(read(&path)["compaction"]["enabled"], false);
    assert_eq!(input.read_with(window, |input, _| input.value()), "-");
    fs::write(
        &path,
        r#"{"retry":{"maxRetries":4},"compaction":{"enabled":false}}"#,
    )
    .unwrap();
    config.update(window, |this, cx| this.reload(cx));
    window.run_until_parked();
    assert_eq!(input.read_with(window, |input, _| input.value()), "-");
    save(&config, Page::Network, window);
    assert_eq!(read(&path)["retry"]["maxRetries"], 4);
    config.update(window, |this, cx| this.discard(Some(Page::Network), cx));
    window.run_until_parked();
    assert_eq!(input.read_with(window, |input, _| input.value()), "4");
    assert!(!config.read_with(window, |this, cx| this.needs_leave_guard(cx)));
}

#[gpui_kit::test]
fn inherited_rows_transfer_inputs_and_reject_old_callbacks_after_reload(cx: &mut TestAppContext) {
    let agent = tempfile::tempdir().unwrap();
    let project = tempfile::tempdir().unwrap();
    fs::write(
        agent.path().join("settings.json"),
        r#"{"enabledModels":["p/a","p/b"]}"#,
    )
    .unwrap();
    let (config, window) = setup(cx, agent.path());
    config.update(window, |this, cx| {
        this.set_scope(Scope::Project(project.path().to_owned()), cx)
    });
    window.run_until_parked();
    let key = config.read_with(window, |this, cx| this.row_keys(cx)[1].clone());
    let input = window
        .update(|window, cx| config.update(cx, |this, cx| this.row_input(&key, "p/b", window, cx)));
    // Discard can reconstruct inherited rows without advancing the file-read generation.
    // A queued callback from the old native entity must not target its replacement.
    window.update(|window, cx| {
        input.update(cx, |input, cx| {
            native_input(input, "abandoned", window, cx);
        });
        config.update(cx, |this, cx| {
            this.discard(Some(Page::Conversation), cx);
            this.row_input(&key, "p/b", window, cx);
        });
    });
    window.run_until_parked();
    let input = window
        .update(|window, cx| config.update(cx, |this, cx| this.row_input(&key, "p/b", window, cx)));
    assert!(!config.read_with(window, |this, cx| this.has_unsaved(cx)));
    window.update(|window, cx| {
        input.update(cx, |input, cx| {
            native_input(input, "p/b'", window, cx);
            // Consecutive native input before the deferred handoff must keep the newest text.
            native_input(input, "p/b''", window, cx);
        })
    });
    window.run_until_parked();
    config.read_with(window, |this, cx| {
        let new_key = &this.row_keys(cx)[1];
        assert_eq!(this.rows[new_key].input, input);
        assert_eq!(
            this.model_scope_rows(cx),
            Some(vec!["p/a".into(), "p/b''".into()])
        );
    });
    window.update(|window, cx| config.update(cx, |this, cx| this.remove_pattern(&key, window, cx)));
    assert_eq!(
        config.read_with(window, |this, cx| this.model_scope_rows(cx)),
        Some(vec!["p/a".into(), "p/b''".into()]),
        "a retired inherited button target cannot address the materialized list by index"
    );
    save(&config, Page::Conversation, window);
    assert_eq!(
        read(&project.path().join(".pi/settings.json"))["enabledModels"],
        json!(["p/a", "p/b''"])
    );
    config.update(window, |this, cx| {
        this.set_values(Field::ModelScope, vec![Slot::Unset], cx)
    });
    window.run_until_parked();
    let key = config.read_with(window, |this, cx| this.row_keys(cx)[1].clone());
    let input = window
        .update(|window, cx| config.update(cx, |this, cx| this.row_input(&key, "p/b", window, cx)));
    window.update(|window, cx| {
        input.update(cx, |input, cx| {
            native_input(input, "stale", window, cx);
        });
        config.update(cx, |this, cx| this.reload(cx));
    });
    window.run_until_parked();
    assert_eq!(
        config.read_with(window, |this, cx| this
            .snapshot(cx)
            .value(Field::ModelScope)),
        vec![Slot::Unset]
    );
}

#[gpui_kit::test]
fn correcting_a_bound_number_restores_its_baseline_slot(cx: &mut TestAppContext) {
    for (project_scope, malformed) in [(false, false), (true, false), (false, true)] {
        let agent = tempfile::tempdir().unwrap();
        let project = tempfile::tempdir().unwrap();
        let path = agent.path().join("settings.json");
        let text = if malformed { "bad" } else { "16384" };
        let original = if malformed {
            json!({"compaction":{"reserveTokens":"bad"},"unknown":true})
        } else if project_scope {
            json!({"compaction":{"reserveTokens":16384},"unknown":true})
        } else {
            json!({"unknown":true})
        };
        fs::write(&path, original.to_string()).unwrap();
        let (config, visual) = setup(cx, agent.path());
        if project_scope {
            config.update(visual, |this, cx| {
                this.set_scope(Scope::Project(project.path().to_owned()), cx)
            });
            visual.run_until_parked();
        }
        let baseline = config.read_with(visual, |this, cx| {
            this.baseline(cx).value(Field::ReserveTokens)
        });
        input_text(&config, Field::ReserveTokens, &format!("{text}x"), visual);
        assert!(config.read_with(visual, |this, cx| this.invalid(Field::ReserveTokens, cx)));
        // This correction occurs AFTER the invalid edit has drained.
        input_text(&config, Field::ReserveTokens, text, visual);
        config.read_with(visual, |this, cx| {
            assert_eq!(this.snapshot(cx).value(Field::ReserveTokens), baseline);
            assert!(!this.has_unsaved(cx));
        });
        save(&config, Page::Conversation, visual);
        assert_eq!(read(&path), original);
        if project_scope {
            assert!(
                !project.path().join(".pi/settings.json").exists(),
                "correcting inherited text must not create a settings file"
            );
        }
    }
}

#[gpui_kit::test]
fn reloading_an_unchanged_conversation_keeps_local_input_entities(cx: &mut TestAppContext) {
    let agent = tempfile::tempdir().unwrap();
    fs::write(
        agent.path().join("settings.json"),
        r#"{"enabledModels":["p/a","p/b"]}"#,
    )
    .unwrap();
    let (config, visual) = setup(cx, agent.path());
    let key = config.read_with(visual, |this, cx| this.row_keys(cx)[0].clone());
    let input = visual
        .update(|window, cx| config.update(cx, |this, cx| this.row_input(&key, "p/a", window, cx)));
    config.update(visual, |this, cx| this.reload(cx));
    visual.run_until_parked();
    config.read_with(visual, |this, cx| {
        assert_eq!(this.row_keys(cx)[0], key);
        assert_eq!(this.rows[&key].input, input);
        assert!(!this.has_unsaved(cx));
    });
}

#[gpui_kit::test]
fn tools_save_preserves_invalid_conversation_and_network_drafts(cx: &mut TestAppContext) {
    let agent = tempfile::tempdir().unwrap();
    let path = agent.path().join("settings.json");
    fs::write(
        &path,
        r#"{"httpIdleTimeoutMs":"DISABLED","unknown":{"keep":true}}"#,
    )
    .unwrap();
    let (config, window) = setup(cx, agent.path());
    input_text(&config, Field::ReserveTokens, "-", window);
    input_text(&config, Field::MaxRetries, "bad", window);
    config.update(window, |this, cx| {
        this.set_values(
            Field::ShellPrefix,
            vec![Slot::Set(json!(" export TEST=1; "))],
            cx,
        );
    });
    save(&config, Page::Tools, window);
    let disk = read(&path);
    assert_eq!(disk["shellCommandPrefix"], " export TEST=1; ");
    assert_eq!(disk["httpIdleTimeoutMs"], "DISABLED");
    assert_eq!(disk["unknown"]["keep"], true);
    config.read_with(window, |this, cx| {
        assert!(this.invalid(Field::ReserveTokens, cx));
        assert!(this.invalid(Field::MaxRetries, cx));
        assert!(!this.has_page_drafts(Page::Tools, cx));
        assert!(this.needs_leave_guard(cx));
    });
}

#[gpui_kit::test]
fn tool_last_row_and_argv_use_distinct_empty_rules(cx: &mut TestAppContext) {
    let agent = tempfile::tempdir().unwrap();
    let path = agent.path().join("settings.json");
    fs::write(
        &path,
        r#"{"defaultTools":["read"],"npmCommand":["npm",""," run "]}"#,
    )
    .unwrap();
    let (config, window) = setup(cx, agent.path());
    window.update(|window, cx| {
        config.update(cx, |this, cx| {
            let path = this
                .list_paths(Field::DefaultTools, cx)
                .unwrap()
                .try_items(&this.tools, cx)
                .unwrap()
                .remove(0);
            this.change_list(
                Field::DefaultTools,
                &model_scope::RowKey::Local(path.key()),
                0,
                window,
                cx,
            );
        })
    });
    save(&config, Page::Tools, window);
    assert_eq!(read(&path)["defaultTools"], json!([]));
    assert_eq!(read(&path)["npmCommand"], json!(["npm", "", " run "]));
    config.update(window, |this, cx| {
        this.set_values(Field::DefaultTools, vec![Slot::Unset], cx)
    });
    save(&config, Page::Tools, window);
    assert!(read(&path).get("defaultTools").is_none());
    window.update(|window, cx| {
        config.update(cx, |this, cx| {
            this.set_values(Field::NpmCommand, vec![Slot::Set(json!(["npm"]))], cx);
            let input = this.input(Field::NpmCommand, window, cx);
            input.update(cx, |input, cx| {
                native_input(input, "", window, cx);
            });
        })
    });
    window.run_until_parked();
    save(&config, Page::Tools, window);
    assert!(read(&path).get("npmCommand").is_none());
}

#[gpui_kit::test]
fn model_tokens_inherit_per_leaf_and_report_exact_conflicts(cx: &mut TestAppContext) {
    let agent = tempfile::tempdir().unwrap();
    let project = tempfile::tempdir().unwrap();
    fs::write(
        agent.path().join("settings.json"),
        r#"{"compaction":{"modelOverrides":{"p/m":{"reserveTokens":100,"keepRecentTokens":200}}}}"#,
    )
    .unwrap();
    fs::create_dir(project.path().join(".pi")).unwrap();
    let path = project.path().join(".pi/settings.json");
    fs::write(&path,r#"{"compaction":{"modelOverrides":{"p/m":{"reserveTokens":300,"custom":true}}},"unknown":7}"#).unwrap();
    let (config, window) = setup(cx, agent.path());
    config.update(window, |this, cx| {
        this.set_scope(Scope::Project(project.path().to_owned()), cx)
    });
    window.run_until_parked();
    config.read_with(window, |this, cx| {
        assert_eq!(
            this.token_value("p/m", false, cx),
            ("300".into(), fields::Source::Project)
        );
        assert_eq!(
            this.token_value("p/m", true, cx),
            ("200".into(), fields::Source::Global)
        );
    });
    config.update(window, |this, cx| {
        this.set_token("p/m", false, Slot::Set(400), cx)
    });
    save(&config, Page::Conversation, window);
    assert_eq!(
        read(&path)["compaction"]["modelOverrides"]["p/m"],
        json!({"reserveTokens":400,"custom":true})
    );
    config.update(window, |this, cx| {
        this.set_token("p/m", false, Slot::Set(500), cx)
    });
    fs::write(&path,r#"{"compaction":{"modelOverrides":{"p/m":{"reserveTokens":450,"custom":true}}},"unknown":7}"#).unwrap();
    save(&config, Page::Conversation, window);
    config.read_with(window, |this, cx| {
        assert!(this.conflict_leaves.contains(&vec![
            "compaction".into(),
            "modelOverrides".into(),
            "p/m".into(),
            "reserveTokens".into()
        ]));
        assert!(this.conflicts.contains(&Field::ModelOverrides));
        assert_eq!(this.token_value("p/m", false, cx).0, "500");
    });
    config.update(window, |this, cx| this.reload(cx));
    window.run_until_parked();
    config.update(window, |this, cx| {
        this.remove_map_row(Field::ModelOverrides, "p/m", cx)
    });
    save(&config, Page::Conversation, window);
    config.read_with(window, |this, cx| {
        assert_eq!(
            this.token_value("p/m", false, cx),
            ("100".into(), fields::Source::Global)
        )
    });
    assert_eq!(
        read(&path)["compaction"]["modelOverrides"]["p/m"],
        json!({"custom":true})
    );
    assert_eq!(read(&path)["unknown"], 7);
}

#[gpui_kit::test]
fn inherited_model_input_keeps_invalid_text_across_other_page_save(cx: &mut TestAppContext) {
    let agent = tempfile::tempdir().unwrap();
    let project = tempfile::tempdir().unwrap();
    fs::write(
        agent.path().join("settings.json"),
        r#"{"compaction":{"modelOverrides":{"p/m":{"reserveTokens":100,"keepRecentTokens":200}}}}"#,
    )
    .unwrap();
    let (config, window) = setup(cx, agent.path());
    config.update(window, |this, cx| {
        this.set_scope(Scope::Project(project.path().to_owned()), cx)
    });
    window.run_until_parked();
    let input = window.update(|window, cx| {
        config.update(cx, |this, cx| this.token_input("p/m", false, window, cx))
    });
    window.update(|window, cx| {
        input.update(cx, |input, cx| {
            native_input(input, "-", window, cx);
        })
    });
    window.run_until_parked();
    config.read_with(window, |this, cx| {
        assert!(this.invalid(Field::ModelOverrides, cx))
    });
    config.update(window, |this, cx| {
        this.set_values(Field::Telemetry, vec![Slot::Set(json!(false))], cx)
    });
    save(&config, Page::Tools, window);
    config.read_with(window, |this, cx| {
        assert_eq!(this.token_slot("p/m", false, cx), Slot::Unset);
        assert!(this.invalid(Field::ModelOverrides, cx));
        assert_eq!(this.token_value("p/m", true, cx).0, "200");
    });
    assert_eq!(
        input.read_with(window, |input, _| input.value().to_string()),
        "-"
    );
}

#[gpui_kit::test]
fn model_map_picker_rejects_duplicate_keys_and_keeps_unavailable_records(cx: &mut TestAppContext) {
    let agent = tempfile::tempdir().unwrap();
    let path = agent.path().join("settings.json");
    fs::write(
        &path,
        r#"{"modelThinkingLevels":{"missing/model":false},"unknown":true}"#,
    )
    .unwrap();
    let (config, window) = setup(cx, agent.path());
    for field in [Field::ModelThinking, Field::ModelOverrides] {
        let picker = config.read_with(window, |this, _| this.map_pickers[&field].clone());
        for _ in 0..2 {
            picker.update(window, |_, cx| {
                cx.emit(gpui_kit::component::select::SelectEvent::<
                    super::ModelChoices,
                >::Confirm(Some(("p".into(), "new".into()))))
            });
            window.run_until_parked();
        }
        config.read_with(window, |this, cx| {
            let raw = this.snapshot(cx).value(field)[0].raw().unwrap();
            let map = raw.as_object().unwrap();
            assert_eq!(map.keys().filter(|key| key.as_str() == "p/new").count(), 1);
        });
        config.update(window, |this, cx| this.remove_map_row(field, "p/new", cx));
    }
    config.update(window, |this, cx| {
        this.set_values(Field::CacheWarming, vec![Slot::Set(json!("off"))], cx)
    });
    save(&config, Page::Conversation, window);
    assert_eq!(read(&path)["modelThinkingLevels"]["missing/model"], false);
    assert!(read(&path).get("compaction").is_none());
    assert_eq!(read(&path)["unknown"], true);
}

#[gpui_kit::test]
fn default_model_search_confirms_the_original_qualified_key(cx: &mut TestAppContext) {
    use gpui_kit::test::TestWindowExt as _;

    struct DefaultModelHost(Entity<PiConfig>);
    impl Render for DefaultModelHost {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            self.0.update(cx, |config, cx| {
                let values = config.resolved(Field::Model, cx).values;
                config.render_model(&values, false, window, cx)
            })
        }
    }

    let agent = tempfile::tempdir().unwrap();
    fs::write(
        agent.path().join("settings.json"),
        r#"{"defaultProvider":"llama.cpp","defaultModel":"hf/cache-id"}"#,
    )
    .unwrap();
    let models: Vec<pi_rpc::protocol::Model> = serde_json::from_value(json!([
        {"provider":"llama.cpp","id":"preset","name":"Same","label":"local preset","rank":0},
        {"provider":"llama.cpp","id":"hf/cache-id","name":"Same","label":"hf cache","rank":1},
        {"provider":"llama.cpp","id":"preset-fast","name":"Same","label":"local preset","rank":-2},
        {"provider":"elsewhere","id":"hf/cache-id","name":"Same","label":"remote","rank":-3}
    ]))
    .unwrap();
    let (config, window) = setup(cx, agent.path());
    window.update(|window, cx| {
        config.update(cx, |config, cx| {
            let items = models.iter().map(super::ModelItem::from).collect();
            config.model_picker.update(cx, |picker, cx| {
                picker.set_items(super::ModelChoices::new(items), window, cx);
            });
            config.models = super::Models::Ready(models);
        });
        window.replace_root(cx, |_, _| DefaultModelHost(config.clone()));
        window.render_frame(cx);
        window.within("pi-default-model").click("input", cx);
    });
    window.simulate_input("local preset");
    window
        .executor()
        .advance_clock(std::time::Duration::from_millis(300));
    window.run_until_parked();
    window.simulate_keystrokes("escape");
    assert_eq!(
        config.read_with(window, |config, cx| config
            .resolved(Field::Model, cx)
            .values),
        [Some(json!("llama.cpp")), Some(json!("hf/cache-id"))],
    );
    window.update(|window, cx| window.within("pi-default-model").click("input", cx));
    window.simulate_input("llama.cpp/preset");
    window
        .executor()
        .advance_clock(std::time::Duration::from_millis(300));
    window.run_until_parked();
    window.simulate_keystrokes("enter");
    window.run_until_parked();
    assert_eq!(
        config.read_with(window, |config, cx| config
            .resolved(Field::Model, cx)
            .values),
        [Some(json!("llama.cpp")), Some(json!("preset"))],
    );
}

#[gpui_kit::test]
fn saving_model_maps_keeps_disk_order_and_clears_dirty(cx: &mut TestAppContext) {
    let agent = tempfile::tempdir().unwrap();
    let path = agent.path().join("settings.json");
    fs::write(&path, r#"{"modelThinkingLevels":{"z/model":"high","a/model":"low"},"compaction":{"modelOverrides":{"z/model":{"reserveTokens":100},"a/model":{"keepRecentTokens":200}}}}"#).unwrap();
    let (config, window) = setup(cx, agent.path());
    config.update(window, |this, cx| {
        this.set_values(Field::ModelThinking, vec![Slot::Set(json!({"z/model":"medium","a/model":"low","b/model":"off"}))], cx);
        this.set_values(Field::ModelOverrides, vec![Slot::Set(json!({"z/model":{"reserveTokens":300},"a/model":{"keepRecentTokens":200},"b/model":{"reserveTokens":50}}))], cx);
    });
    save(&config, Page::Conversation, window);
    config.read_with(window, |this, cx| {
        assert!(!this.has_unsaved(cx));
        assert!(!this.needs_leave_guard(cx));
        assert!(this.snapshot(cx) == this.baseline(cx));
    });
    assert_eq!(read(&path)["modelThinkingLevels"]["b/model"], "off");
}

#[gpui_kit::test]
fn compact_tools_append_remove_and_npm_invalid_input(cx: &mut TestAppContext) {
    let agent = tempfile::tempdir().unwrap();
    let path = agent.path().join("settings.json");
    fs::write(
        &path,
        r#"{"defaultTools":["read","bash"],"npmCommand":["npm",""," run "]}"#,
    )
    .unwrap();
    let (config, visual) = setup(cx, agent.path());
    visual.update(|window, cx| {
        config.update(cx, |this, cx| {
            this.append_list(Field::DefaultTools, "+custom".into(), window, cx);
            let paths = this
                .list_paths(Field::DefaultTools, cx)
                .unwrap()
                .try_items(&this.tools, cx)
                .unwrap();
            this.change_list(
                Field::DefaultTools,
                &model_scope::RowKey::Local(paths[1].key()),
                0,
                window,
                cx,
            );
            let input = this.input(Field::NpmCommand, window, cx);
            input.update(cx, |input, cx| {
                native_input(input, "npm 'unfinished", window, cx);
            });
        })
    });
    visual.run_until_parked();
    config.read_with(visual, |this, cx| {
        assert_eq!(
            this.snapshot(cx).value(Field::DefaultTools),
            vec![Slot::Set(json!(["read", "+custom"]))]
        );
        assert!(this.invalid(Field::NpmCommand, cx));
        assert!(this.has_page_drafts(Page::Tools, cx));
    });
    let input = visual.update(|window, cx| {
        config.update(cx, |this, cx| this.input(Field::NpmCommand, window, cx))
    });
    visual.update(|window, cx| {
        input.update(cx, |input, cx| {
            native_input(input, "npm '' ' run '", window, cx);
        })
    });
    visual.run_until_parked();
    save(&config, Page::Tools, visual);
    assert_eq!(read(&path)["npmCommand"], json!(["npm", "", " run "]));
    assert_eq!(read(&path)["defaultTools"], json!(["read", "+custom"]));
}

#[gpui_kit::test]
fn grouped_budget_inputs_reconcile_independently(cx: &mut TestAppContext) {
    let agent = tempfile::tempdir().unwrap();
    let path = agent.path().join("settings.json");
    fs::write(
        &path,
        r#"{"thinkingBudgets":{"minimal":1,"low":2,"medium":3,"high":4}}"#,
    )
    .unwrap();
    let (config, visual) = setup(cx, agent.path());
    visual.update(|window, cx| {
        config.update(cx, |this, cx| {
            for (field, text) in [(Field::BudgetMinimal, "10"), (Field::BudgetHigh, "40")] {
                let input = this.input(field, window, cx);
                input.update(cx, |input, cx| {
                    native_input(input, text, window, cx);
                });
            }
            this.set_values(Field::Transport, vec![Slot::Set(json!("sse"))], cx);
        })
    });
    visual.run_until_parked();
    fs::write(
        &path,
        r#"{"thinkingBudgets":{"minimal":1,"low":25,"medium":3,"high":4}}"#,
    )
    .unwrap();
    save(&config, Page::Network, visual);
    config.read_with(visual, |this, cx| {
        assert_eq!(
            this.snapshot(cx).value(Field::BudgetMinimal),
            vec![Slot::Set(json!(10))]
        );
        assert_eq!(
            this.snapshot(cx).value(Field::BudgetLow),
            vec![Slot::Set(json!(25))]
        );
        assert_eq!(
            this.snapshot(cx).value(Field::BudgetHigh),
            vec![Slot::Set(json!(40))]
        );
    });
    save(&config, Page::Conversation, visual);
    assert_eq!(
        read(&path)["thinkingBudgets"],
        json!({"minimal":10,"low":25,"medium":3,"high":40})
    );
}

#[gpui_kit::test]
fn resource_arrays_are_raw_ordered_and_scope_local(cx: &mut TestAppContext) {
    let agent = tempfile::tempdir().unwrap();
    let project = tempfile::tempdir().unwrap();
    fs::write(agent.path().join("settings.json"), json!({"extensions":["global"],"skills":["global"],"prompts":["global"],"themes":["global"]}).to_string()).unwrap();
    let (config, visual) = setup(cx, agent.path());
    config.update(visual, |this, cx| {
        this.set_scope(Scope::Project(project.path().to_owned()), cx)
    });
    visual.run_until_parked();
    config.update(visual, |this, cx| {
        for field in Field::RESOURCE_PATHS {
            assert_eq!(this.snapshot(cx).value(field), vec![Slot::Unset]);
            assert_eq!(this.resolved(field, cx).values, vec![None]);
            for text in ["", "same", "same", "!*.ts", "+a", "-a", "-builtin:mcp"] {
                this.append_resource_path(field, text.into(), cx);
            }
        }
    });
    save(&config, Page::Tools, visual);
    let file = project.path().join(".pi/settings.json");
    let saved = read(&file);
    for key in ["extensions", "skills", "prompts", "themes"] {
        assert_eq!(
            saved[key],
            json!(["", "same", "same", "!*.ts", "+a", "-a", "-builtin:mcp"])
        );
    }
    config.update(visual, |this, cx| {
        for field in Field::RESOURCE_PATHS {
            this.set_values(field, vec![Slot::Set(json!([]))], cx);
        }
    });
    save(&config, Page::Tools, visual);
    for key in ["extensions", "skills", "prompts", "themes"] {
        assert_eq!(read(&file)[key], json!([]));
    }
    config.update(visual, |this, cx| {
        for field in Field::RESOURCE_PATHS {
            this.set_values(field, vec![Slot::Unset], cx);
        }
    });
    save(&config, Page::Tools, visual);
    assert_eq!(read(&file), json!({}));
    assert_eq!(
        read(&agent.path().join("settings.json"))["extensions"],
        json!(["global"])
    );
}

#[gpui_kit::test]
fn switch_reread_preserves_dirty_array_conflict_but_updates_clean_arrays(cx: &mut TestAppContext) {
    for project_scope in [false, true] {
        let agent = tempfile::tempdir().unwrap();
        let project = tempfile::tempdir().unwrap();
        let root = if project_scope {
            project.path().join(".pi")
        } else {
            agent.path().to_owned()
        };
        fs::create_dir_all(root.join("prompts")).unwrap();
        fs::write(root.join("prompts/a.md"), "a").unwrap();
        fs::create_dir_all(root.join("extensions")).unwrap();
        fs::write(root.join("extensions/a.ts"), "export default () => {};").unwrap();
        fs::write(
            root.join("settings.json"),
            json!({"extensions":["old"],"unknown":true}).to_string(),
        )
        .unwrap();
        let (config, visual) = setup(cx, agent.path());
        if project_scope {
            config.update(visual, |this, cx| {
                this.set_scope(Scope::Project(project.path().to_owned()), cx)
            });
            visual.run_until_parked();
        }
        config.update(visual, |this, cx| {
            this.append_resource_path(Field::Prompts, "draft".into(), cx)
        });
        // Real switch write, then the refresh used by ResourcesView.
        let resource = gupi_resources::pi_resources::Resource::new(
            gupi_resources::pi_resources::Kind::Prompt,
            root.join("prompts/a.md"),
            root.clone(),
            "a".into(),
        );
        let extension = gupi_resources::pi_resources::Resource::new(
            gupi_resources::pi_resources::Kind::Extension,
            root.join("extensions/a.ts"),
            root.clone(),
            "a".into(),
        );
        for resource in [resource, extension] {
            if project_scope {
                gupi_resources::pi_resources::set_project_enabled(project.path(), &resource, false)
                    .unwrap();
            } else {
                gupi_resources::pi_resources::set_enabled(&root, &resource, false).unwrap();
            }
        }
        config.update(visual, |this, cx| this.refresh_resource_paths(cx));
        visual.run_until_parked();
        config.read_with(visual, |this, cx| {
            assert_eq!(
                this.snapshot(cx).value(Field::Extensions),
                vec![Slot::Set(json!(["old", "-extensions/a.ts"]))]
            );
            assert_eq!(this.baseline(cx).value(Field::Prompts), vec![Slot::Unset]);
        });
        // An unrelated page save must not adopt the new resource base either.
        config.update(visual, |this, cx| {
            this.set_values(Field::MaxRetries, vec![Slot::Set(json!(4))], cx)
        });
        save(&config, Page::Network, visual);
        save(&config, Page::Tools, visual);
        config.read_with(visual, |this, _| {
            assert!(this.conflicts.contains(&Field::Prompts))
        });
        assert_eq!(
            read(&root.join("settings.json"))["prompts"],
            json!(["-prompts/a.md"])
        );
        assert_eq!(read(&root.join("settings.json"))["unknown"], true);
    }
}

impl PiConfig {
    pub(in crate::features::settings) fn append_prompt_path_for_test(
        &mut self,
        text: String,
        cx: &mut Context<Self>,
    ) {
        self.append_resource_path(Field::Prompts, text, cx);
    }
}

// Prevent a late successful write from cleaning or discarding input entered after prepare.
#[gpui_kit::test]
fn late_save_keeps_newer_native_edit_and_requires_explicit_page_discard(cx: &mut TestAppContext) {
    let agent = tempfile::tempdir().unwrap();
    let path = agent.path().join("settings.json");
    fs::write(
        &path,
        r#"{"compaction":{"reserveTokens":100},"unknown":true}"#,
    )
    .unwrap();
    let (config, visual) = setup(cx, agent.path());
    input_text(&config, Field::ReserveTokens, "200", visual);
    let left = std::rc::Rc::new(std::cell::Cell::new(false));
    visual.update(|window, cx| {
        let input = config.update(cx, |this, cx| this.input(Field::ReserveTokens, window, cx));
        let left = left.clone();
        config.update(cx, |this, cx| {
            this.save(
                Some(Page::Conversation),
                Some(Box::new(move |_, _| left.set(true))),
                window,
                cx,
            )
        });
        // Commit at the native entry while the save result is still outstanding.
        input.update(cx, |input, cx| {
            native_input(input, "100", window, cx);
        });
    });
    visual.run_until_parked();
    assert_eq!(read(&path)["compaction"]["reserveTokens"], 200);
    config.read_with(visual, |this, cx| {
        assert_eq!(
            this.snapshot(cx).value(Field::ReserveTokens),
            vec![Slot::Set(json!(100))]
        );
        assert!(this.saved_receipt.is_some());
        assert!(
            this.needs_leave_guard(cx),
            "a revert to the old baseline still differs from the completed disk write"
        );
        assert!(this.has_page_drafts(Page::Conversation, cx));
    });
    assert!(
        !left.get(),
        "a rejected save installation cannot leave the settings session"
    );
    save(&config, Page::Conversation, visual);
    assert_eq!(read(&path)["compaction"]["reserveTokens"], 200);
    config.update(visual, |this, cx| {
        this.discard(Some(Page::Conversation), cx)
    });
    visual.run_until_parked();
    config.read_with(visual, |this, cx| {
        assert!(this.saved_receipt.is_none());
        assert_eq!(
            this.snapshot(cx).value(Field::ReserveTokens),
            vec![Slot::Set(json!(200))]
        );
        assert!(!this.needs_leave_guard(cx));
    });
}

// Prevent an external refresh or subsequent edit from silently acknowledging a conflict.
#[gpui_kit::test]
fn preserving_reload_keeps_local_conflict_visible_until_explicit_save(cx: &mut TestAppContext) {
    let agent = tempfile::tempdir().unwrap();
    let path = agent.path().join("settings.json");
    fs::write(&path, r#"{"retry":{"maxRetries":1,"baseDelayMs":2}}"#).unwrap();
    let (config, visual) = setup(cx, agent.path());
    input_text(&config, Field::MaxRetries, "3", visual);
    fs::write(&path, r#"{"retry":{"maxRetries":4,"baseDelayMs":6}}"#).unwrap();
    config.update(visual, |this, cx| this.reload(cx));
    visual.run_until_parked();
    config.read_with(visual, |this, cx| {
        assert!(this.refresh_conflicts.contains(&Field::MaxRetries));
        assert!(
            this.conflicts.is_empty(),
            "a refresh conflict is separate from a failed disk write"
        );
        assert_eq!(
            this.snapshot(cx).value(Field::MaxRetries),
            vec![Slot::Set(json!(3))]
        );
        assert_eq!(
            this.snapshot(cx).value(Field::BaseDelay),
            vec![Slot::Set(json!(6))]
        );
    });
    input_text(&config, Field::MaxRetries, "5", visual);
    config.update(visual, |this, cx| this.reload(cx));
    visual.run_until_parked();
    assert!(config.read_with(visual, |this, _| {
        this.refresh_conflicts.contains(&Field::MaxRetries)
    }));
    save(&config, Page::Network, visual);
    assert_eq!(read(&path)["retry"]["maxRetries"], 5);
    assert!(config.read_with(visual, |this, _| this.refresh_conflicts.is_empty()));
}

// A mounted token must continue inheriting when the general value is edited
// before the user types that same effective value into the token input.
#[gpui_kit::test]
fn mounted_tokens_follow_unsaved_general_values_without_pinning_overrides(cx: &mut TestAppContext) {
    let agent = tempfile::tempdir().unwrap();
    let path = agent.path().join("settings.json");
    fs::write(
        &path,
        json!({"compaction":{"reserveTokens":100,"keepRecentTokens":100,"modelOverrides":{"p/m":{}}}}).to_string(),
    )
    .unwrap();
    let (config, visual) = setup(cx, agent.path());
    let inputs = visual.update(|window, cx| {
        [false, true]
            .map(|keep| config.update(cx, |this, cx| this.token_input("p/m", keep, window, cx)))
    });
    for (field, input) in [Field::ReserveTokens, Field::KeepRecentTokens]
        .into_iter()
        .zip(inputs)
    {
        input_text(&config, field, "200", visual);
        assert_eq!(input.read_with(visual, |input, _| input.value()), "200");
        visual.update(|window, cx| {
            input.update(cx, |input, cx| {
                native_input(input, "200", window, cx);
            });
        });
        visual.run_until_parked();
    }
    save(&config, Page::Conversation, visual);
    assert_eq!(
        read(&path),
        json!({"compaction":{"reserveTokens":200,"keepRecentTokens":200,"modelOverrides":{"p/m":{}}}})
    );
    config.read_with(visual, |this, cx| assert!(!this.has_unsaved(cx)));
}

// Product guarantee: editing inherited tokens from separate rows in one native batch
// must preserve both overrides and the untouched inherited leaves, without materializing them.
#[gpui_kit::test]
fn inherited_token_editors_save_two_keys_without_pinning_other_inherited_leaves(
    cx: &mut TestAppContext,
) {
    let agent = tempfile::tempdir().unwrap();
    let project = tempfile::tempdir().unwrap();
    fs::write(agent.path().join("settings.json"),r#"{"compaction":{"modelOverrides":{"p/a":{"reserveTokens":100,"keepRecentTokens":200},"p/b":{"reserveTokens":300,"keepRecentTokens":400}}}}"#).unwrap();
    let (config, visual) = setup(cx, agent.path());
    config.update(visual, |this, cx| {
        this.set_scope(Scope::Project(project.path().to_owned()), cx)
    });
    visual.run_until_parked();
    visual.update(|window, cx| {
        let a = config.update(cx, |this, cx| this.token_input("p/a", false, window, cx));
        let b = config.update(cx, |this, cx| this.token_input("p/b", true, window, cx));
        for (input, text) in [(a, "150"), (b, "450")] {
            input.update(cx, |input, cx| {
                native_input(input, text, window, cx);
            });
        }
    });
    visual.run_until_parked();
    save(&config, Page::Conversation, visual);
    let path = project.path().join(".pi/settings.json");
    assert_eq!(
        read(&path),
        json!({"compaction":{"modelOverrides":{"p/a":{"reserveTokens":150},"p/b":{"keepRecentTokens":450}}}})
    );
    config.read_with(visual, |this, cx| assert!(!this.has_unsaved(cx)));
}

// Exercise the actual reload hook: preserve conflicting local map leaves while
// adopting independent remote keys/leaves and retaining unreadable/unknown values.
#[gpui_kit::test]
fn map_reload_merges_domain_keys_and_independent_token_leaves(cx: &mut TestAppContext) {
    let agent = tempfile::tempdir().unwrap();
    let path = agent.path().join("settings.json");
    fs::write(&path,json!({"compaction":{"modelOverrides":{"p/m":{"reserveTokens":100,"keepRecentTokens":200,"unknown":true}}},"modelThinkingLevels":{"p/m":"high","missing/model":false}}).to_string()).unwrap();
    let (config, visual) = setup(cx, agent.path());
    visual.update(|window, cx| {
        let input = config.update(cx, |this, cx| this.token_input("p/m", false, window, cx));
        input.update(cx, |input, cx| {
            native_input(input, "300", window, cx);
        });
    });
    visual.run_until_parked();
    config.update(visual, |this, cx| {
        this.set_values(
            Field::ModelThinking,
            vec![Slot::Set(json!({"p/m":"low","missing/model":false}))],
            cx,
        )
    });
    fs::write(&path,json!({"compaction":{"modelOverrides":{"p/m":{"reserveTokens":150,"keepRecentTokens":250,"unknown":true},"p/new":{"reserveTokens":50}}},"modelThinkingLevels":{"p/m":"medium","missing/model":false,"p/new":"off"}}).to_string()).unwrap();
    config.update(visual, |this, cx| this.reload(cx));
    visual.run_until_parked();
    config.read_with(visual,|this,cx| {
        assert_eq!(this.snapshot(cx).value(Field::ModelOverrides),vec![Slot::Set(json!({"p/m":{"reserveTokens":300,"keepRecentTokens":250,"unknown":true},"p/new":{"reserveTokens":50}}))]);
        assert_eq!(this.snapshot(cx).value(Field::ModelThinking),vec![Slot::Set(json!({"p/m":"low","missing/model":false,"p/new":"off"}))]);
        assert!(this.refresh_conflicts.contains(&Field::ModelOverrides));
        assert!(this.refresh_conflicts.contains(&Field::ModelThinking));
    });
    save(&config, Page::Conversation, visual);
    assert_eq!(
        read(&path)["compaction"]["modelOverrides"]["p/m"],
        json!({"reserveTokens":300,"keepRecentTokens":250,"unknown":true})
    );
    config.read_with(visual, |this, cx| assert!(!this.has_unsaved(cx)));
}

// Restoring one business leaf must clear its accepted/unmounted draft without
// clearing another editor at the same map root or losing its source issue.
#[gpui_kit::test]
fn token_restore_and_row_delete_discard_only_the_named_editors(cx: &mut TestAppContext) {
    let agent = tempfile::tempdir().unwrap();
    let path = agent.path().join("settings.json");
    fs::write(&path,r#"{"compaction":{"modelOverrides":{"p/a":{"reserveTokens":100},"p/b":{"reserveTokens":200}}}}"#).unwrap();
    let (config, visual) = setup(cx, agent.path());
    let (a, b) = visual.update(|window, cx| {
        let a = config.update(cx, |this, cx| this.token_input("p/a", false, window, cx));
        let b = config.update(cx, |this, cx| this.token_input("p/b", false, window, cx));
        for input in [&a, &b] {
            input.update(cx, |input, cx| {
                native_input(input, "-", window, cx);
            });
        }
        (a, b)
    });
    visual.run_until_parked();
    config.update(visual, |this, cx| {
        assert!(this.token_status("p/a", false, cx).has_draft());
        let other = this.token_status("p/b", false, cx);
        assert!(other.has_draft());
        assert_eq!(other.issues().len(), 1);
        assert!(!this.token_status("p/b", true, cx).has_draft());
        this.map_inputs
            .remove(&super::map_controls::MapInputKey("p/a".into(), false));
        assert!(
            this.token_status("p/a", false, cx).has_draft(),
            "Form owns an unmounted editor's draft"
        );
        this.set_token("p/a", false, Slot::Unset, cx);
    });
    visual.run_until_parked();
    config.read_with(visual, |this, cx| {
        assert!(!this.token_status("p/a", false, cx).has_draft());
        assert!(this.token_status("p/b", false, cx).has_draft());
        assert_eq!(this.token_status("p/b", false, cx).issues().len(), 1);
    });
    assert_eq!(b.read_with(visual, |input, _| input.value()), "-");
    save(&config, Page::Conversation, visual);
    assert_eq!(
        read(&path)["compaction"]["modelOverrides"]["p/a"]["reserveTokens"],
        100
    );
    config.update(visual, |this, cx| {
        this.remove_map_row(Field::ModelOverrides, "p/b", cx)
    });
    visual.run_until_parked();
    save(&config, Page::Conversation, visual);
    config.read_with(visual, |this, cx| assert!(!this.has_unsaved(cx)));
    assert!(
        read(&path)["compaction"]["modelOverrides"]["p/a"]
            .get("reserveTokens")
            .is_none()
    );
    assert!(
        read(&path)["compaction"]["modelOverrides"]["p/b"]
            .get("reserveTokens")
            .is_none()
    );
    drop(a);
}

// A leaf restore must cancel its not-yet-admitted input while letting the
// neighboring key's native input proceed through the production adapter.
#[gpui_kit::test]
fn token_restore_cancels_its_pending_input_without_cancelling_another_key(cx: &mut TestAppContext) {
    let agent = tempfile::tempdir().unwrap();
    fs::write(agent.path().join("settings.json"),r#"{"compaction":{"modelOverrides":{"p/a":{"reserveTokens":100},"p/b":{"reserveTokens":200}}}}"#).unwrap();
    let (config, visual) = setup(cx, agent.path());
    visual.update(|window, cx| {
        let a = config.update(cx, |this, cx| this.token_input("p/a", false, window, cx));
        let b = config.update(cx, |this, cx| this.token_input("p/b", false, window, cx));
        for (input, text) in [(a, "999"), (b, "333")] {
            input.update(cx, |input, cx| {
                native_input(input, text, window, cx);
            });
        }
        // InputEditsEvent delivery reserves the tickets before the explicit action,
        // while mapped storage writes remain deferred until after this callback.
        let config = config.clone();
        cx.defer(move |cx| {
            config.update(cx, |this, cx| {
                assert!(matches!(
                    this.conversation.update(cx, |form, cx| form.prepare(cx)),
                    Err(gpui_form::PrepareError::EditsPending)
                ));
                this.set_token("p/a", false, Slot::Set(100), cx);
            })
        });
    });
    visual.run_until_parked();
    config.read_with(visual, |this, cx| {
        assert_eq!(this.token_slot("p/a", false, cx), Slot::Set(100));
        assert_eq!(this.token_slot("p/b", false, cx), Slot::Set(333));
        assert!(!this.token_status("p/a", false, cx).has_draft());
    });
}

// Returning to the file's unreadable token must clear an editing draft and
// leave the raw value intact when another token on the page is saved.
#[gpui_kit::test]
fn token_correction_restores_unreadable_baseline_without_losing_other_edits(
    cx: &mut TestAppContext,
) {
    let agent = tempfile::tempdir().unwrap();
    let path = agent.path().join("settings.json");
    fs::write(&path, r#"{"compaction":{"modelOverrides":{"p/a":{"reserveTokens":"raw","custom":true},"p/b":{"reserveTokens":200}}}}"#).unwrap();
    let (config, visual) = setup(cx, agent.path());
    let (a, b) = visual.update(|window, cx| {
        let a = config.update(cx, |this, cx| this.token_input("p/a", false, window, cx));
        let b = config.update(cx, |this, cx| this.token_input("p/b", false, window, cx));
        for (input, text) in [(&a, "-"), (&b, "300")] {
            input.update(cx, |input, cx| {
                native_input(input, text, window, cx);
            });
        }
        (a, b)
    });
    visual.run_until_parked();
    assert!(config.read_with(visual, |this, cx| {
        this.token_status("p/a", false, cx).has_draft()
    }));
    visual.update(|window, cx| {
        a.update(cx, |input, cx| {
            native_input(input, "raw", window, cx);
        })
    });
    visual.run_until_parked();
    config.read_with(visual, |this, cx| {
        assert!(!this.token_status("p/a", false, cx).has_draft());
        assert_eq!(
            this.token_slot("p/a", false, cx),
            Slot::Unreadable(json!("raw"))
        );
    });
    save(&config, Page::Conversation, visual);
    assert_eq!(
        read(&path)["compaction"]["modelOverrides"],
        json!({"p/a":{"reserveTokens":"raw","custom":true},"p/b":{"reserveTokens":300}})
    );
    config.read_with(visual, |this, cx| assert!(!this.has_unsaved(cx)));
    drop(b);
}

// A remote opaque map/row overlaps newly added local tokens. Keeping the local
// choice must still surface a refresh conflict, even without a shared leaf key.
#[gpui_kit::test]
fn map_reload_surfaces_opaque_parent_conflicts(cx: &mut TestAppContext) {
    for remote in [json!(false), json!({"p/m":false})] {
        let agent = tempfile::tempdir().unwrap();
        let path = agent.path().join("settings.json");
        fs::write(&path, "{}").unwrap();
        let (config, visual) = setup(cx, agent.path());
        config.update(visual, |this, cx| {
            this.set_token("p/m", false, Slot::Set(100), cx)
        });
        fs::write(
            &path,
            json!({"compaction":{"modelOverrides":remote}}).to_string(),
        )
        .unwrap();
        config.update(visual, |this, cx| this.reload(cx));
        visual.run_until_parked();
        config.read_with(visual, |this, cx| {
            assert_eq!(this.token_slot("p/m", false, cx), Slot::Set(100));
            assert!(this.refresh_conflicts.contains(&Field::ModelOverrides));
        });
    }
}

// Hiding and remounting a settings page must retain the real mapped input and
// its invalid draft; presentation changes must never become discard or reload.
#[gpui_kit::test]
fn settings_filter_navigation_and_narrow_layout_keep_invalid_pi_input(cx: &mut TestAppContext) {
    use crate::features::settings::{
        layout::{Domain, PageId},
        tests::{search_settings, settings_shell},
    };
    let agent = tempfile::tempdir().unwrap();
    fs::write(
        agent.path().join("settings.json"),
        r#"{"retry":{"maxRetries":3}}"#,
    )
    .unwrap();
    let (owner, visual) = settings_shell(cx, agent.path());
    visual.update(|window, cx| {
        owner.update(cx, |view, cx| {
            view.open_page(Domain::Pi, PageId::Network, window, cx)
        })
    });
    visual.run_until_parked();
    let config = owner.read_with(visual, |view, _| view.pi_config.clone());
    let input = visual.update(|window, cx| {
        config.update(cx, |config, cx| config.input(Field::MaxRetries, window, cx))
    });
    input_text(&config, Field::MaxRetries, "invalid", visual);
    let generation = config.read_with(visual, |config, _| config.generation);
    search_settings(&owner, "nothing-matches-this", visual);
    visual.update(|window, cx| {
        owner.update(cx, |view, cx| {
            view.open_page(Domain::Pi, PageId::Tools, window, cx)
        })
    });
    visual.simulate_resize(gpui_kit::size(gpui_kit::px(800.), gpui_kit::px(600.)));
    visual.update(|window, cx| {
        let split = owner.read(cx).settings_split.clone();
        split.update(cx, |split, cx| {
            split.resize_panel(0, window.rem_size() * 20., window, cx)
        });
    });
    visual.update(|window, cx| {
        owner.update(cx, |view, cx| {
            view.open_page(Domain::Pi, PageId::Network, window, cx)
        })
    });
    visual.run_until_parked();
    let remounted = visual.update(|window, cx| {
        config.update(cx, |config, cx| config.input(Field::MaxRetries, window, cx))
    });
    assert_eq!(input, remounted);
    assert_eq!(input.read_with(visual, |input, _| input.value()), "invalid");
    config.read_with(visual, |config, cx| {
        assert!(config.invalid(Field::MaxRetries, cx));
        assert!(config.needs_leave_guard(cx));
        assert_eq!(config.generation, generation);
    });
    assert_eq!(
        read(&agent.path().join("settings.json")),
        json!({"retry":{"maxRetries":3}})
    );
}

// Restoring a scope override must stay in the page draft, even when its value
// is identical to inheritance. Discard restores presence; save removes the key.
#[gpui_kit::test]
fn restoring_defaults_stages_unset_and_page_discard_restores_presence(cx: &mut TestAppContext) {
    for project_scope in [false, true] {
        let agent = tempfile::tempdir().unwrap();
        let project = tempfile::tempdir().unwrap();
        let global = agent.path().join("settings.json");
        fs::write(&global, r#"{"compaction":{"reserveTokens":16384}}"#).unwrap();
        let target = if project_scope {
            fs::create_dir(project.path().join(".pi")).unwrap();
            let path = project.path().join(".pi/settings.json");
            fs::write(&path, r#"{"compaction":{"reserveTokens":16384}}"#).unwrap();
            path
        } else {
            global.clone()
        };
        let original = read(&target);
        let (config, window) = setup(cx, agent.path());
        if project_scope {
            config.update(window, |this, cx| {
                this.set_scope(Scope::Project(project.path().into()), cx)
            });
            window.run_until_parked();
        }
        config.update(window, |this, cx| {
            this.restore_default(Field::ReserveTokens, cx);
            assert_eq!(
                this.snapshot(cx).value(Field::ReserveTokens),
                vec![Slot::Unset]
            );
            assert_eq!(
                this.resolved(Field::ReserveTokens, cx).values,
                vec![Some(json!(16384))]
            );
            assert!(this.has_page_drafts(Page::Conversation, cx));
        });
        assert_eq!(
            read(&target),
            original,
            "restoring is not an immediate disk write"
        );
        config.update(window, |this, cx| {
            this.discard(Some(Page::Conversation), cx);
            assert_eq!(
                this.snapshot(cx).value(Field::ReserveTokens),
                vec![Slot::Set(json!(16384))]
            );
            assert!(!this.has_page_drafts(Page::Conversation, cx));
            this.restore_default(Field::ReserveTokens, cx);
        });
        save(&config, Page::Conversation, window);
        assert!(read(&target).pointer("/compaction/reserveTokens").is_none());
        if project_scope {
            assert_eq!(read(&global), original);
        }
    }
}
