#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
#[cfg(target_os = "windows")]
use gupi_updates::updater::plan;

fn main() {
    #[cfg(target_os = "windows")]
    if let Err(error) = run() {
        eprintln!("Gupi update: {error}");
    }
}

#[cfg(target_os = "windows")]
fn run() -> std::io::Result<()> {
    use std::io::BufRead;
    use std::io::Write;
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::process::CommandExt;
    use std::process::Command;
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::Foundation::WAIT_OBJECT_0;
    use windows_sys::Win32::System::LibraryLoader::{
        LOAD_LIBRARY_SEARCH_SYSTEM32, SetDefaultDllDirectories,
    };
    use windows_sys::Win32::System::SystemInformation::GetSystemDirectoryW;
    use windows_sys::Win32::System::Threading::OpenProcess;
    use windows_sys::Win32::System::Threading::PROCESS_SYNCHRONIZE;
    use windows_sys::Win32::System::Threading::WaitForSingleObject;
    use windows_sys::Win32::UI::WindowsAndMessaging::MB_ICONERROR;
    use windows_sys::Win32::UI::WindowsAndMessaging::MB_OK;
    use windows_sys::Win32::UI::WindowsAndMessaging::MessageBoxW;
    if unsafe { SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32) } == 0 {
        return Err(std::io::Error::last_os_error());
    }
    let mut input = std::io::stdin().lock();
    let mut line = String::new();
    input.read_line(&mut line)?;
    let plan: plan::InstallPlan = serde_json::from_str(&line)?;
    if !plan.installer.is_absolute()
        || !plan.executable.is_absolute()
        || plan.installer.extension().and_then(|x| x.to_str()) != Some("msi")
    {
        return Err(std::io::Error::other("invalid update plan"));
    }
    let parent = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, 0, plan.parent) };
    if parent.is_null() {
        return Err(std::io::Error::last_os_error());
    }
    struct Handle(windows_sys::Win32::Foundation::HANDLE);
    impl Drop for Handle {
        fn drop(&mut self) {
            unsafe { CloseHandle(self.0) };
        }
    }
    let parent = Handle(parent);
    writeln!(std::io::stdout(), "ready")?;
    std::io::stdout().flush()?;
    line.clear();
    input.read_line(&mut line)?;
    if line.trim() != "install" {
        return Ok(());
    } // EOF/crash before graceful flush: never install.
    // After commitment, installation errors must still reach relaunch and cleanup.
    let status = (|| -> std::io::Result<std::process::ExitStatus> {
        if unsafe { WaitForSingleObject(parent.0, 60_000) } != WAIT_OBJECT_0 {
            return Err(std::io::Error::other("Gupi did not finish exiting"));
        }
        let mut system = vec![0u16; 32768];
        let length = unsafe { GetSystemDirectoryW(system.as_mut_ptr(), system.len() as u32) };
        if length == 0 || length as usize >= system.len() {
            return Err(std::io::Error::last_os_error());
        }
        let system = std::path::PathBuf::from(String::from_utf16_lossy(&system[..length as usize]));
        // MSI owns elevation and rollback. The helper stays unelevated and relaunches
        // the installed app itself, including the old version after cancellation.
        // MSI parses properties itself: quote the value, not the whole assignment.
        // raw_arg preserves these quotes instead of applying Rust's CRT escaping.
        let mut destination = std::ffi::OsString::from("INSTALLDIR=\"");
        destination.push(
            plan.executable
                .parent()
                .ok_or_else(|| std::io::Error::other("missing install directory"))?,
        );
        destination.push("\"");
        plan.with_verified_installer(|installer| {
            Command::new(system.join("msiexec.exe"))
                .current_dir(&system)
                .arg("/i")
                .arg(installer)
                .raw_arg(destination)
                .args(["/passive", "/norestart", "/L*v"])
                .arg(&plan.log)
                .status()
        })
    })();
    let success = matches!(status.as_ref().ok().and_then(|s| s.code()), Some(0 | 3010));
    if let Err(error) = &status {
        log_failure(
            &plan.log,
            format_args!("Gupi installer was not completed: {error}"),
        );
    }
    let _ = std::fs::remove_file(&plan.installer);
    let relaunched = Command::new(&plan.executable)
        .arg(plan::CLEANUP_ARGUMENT)
        .arg(std::process::id().to_string())
        .arg(plan.installer.parent().expect("absolute installer path"))
        .spawn();
    if !success || relaunched.is_err() {
        if let Err(error) = &relaunched {
            log_failure(&plan.log, format_args!("Gupi relaunch failed: {error}"));
        }
        let text: Vec<_> = std::ffi::OsStr::new(&plan.failure_message)
            .encode_wide()
            .chain([0])
            .collect();
        let title: Vec<_> = "Gupi".encode_utf16().chain([0]).collect();
        unsafe {
            MessageBoxW(
                std::ptr::null_mut(),
                text.as_ptr(),
                title.as_ptr(),
                MB_OK | MB_ICONERROR,
            )
        };
    }
    relaunched?;
    Ok(())
}

#[cfg(target_os = "windows")]
fn log_failure(path: &std::path::Path, message: std::fmt::Arguments<'_>) {
    use std::io::Write as _;
    let _ = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .and_then(|mut log| writeln!(log, "{message}"));
}
