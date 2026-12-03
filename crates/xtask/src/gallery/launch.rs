use super::{GalleryCommand, RuntimeArgs, UiArgs, cleanup, updates};
use crate::{
    context,
    error::{Result, XtaskError},
};
use std::{
    collections::BTreeMap,
    env, fs,
    io::{ErrorKind, Write as _},
    os::unix::fs::{DirBuilderExt as _, MetadataExt as _, PermissionsExt as _},
    path::{Path, PathBuf},
    process::Command,
};

#[cfg(target_os = "macos")]
use std::{os::unix::ffi::OsStrExt as _, process::Stdio};

type Environment = BTreeMap<String, String>;
const DIRECTORIES: &[&str] = &["config", "logs", "data", "agent", "sessions"];

pub(super) fn run(command: GalleryCommand) -> Result<()> {
    match command {
        GalleryCommand::Ui(args) => ui(args),
        GalleryCommand::Runtime(args) => runtime(args, None),
    }
}
fn ui(args: UiArgs) -> Result<()> {
    let parent = env::temp_dir().canonicalize()?;
    if !args.cleanup.is_empty() {
        return Ok(cleanup::cleanup(&parent, &args.cleanup, &args.exclude)?);
    }
    if !args.prepare_only
        && cleanup::candidates(&parent)?
            .iter()
            .any(|item| item.root().join("Gupi UI Gallery.app").is_dir())
    {
        return Err(XtaskError::msg(
            "Existing gallery bundles must be stopped and explicitly removed with --cleanup ROOT_NAME... before launching another",
        ));
    }
    let repo = context::workspace_root()?;
    let pi = which::which(&args.pi)
        .map_err(|_| XtaskError::msg("Pi executable not found; pass --pi /absolute/path/to/pi"))?;
    let binary = binary(&repo, args.no_build, args.prepare_only)?;
    let root = fixture(cleanup::PREFIX, &["project-a", "project-b"])?;
    let overrides = overrides(&root)?;
    let mut environment = launch_environment()?;
    environment.extend(overrides);
    let update_server = args
        .updates
        .map(|scenario| updates::Server::start(scenario, &repo))
        .transpose()?;
    if let Some(server) = &update_server {
        environment.insert("GUPI_UPDATE_ENDPOINT".into(), server.endpoint());
        println!("Update mock: {}", server.endpoint());
        println!(
            "Switch with: curl -X POST {}/__gupi_gallery/scenario/<scenario>",
            server.endpoint()
        );
    }
    let wrapper = wrapper(&root, "pi-gallery", &pi, &repo, "ui-gallery.mjs", &[])?;
    config(&root, &wrapper, true)?;
    fs::write(
        root.join("environment.json"),
        serde_json::to_vec_pretty(&environment)
            .map_err(|_| XtaskError::msg("Cannot encode gallery environment"))?,
    )?;
    println!("Gallery directory: {}", root.display());
    println!(
        "Type /gupi-ui in the new Gupi window. Use project-a / project-b for isolation checks."
    );
    if args.prepare_only {
        return Ok(());
    }
    #[cfg(target_os = "macos")]
    let binary = bundle(&root, "project-a", &binary, &environment)?;
    #[cfg(target_os = "linux")]
    let binary = {
        // Keep the running UI executable inside its fixture so explicit
        // cleanup can recognize it on Linux as well as in the macOS bundle.
        let executable = root.join("gupi-bin");
        fs::copy(binary, &executable)?;
        fs::set_permissions(&executable, fs::Permissions::from_mode(0o700))?;
        executable
    };
    let log = fs::File::create(root.join("logs/process.log"))?;
    let result = (|| {
        let mut process = Command::new(binary)
            .env_clear()
            .envs(&environment)
            .current_dir(root.join("project-a"))
            .stdout(log.try_clone()?)
            .stderr(log)
            .spawn()?;
        fs::write(root.join("gupi.pid"), process.id().to_string())?;
        println!("Gupi PID: {}; exit with Cmd+Q when finished.", process.id());
        process.wait()?;
        Ok(())
    })();
    if args.keep || result.is_err() {
        println!("Kept gallery files: {}", root.display());
    } else {
        cleanup::cleanup_own(&root);
    }
    result
}
pub(super) fn runtime(
    args: RuntimeArgs,
    capture: Option<&crate::performance::Capture<'_>>,
) -> Result<()> {
    let repo = context::workspace_root()?;
    let pi = which::which("pi").map_err(|_| XtaskError::msg("Pi executable not found in PATH"))?;
    let custom_binary = args.binary.map(|path| path.canonicalize()).transpose()?;
    let binary = match &custom_binary {
        Some(path) if path.is_file() => path.clone(),
        Some(_) => return Err(XtaskError::msg("Gallery binary must be a file")),
        None => binary(&repo, args.no_build, args.prepare_only)?,
    };
    let (root, _lease) = prepare_runtime_fixture(args.fixture.as_deref(), args.draft.as_deref())?;
    let mut overrides = overrides(&root)?;
    overrides.insert(
        "GUPI_RUNTIME_PROJECT".into(),
        text(&root.join("project"))?.into(),
    );
    overrides.insert(
        "GUPI_RUNTIME_GALLERY_CASE".into(),
        if args.changes { "changes" } else { "runtime" }.into(),
    );
    let wrapper = wrapper(
        &root,
        "pi-runtime",
        &pi,
        &repo,
        "runtime-gallery.mjs",
        &[
            "--provider",
            "gupi-runtime",
            "--model",
            "gallery",
            "--tools",
            "read,write,edit,bash,find,grep,ls,runtime_check",
        ],
    )?;
    let trace = capture
        .map(|capture| capture.trace.as_os_str().to_owned())
        .or_else(|| env::var_os("GUPI_PERFORMANCE_TRACE"));
    config(&root, &wrapper, trace.is_some())?;
    if let Some(trace) = trace {
        overrides.insert(
            "GUPI_PERFORMANCE_TRACE".into(),
            text(Path::new(&trace))?.into(),
        );
    }
    if capture.is_some() {
        let home = root.join("home");
        let scratch = root.join("tmp");
        fs::create_dir(&home)?;
        fs::create_dir(&scratch)?;
        overrides.insert("HOME".into(), text(&home)?.into());
        for key in ["TMPDIR", "TMP", "TEMP"] {
            overrides.insert(key.into(), text(&scratch)?.into());
        }
    }
    // Only explicit fixture overrides, never inherited potentially sensitive env.
    fs::write(
        root.join("environment.json"),
        serde_json::to_vec_pretty(&overrides)
            .map_err(|_| XtaskError::msg("Cannot encode gallery environment"))?,
    )?;
    println!(
        "测试目录：{}\n请选择项目：{}\n模型：Runtime Gallery · 慢速运行\n{}退出后保留测试目录，便于查看 session。",
        root.display(),
        root.join("project").display(),
        if args.changes {
            "净差异场景：net.txt 合成净补丁、report.md 写入后编辑、fallback.txt 回退、cancel.txt 抵消。请提前展开 net.txt 观察更新。"
        } else {
            "发送任意文字开始，两轮思考和工具调用约需几分钟。"
        }
    );
    if args.prepare_only {
        return Ok(());
    }
    if custom_binary.is_some() {
        let mut environment = launch_environment()?;
        environment.extend(overrides);
        #[cfg(target_os = "macos")]
        let binary = {
            let executable = bundle(&root, "project", &binary, &environment)?;
            println!(
                "Gallery app: {}",
                root.join("Gupi UI Gallery.app").display()
            );
            executable
        };
        let log = fs::File::create(root.join("logs/process.log"))?;
        let mut process = Command::new(binary)
            .env_clear()
            .envs(&environment)
            .current_dir(root.join("project"))
            .stdout(log.try_clone()?)
            .stderr(log)
            .spawn()?;
        fs::write(root.join("gupi.pid"), process.id().to_string())?;
        println!("Gupi PID: {}; exit with Cmd+Q when finished.", process.id());
        #[cfg(target_os = "macos")]
        if let Some(capture) = capture {
            return runtime_status(capture.wait(&mut process, &root)?);
        }
        return runtime_status(process.wait()?);
    }
    runtime_status(
        Command::new(binary)
            .envs(&overrides)
            .current_dir(root.join("project"))
            .status()?,
    )
}

