use crate::pi_resources as io;
use crate::pi_resources::Baseline;
use crate::pi_resources::Catalog;
use crate::pi_resources::Error;
use crate::pi_resources::Kind;
use crate::pi_resources::Resource;
use gpui_kit::*;
use gpui_operation::{Completion, Operation, RunId};
use gpui_tokio::Tokio;
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub enum Change {
    Package {
        command: PathBuf,
        action: &'static str,
        source: String,
    },
    Toggle(Resource, bool),
    RegisterSkill(PathBuf),
    Save {
        path: PathBuf,
        text: String,
        create: bool,
        baseline: Baseline,
    },
    Delete(Resource),
}

/// Whose files a controller manages.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    /// The personal agent directory and its packages.
    Global,
    /// A project's `.pi` resources and package declarations, identified by its cwd.
    Project(PathBuf),
}
/// A mutation owns its request and task together, so activity cannot outlive the task.
#[derive(Default)]
pub enum Mutation {
    #[default]
    Idle,
    Running {
        change: Change,
        task: Task<()>,
        refresh_requested: bool,
    },
}
impl Mutation {
    pub fn is_running(&self) -> bool {
        matches!(self, Self::Running { .. })
    }

    pub fn package_running(&self, source: &str, action: &str) -> bool {
        matches!(self, Self::Running {
            change: Change::Package { source: active_source, action: active_action, .. }, ..
        } if active_source == source && *active_action == action)
    }
}