fn runtime_status(status: std::process::ExitStatus) -> Result<()> {
    if status.success() {
        Ok(())
    } else {
        Err(XtaskError::msg(format!("Runtime gallery exited: {status}")))
    }
}

fn launch_environment() -> Result<Environment> {
    [
        "PATH",
        "TMPDIR",
        "TMP",
        "TEMP",
        "LANG",
        "LC_ALL",
        "USER",
        "LOGNAME",
        "DISPLAY",
        "WAYLAND_DISPLAY",
        "XDG_RUNTIME_DIR",
        "SystemRoot",
    ]
    .into_iter()
    .filter_map(|key| {
        env::var_os(key).map(|value| {
            value
                .into_string()
                .map(|value| (key.to_owned(), value))
                .map_err(|_| XtaskError::msg("Non-UTF-8 gallery environment"))
        })
    })
    .collect()
}

fn seed_draft(root: &Path, text_value: &str) -> Result<()> {
    let draft = toml::Table::from_iter([
        ("key".to_owned(), "baseline".into()),
        ("cwd".to_owned(), text(&root.join("project"))?.into()),
        ("path".to_owned(), "".into()),
        ("draft".to_owned(), text_value.into()),
    ]);
    let workspace = toml::Table::from_iter([("drafts".to_owned(), vec![draft].into())]);
    let config = root.join("config");
    let path = config.join("conversations.toml");
    let mut seed = tempfile::NamedTempFile::new_in(config)?;
    seed.write_all(workspace.to_string().as_bytes())?;
    match seed.persist_noclobber(&path) {
        Ok(_) => Ok(()),
        Err(error)
            if error.error.kind() == ErrorKind::AlreadyExists
                && fs::symlink_metadata(&path)?.is_file() =>
        {
            Ok(())
        }
        Err(error) => Err(error.error.into()),
    }
}