pub struct ResourceController {
    target: Target,
    catalog: Operation<Catalog, Error, Task<()>>,
    mutation: Mutation,
    shutting_down: bool,
}
pub enum ResourceEvent {
    CatalogChanged,
    Saved(PathBuf, String),
    Finished {
        target: String,
        result: Result<(), Error>,
        change: Change,
    },
}
impl EventEmitter<ResourceEvent> for ResourceController {}
impl Default for ResourceController {
    fn default() -> Self {
        Self::new()
    }
}
impl ResourceController {
    pub fn catalog(&self) -> &Operation<Catalog, Error, Task<()>> {
        &self.catalog
    }
    pub fn mutation(&self) -> &Mutation {
        &self.mutation
    }
    pub fn new() -> Self {
        Self::for_target(Target::Global)
    }
    pub fn for_target(target: Target) -> Self {
        Self {
            target,
            catalog: Operation::new(),
            mutation: Mutation::Idle,
            shutting_down: false,
        }
    }
    pub fn target(&self) -> &Target {
        &self.target
    }
    pub fn busy(&self) -> bool {
        self.catalog.is_running() || self.mutation.is_running()
    }
    /// Stop reads and new requests while retaining mutations until they settle.
    pub fn shutdown(&mut self) {
        self.shutting_down = true;
        self.catalog.cancel();
        if let Mutation::Running {
            refresh_requested, ..
        } = &mut self.mutation
        {
            *refresh_requested = false;
        }
    }
    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        if self.shutting_down || self.catalog.queue_rerun() {
            return;
        }
        if let Mutation::Running {
            refresh_requested, ..
        } = &mut self.mutation
        {
            *refresh_requested = true;
            return;
        }
        self.refresh_after(None, cx);
    }
    fn refresh_after(&mut self, change: Option<Change>, cx: &mut Context<Self>) {
        if self.shutting_down || self.busy() {
            return;
        }
        let previous = change.as_ref().and_then(|_| self.catalog.data().cloned());
        let environment = gupi_pi_runtime::environment(cx);
        let target = self.target.clone();
        self.catalog.start(|run| {
            let worker = Tokio::spawn(cx, async move {
                if let (Some(change), Some(mut catalog)) = (change, previous) {
                    match change {
                        Change::Toggle(resource, enabled) if target == Target::Global => {
                            for item in &mut catalog.resources {
                                if item.path == resource.path {
                                    item.enabled = enabled;
                                }
                            }
                            return Ok(catalog);
                        }
                        Change::Delete(resource) => {
                            catalog.resources.retain(|item| item.path != resource.path);
                            if resource.path.parent() == Some(catalog.root.as_path()) {
                                catalog.system_prompts.retain(|name| {
                                    resource.path.file_name() != Some(std::ffi::OsStr::new(name))
                                });
                            }
                            return Ok(catalog);
                        }
                        Change::Save { path, .. } => {
                            if let Some(resource) = catalog
                                .resources
                                .iter()
                                .find(|item| item.path == path)
                                .cloned()
                            {
                                io::reload_resource(&mut catalog, resource);
                                return Ok(catalog);
                            }
                        }
                        _ => {}
                    }
                }
                if let Target::Project(cwd) = target {
                    return smol::unblock(move || io::scan_project(&cwd)).await;
                }
                let snapshot = environment.load(false).await;
                let root = io::agent_dir().map_err(|error| Error(snapshot.explain(error)))?;
                let variables = snapshot.variables();
                let agents = dirs_next::home_dir().map(|p| p.join(".agents"));
                smol::unblock(move || io::scan(root, agents, &variables))
                    .await
                    .map_err(|error| Error(snapshot.explain(error)))
            });
            cx.spawn(async move |owner, cx| {
                let result = worker.await.unwrap_or_else(|e| Err(Error(e.to_string())));
                let _ = owner.update(cx, |owner, cx| owner.finish_scan(run, result, cx));
            })
        });
        cx.notify();
    }

    fn finish_scan(&mut self, run: RunId, result: Result<Catalog, Error>, cx: &mut Context<Self>) {
        let changed = result
            .as_ref()
            .ok()
            .is_some_and(|next| self.catalog.data() != Some(next));
        let Completion::Settled { rerun } = self.catalog.complete(run, result) else {
            return;
        };
        if changed {
            cx.emit(ResourceEvent::CatalogChanged);
        }
        if rerun {
            self.refresh(cx);
        } else {
            cx.notify();
        }
    }

    pub fn change(&mut self, change: Change, cx: &mut Context<Self>) {
        if self.shutting_down || self.busy() {
            return;
        }
        let Some(root) = self.catalog.data().map(|c| c.root.clone()) else {
            return;
        };
        // Project scope accepts its own file edits, toggles and package commands.
        let project = match &self.target {
            Target::Global => None,
            Target::Project(cwd) => Some(cwd.clone()),
        };
        if project.is_some()
            && !matches!(
                change,
                Change::Save { .. }
                    | Change::Delete(_)
                    | Change::Package { .. }
                    | Change::Toggle(..)
            )
        {
            return;
        }
        let target = match &change {
            Change::Package { source, .. } => source.clone(),
            Change::Toggle(resource, _) | Change::Delete(resource) => resource.name.clone(),
            Change::RegisterSkill(path) | Change::Save { path, .. } => path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
        };
        let saved = match &change {
            Change::Save { path, text, .. } => Some((path.clone(), text.clone())),
            _ => None,
        };
        let updated = change.clone();
        let active = change.clone();
        let environment = gupi_pi_runtime::environment(cx);
        let worker = Tokio::spawn(cx, async move {
            match change {
                Change::Package {
                    command,
                    action,
                    source,
                } => {
                    let snapshot = environment.load(false).await;
                    let result = if let Some(cwd) = project {
                        let agent = io::agent_dir()?;
                        io::project_package_action(
                            command,
                            agent,
                            cwd,
                            action,
                            source,
                            snapshot.variables(),
                        )
                        .await
                    } else {
                        io::package_action(command, root, action, source, snapshot.variables())
                            .await
                    };
                    result.map_err(|error| Error(snapshot.explain(error)))
                }
                change => tokio::task::spawn_blocking(move || {
                    // Re-check ownership at write time, not only when listed.
                    let outside = |path: &std::path::Path| {
                        project
                            .as_ref()
                            .is_some_and(|cwd| !io::project_owns(cwd, path))
                    };
                    match change {
                        Change::Toggle(resource, active) => match &project {
                            Some(cwd) => io::set_project_enabled(cwd, &resource, active),
                            None => io::set_enabled(&root, &resource, active),
                        },
                        Change::RegisterSkill(path) => io::register_skill(&root, &path),
                        Change::Save {
                            path,
                            text,
                            create,
                            baseline,
                        } => match &project {
                            Some(cwd) => {
                                io::save_project_text(cwd, &path, &text, create, &baseline)
                            }
                            None => io::save_text(&path, &text, create, &baseline),
                        },
                        Change::Delete(resource) => {
                            if !resource.editable
                                || resource.package.is_some()
                                || !matches!(resource.kind, Kind::Skill | Kind::Prompt)
                                || outside(&resource.path)
                            {
                                return Err(Error("Resource is read-only".into()));
                            }
                            // Only the listed file: a skill's folder keeps its other files.
                            trash::delete(&resource.path).map_err(|e| Error(e.to_string()))
                        }
                        Change::Package { .. } => unreachable!(),
                    }
                })
                .await
                .map_err(|e| Error(e.to_string()))?,
            }
        });
        let task = cx.spawn(async move |owner, cx| {
            let result = worker.await.unwrap_or_else(|e| Err(Error(e.to_string())));
            let _ = owner.update(cx, |owner, cx| {
                let success = result.is_ok();
                let Mutation::Running {
                    refresh_requested, ..
                } = std::mem::take(&mut owner.mutation)
                else {
                    return;
                };
                cx.emit(ResourceEvent::Finished {
                    target,
                    result,
                    change: updated.clone(),
                });
                if success && let Some((path, text)) = saved {
                    cx.emit(ResourceEvent::Saved(path, text));
                }
                // A failed command can still change files. An explicit refresh also requires a full scan.
                let patch = (success && !refresh_requested).then_some(updated);
                owner.refresh_after(patch, cx);
                cx.notify();
            });
        });
        self.mutation = Mutation::Running {
            change: active,
            task,
            refresh_requested: false,
        };
        cx.notify();
    }
}

#[cfg(any(test, feature = "test-support"))]
impl ResourceController {
    pub fn set_catalog_for_test(&mut self, catalog: Catalog) {
        self.catalog.reset();
        assert!(self.catalog.settle(Ok(catalog)));
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Baseline, Catalog, Change, Error, Mutation, ResourceController, ResourceEvent, Target, io,
    };
    use gpui_kit::{AppContext, Task, TestAppContext};
    use std::{cell::Cell, rc::Rc};

    fn package(source: &str, action: &'static str) -> Change {
        Change::Package {
            command: "pi".into(),
            action,
            source: source.into(),
        }
    }

    #[gpui_kit::test]
    fn unavailable_catalog_never_starts_a_package_mutation(cx: &mut TestAppContext) {
        let owner = cx.new(|_| ResourceController::new());
        owner.update(cx, |owner, cx| {
            assert!(owner.catalog.settle(Err(Error("invalid settings".into()))));
            owner.change(package("npm:example", "install"), cx);
            assert!(!owner.mutation().is_running());
            assert!(!owner.mutation().package_running("npm:example", "install"));
        });
    }

    #[gpui_kit::test]
    fn project_scope_never_registers_global_resources(cx: &mut TestAppContext) {
        let owner = cx.new(|_| ResourceController::for_target(Target::Project("/p".into())));
        owner.update(cx, |owner, cx| {
            owner.set_catalog_for_test(crate::pi_resources::Catalog::default());
            owner.change(Change::RegisterSkill("/p/.pi/skills/a".into()), cx);
            assert!(!owner.mutation().is_running());
        });
    }