fn prepare_runtime_fixture(
    path: Option<&Path>,
    draft: Option<&str>,
) -> Result<(PathBuf, Option<fs::File>)> {
    let (root, lease) = match path {
        Some(path) => {
            let root = named_fixture(path)?;
            let lease = fs::File::options()
                .read(true)
                .write(true)
                .create(true)
                .truncate(false)
                .open(root.join("gallery.lock"))?;
            lease.try_lock().map_err(|error| match error {
                fs::TryLockError::WouldBlock => XtaskError::msg("This Gallery is already running"),
                fs::TryLockError::Error(error) => error.into(),
            })?;
            create_fixture_directories(&root, &["project"])?;
            (root, Some(lease))
        }
        None => (fixture("gupi-runtime-gallery-", &["project"])?, None),
    };
    if let Some(draft) = draft {
        seed_draft(&root, draft)?;
    }
    Ok((root, lease))
}

fn named_fixture(path: &Path) -> Result<PathBuf> {
    if !path
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.starts_with("gupi-runtime-gallery-"))
    {
        return Err(XtaskError::msg(
            "Runtime Gallery fixture needs the gupi-runtime-gallery- prefix",
        ));
    }
    match fs::DirBuilder::new().mode(0o700).create(path) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(error) => return Err(error.into()),
    }
    let metadata = fs::symlink_metadata(path)?;
    if !metadata.is_dir()
        || metadata.uid() != unsafe { libc::getuid() }
        || metadata.mode() & 0o077 != 0
    {
        return Err(XtaskError::msg(
            "Runtime Gallery fixture must be a private owned directory",
        ));
    }
    Ok(path.canonicalize()?)
}

fn fixture(prefix: &str, projects: &[&str]) -> Result<PathBuf> {
    let root = tempfile::Builder::new()
        .prefix(prefix)
        .tempdir()?
        .keep()
        .canonicalize()?;
    fs::set_permissions(&root, fs::Permissions::from_mode(0o700))?;
    create_fixture_directories(&root, projects)?;
    Ok(root)
}
fn create_fixture_directories(root: &Path, projects: &[&str]) -> Result<()> {
    for name in DIRECTORIES.iter().chain(projects.iter()) {
        let path = root.join(name);
        match fs::create_dir(&path) {
            Ok(()) => {}
            Err(error)
                if error.kind() == ErrorKind::AlreadyExists
                    && fs::symlink_metadata(path)?.is_dir() => {}
            Err(error) => return Err(error.into()),
        }
    }
    Ok(())
}
fn text(path: &Path) -> Result<&str> {
    path.to_str()
        .ok_or_else(|| XtaskError::msg("Gallery path must be UTF-8"))
}
fn overrides(root: &Path) -> Result<Environment> {
    [
        ("HOME", root.to_owned()),
        ("GUPI_CONFIG_DIR", root.join("config")),
        ("GUPI_LOG_DIR", root.join("logs")),
        ("GUPI_DATA_DIR", root.join("data")),
        ("PI_CODING_AGENT_DIR", root.join("agent")),
        ("PI_CODING_AGENT_SESSION_DIR", root.join("sessions")),
    ]
    .into_iter()
    .map(|(key, value)| Ok((key.into(), text(&value)?.to_owned())))
    .collect()
}

fn binary(repo: &Path, no_build: bool, prepare_only: bool) -> Result<PathBuf> {
    if !no_build && !prepare_only {
        let status = Command::new("cargo")
            .args(["build", "-p", "gupi", "--locked"])
            .current_dir(repo)
            .status()?;
        if !status.success() {
            return Err(XtaskError::msg("Gupi build failed"));
        }
    }
    let binary = repo.join("target/debug/gupi");
    if !prepare_only && !binary.is_file() {
        return Err(XtaskError::msg("Build Gupi first"));
    }
    Ok(binary)
}
fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}
fn wrapper(
    root: &Path,
    name: &str,
    pi: &Path,
    repo: &Path,
    extension: &str,
    extra: &[&str],
) -> Result<PathBuf> {
    let extension = repo.join("tests/fixtures").join(extension);
    let mut flags = vec![
        "--offline",
        "--no-extensions",
        "--no-skills",
        "--no-prompt-templates",
        "--no-themes",
        "--no-context-files",
        "--no-approve",
        "--extension",
        text(&extension)?,
    ];
    flags.extend(extra);
    let path = root.join(name);
    let pi = shell_quote(text(pi)?);
    fs::write(
        &path,
        format!(
            "#!/bin/sh\nif [ \"$#\" -eq 1 ] && [ \"$1\" = \"--version\" ]; then exec {pi} \"$@\"; fi\nexec {pi} \"$@\" {}\n",
            flags
                .into_iter()
                .map(shell_quote)
                .collect::<Vec<_>>()
                .join(" ")
        ),
    )?;
    fs::set_permissions(&path, fs::Permissions::from_mode(0o700))?;
    Ok(path)
}
fn config(root: &Path, wrapper: &Path, ui: bool) -> Result<()> {
    let mut config = toml::Table::new();
    config.insert(
        "pi_command".into(),
        toml::Value::String(text(wrapper)?.into()),
    );
    config.insert("language".into(), toml::Value::String("chinese".into()));
    if ui {
        config.insert("theme".into(), toml::Value::String("light".into()));
    }
    fs::write(root.join("config/config.toml"), config.to_string())?;
    Ok(())
}