    #[gpui_kit::test]
    async fn refresh_during_a_scan_rereads_disk_and_ignores_late_completions(
        cx: &mut TestAppContext,
    ) {
        cx.executor().allow_parking();
        cx.update(gpui_tokio::init);
        let project = tempfile::tempdir().unwrap();
        let cwd = crate::pi_settings::trust::canonical(project.path());
        let path = cwd.join(".pi/prompts/new.md");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let initial = io::scan_project(&cwd).unwrap();
        let owner = cx.new(|_| ResourceController::for_target(Target::Project(cwd.clone())));
        let updates = Rc::new(Cell::new(0));
        let reported = updates.clone();
        let _subscription = cx.update(|cx| {
            cx.subscribe(&owner, move |_, event, _| {
                if matches!(event, ResourceEvent::CatalogChanged) {
                    reported.set(reported.get() + 1);
                }
            })
        });

        owner.update(cx, |owner, cx| {
            owner.set_catalog_for_test(initial.clone());
            let first = owner.catalog.start(|_| Task::ready(())).unwrap();
            std::fs::write(&path, "New prompt").unwrap();
            owner.refresh(cx);
            owner.refresh(cx);
            owner.finish_scan(first, Ok(initial.clone()), cx);
            assert!(owner.catalog().is_running());
            owner.finish_scan(first, Ok(Catalog::default()), cx);
            assert_eq!(owner.catalog().data(), Some(&initial));
        });

        cx.condition(&owner, |owner, _| !owner.busy()).await;
        owner.read_with(cx, |owner, _| {
            assert!(
                owner
                    .catalog()
                    .data()
                    .unwrap()
                    .resources
                    .iter()
                    .any(|item| item.path == path)
            );
        });
        assert_eq!(updates.get(), 1);
    }

    #[gpui_kit::test]
    async fn post_write_scan_includes_external_changes_after_a_queued_refresh_or_failure(
        cx: &mut TestAppContext,
    ) {
        cx.executor().allow_parking();
        cx.update(gpui_tokio::init);
        for fail in [false, true] {
            let project = tempfile::tempdir().unwrap();
            let cwd = crate::pi_settings::trust::canonical(project.path());
            let path = cwd.join(".pi/prompts/original.md");
            let added = path.with_file_name("added.md");
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, "Original").unwrap();
            let initial = io::scan_project(&cwd).unwrap();
            let owner = cx.new(|_| ResourceController::for_target(Target::Project(cwd.clone())));
            let finished = Rc::new(Cell::new(None));
            let reported = finished.clone();
            let _subscription = cx.update(|cx| {
                cx.subscribe(&owner, move |_, event, _| {
                    if let ResourceEvent::Finished { result, .. } = event {
                        reported.set(Some(result.is_ok()));
                    }
                })
            });

            owner.update(cx, |owner, cx| {
                owner.set_catalog_for_test(initial);
                owner.change(
                    Change::Save {
                        path: path.clone(),
                        text: "Edited".into(),
                        create: false,
                        baseline: Baseline::Text(if fail { "Older" } else { "Original" }.into()),
                    },
                    cx,
                );
                assert!(owner.mutation().is_running());
                std::fs::write(&added, "External prompt").unwrap();
                if !fail {
                    owner.refresh(cx);
                }
            });

            cx.condition(&owner, |owner, _| !owner.busy()).await;
            assert_eq!(finished.get(), Some(!fail));
            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                if fail { "Original" } else { "Edited" }
            );
            owner.read_with(cx, |owner, _| {
                assert!(
                    owner
                        .catalog()
                        .data()
                        .unwrap()
                        .resources
                        .iter()
                        .any(|item| item.path == added)
                );
            });
        }
    }

    #[test]
    fn package_loading_matches_the_request_and_survives_shutdown() {
        let mut owner = ResourceController::new();
        for action in ["install", "update", "remove"] {
            owner.mutation = Mutation::Running {
                change: package("npm:example", action),
                task: Task::ready(()),
                refresh_requested: false,
            };
            assert!(owner.mutation().package_running("npm:example", action));
            assert!(!owner.mutation().package_running("npm:other", action));
            for other in ["install", "update", "remove"] {
                assert_eq!(
                    owner.mutation().package_running("npm:example", other),
                    action == other
                );
            }
            owner.shutdown();
            assert!(owner.mutation().is_running());
            assert!(owner.mutation().package_running("npm:example", action));
        }
    }
}

#[cfg(all(test, unix))]
mod shutdown_tests {
    use super::{Change, ResourceController, ResourceEvent, Target};
    use gpui_kit::{AppContext, TestAppContext};
    use gpui_tokio::Tokio;
    use std::{cell::RefCell, os::unix::fs::PermissionsExt, rc::Rc};

    #[gpui_kit::test]
    async fn shutdown_retains_real_package_commands_until_success_or_failure(
        cx: &mut TestAppContext,
    ) {
        cx.executor().allow_parking();
        cx.update(gpui_tokio::init);
        for fail in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let command = root.path().join("fake-pi");
            std::fs::write(&command, "#!/bin/sh\nroot=$PI_CODING_AGENT_DIR\n: > \"$root/started\"\nwhile [ ! -f \"$root/release\" ]; do /bin/sleep 0.01; done\n: > \"$root/finished\"\nif [ -f \"$root/fail\" ]; then exit 9; fi\n").unwrap();
            std::fs::set_permissions(&command, std::fs::Permissions::from_mode(0o700)).unwrap();
            if fail {
                std::fs::write(root.path().join("fail"), "").unwrap();
            }
            let owner = cx.new(|_| ResourceController::new());
            let results = Rc::new(RefCell::new(vec![]));
            let reported = results.clone();
            let _subscription = cx.update(|cx| {
                cx.subscribe(&owner, move |_, event, _| {
                    if let ResourceEvent::Finished { result, .. } = event {
                        reported.borrow_mut().push(result.is_ok());
                    }
                })
            });
            owner.update(cx, |owner, cx| {
                owner.set_catalog_for_test(crate::pi_resources::Catalog {
                    root: root.path().to_owned(),
                    ..Default::default()
                });
                owner.change(
                    Change::Package {
                        command: command.clone(),
                        action: "install",
                        source: "npm:fixture".into(),
                    },
                    cx,
                );
            });
            let started = root.path().join("started");
            let wait = cx.update(|cx| {
                Tokio::spawn(cx, async move {
                    tokio::time::timeout(std::time::Duration::from_secs(5), async {
                        while !started.exists() {
                            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
                        }
                    })
                    .await
                    .unwrap();
                })
            });
            wait.await.unwrap();
            owner.update(cx, |owner, cx| {
                owner.shutdown();
                assert!(owner.mutation().is_running());
                assert!(!owner.catalog().is_running());
                owner.refresh(cx);
                owner.change(Change::RegisterSkill(root.path().join("not-started")), cx);
                assert!(owner.mutation().package_running("npm:fixture", "install"));
            });
            std::fs::write(root.path().join("release"), "").unwrap();
            cx.condition(&owner, |owner, _| !owner.mutation().is_running())
                .await;
            assert!(root.path().join("finished").exists());
            assert_eq!(*results.borrow(), vec![!fail]);
            owner.update(cx, |owner, cx| {
                assert!(
                    !owner.catalog().is_running(),
                    "completion must not refresh during shutdown"
                );
                owner.refresh(cx);
                owner.change(
                    Change::Package {
                        command: command.clone(),
                        action: "remove",
                        source: "npm:fixture".into(),
                    },
                    cx,
                );
                assert!(!owner.busy());
            });
        }
        let root = tempfile::tempdir().unwrap();
        let reading =
            cx.new(|_| ResourceController::for_target(Target::Project(root.path().to_owned())));
        reading.update(cx, |owner, cx| {
            owner.refresh(cx);
            assert!(owner.catalog().is_running());
            let stopped_run = owner.catalog().run().unwrap();
            owner.refresh(cx);
            owner.shutdown();
            owner.finish_scan(stopped_run, Ok(crate::pi_resources::Catalog::default()), cx);
            assert!(owner.catalog().data().is_none());
            assert!(!owner.catalog().is_running());
            owner.refresh(cx);
            assert!(!owner.catalog().is_running());
        });
    }
}