#[cfg(target_os = "macos")]
fn c_string(value: &[u8]) -> Result<String> {
    if value.contains(&0) {
        return Err(XtaskError::msg(
            "Gallery paths/environment cannot contain NUL",
        ));
    }
    Ok(format!(
        "\"{}\"",
        value
            .iter()
            .map(|byte| format!("\\{byte:03o}"))
            .collect::<String>()
    ))
}
#[cfg(target_os = "macos")]
fn bundle(root: &Path, project: &str, binary: &Path, environment: &Environment) -> Result<PathBuf> {
    let contents = root.join("Gupi UI Gallery.app/Contents");
    let executable_dir = contents.join("MacOS");
    for directory in [
        contents.parent().expect("bundle directory"),
        &contents,
        &executable_dir,
    ] {
        match fs::symlink_metadata(directory) {
            Ok(metadata) if metadata.is_dir() => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                fs::create_dir(directory)?
            }
            Ok(_) => return Err(XtaskError::msg("Gallery bundle path is not a directory")),
            Err(error) => return Err(error.into()),
        }
    }
    let executable = contents.join("MacOS/gupi-bin");
    let replacement = tempfile::NamedTempFile::new_in(&executable_dir)?;
    fs::copy(binary, replacement.path())?;
    fs::set_permissions(replacement.path(), fs::Permissions::from_mode(0o700))?;
    replacement
        .persist(&executable)
        .map_err(|error| error.error)?;
    let directories = DIRECTORIES
        .iter()
        .chain([project].iter())
        .map(|name| c_string(root.join(name).as_os_str().as_bytes()))
        .collect::<Result<Vec<_>>>()?
        .join(",\n");
    let env = environment
        .iter()
        .map(|(key, value)| c_string(format!("{key}={value}").as_bytes()))
        .collect::<Result<Vec<_>>>()?
        .join(",\n");
    let project = c_string(root.join(project).as_os_str().as_bytes())?;
    let executable = c_string(executable.as_os_str().as_bytes())?;
    let source = format!(
        r#"#include <stdio.h>
#include <stdlib.h>
#include <sys/stat.h>
#include <unistd.h>
static const char *directories[] = {{{directories}, NULL}};
static char *const environment[] = {{{env}, NULL}};
int main(int argc, char **argv) {{
    struct stat info;
    for (const char **path = directories; *path; ++path) {{
        if (stat(*path, &info) != 0 || !S_ISDIR(info.st_mode)) {{
            fputs("gallery: required fixture directory unavailable\n", stderr); return 1;
        }}
    }}
    if (chdir({project}) != 0) {{ perror("gallery: chdir"); return 1; }}
    char **arguments = calloc((size_t)argc + 1, sizeof(char *));
    if (!arguments) {{ perror("gallery: arguments"); return 1; }}
    arguments[0] = {executable};
    for (int index = 1; index < argc; ++index) arguments[index] = argv[index];
    execve(arguments[0], arguments, environment);
    perror("gallery: execve"); return 127;
}}
"#
    );
    let source_path = root.join("gallery-bootstrap.c");
    let bootstrap = contents.join("MacOS/gupi");
    if !fs::symlink_metadata(&bootstrap).is_ok_and(|metadata| metadata.is_file())
        || fs::read_to_string(&source_path).ok().as_deref() != Some(&source)
    {
        let replacement = tempfile::NamedTempFile::new_in(&executable_dir)?;
        let source_file = tempfile::NamedTempFile::new_in(root)?;
        fs::write(source_file.path(), &source)?;
        let status = Command::new("/usr/bin/cc")
            .args(["-Os", "-Wall", "-Wextra", "-Werror", "-x", "c"])
            .arg(source_file.path())
            .arg("-o")
            .arg(replacement.path())
            .stdin(Stdio::null())
            .status()?;
        if !status.success() {
            return Err(XtaskError::msg("Gallery bootstrap compilation failed"));
        }
        fs::set_permissions(replacement.path(), fs::Permissions::from_mode(0o700))?;
        replacement
            .persist(&bootstrap)
            .map_err(|error| error.error)?;
        source_file
            .persist(source_path)
            .map_err(|error| error.error)?;
    }
    let mut plist = plist::Dictionary::new();
    for (key, value) in [
        ("CFBundleExecutable", "gupi"),
        ("CFBundleIdentifier", "top.sushao.gupi.ui-gallery"),
        ("CFBundleName", "Gupi UI Gallery"),
        ("CFBundlePackageType", "APPL"),
        ("CFBundleVersion", "1"),
    ] {
        plist.insert(key.into(), value.into());
    }
    plist.insert("NSHighResolutionCapable".into(), true.into());
    plist.insert(
        "LSEnvironment".into(),
        plist::Value::Dictionary(
            environment
                .iter()
                .map(|(key, value)| (key.clone(), plist::Value::String(value.clone())))
                .collect(),
        ),
    );
    let plist = plist::Value::Dictionary(plist);
    let info = contents.join("Info.plist");
    if !fs::symlink_metadata(&info).is_ok_and(|metadata| metadata.is_file())
        || plist::Value::from_file(&info).ok().as_ref() != Some(&plist)
    {
        let replacement = tempfile::NamedTempFile::new_in(&contents)?;
        plist.to_file_xml(replacement.path())?;
        replacement.persist(info).map_err(|error| error.error)?;
    }
    Ok(bootstrap)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preparing_a_runtime_fixture_again_keeps_its_session_and_draft() {
        let temporary = tempfile::tempdir().unwrap();
        let fixture = temporary.path().join("gupi-runtime-gallery-reuse");
        let (root, lease) = prepare_runtime_fixture(Some(&fixture), Some("initial draft")).unwrap();
        let session = root.join("sessions/session.jsonl");
        let history = r#"{"type":"message","message":{"role":"user","content":"saved message"}}"#;
        fs::write(&session, history).unwrap();
        let draft = root.join("config/conversations.toml");
        let initial_draft = fs::read_to_string(&draft).unwrap();
        drop(lease);

        let (reused, _lease) =
            prepare_runtime_fixture(Some(&fixture), Some("different draft")).unwrap();
        assert_eq!(reused, root);
        assert_eq!(fs::read_to_string(session).unwrap(), history);
        assert_eq!(fs::read_to_string(draft).unwrap(), initial_draft);
    }
}
