use std::{
    ffi::OsStr,
    fs::{self, File},
    io::{self, BufWriter, Read as _, Seek, SeekFrom, Write},
    os::unix::ffi::OsStrExt,
    path::Path,
    process::{Child, ExitStatus},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use serde_json::{Value, json};

use super::Capture;
use crate::error::{Result, XtaskError};

const FIXTURE_FILES: &[&str] = &[
    "home",
    "config",
    "logs",
    "data",
    "agent",
    "sessions",
    "project",
    "environment.json",
    "gupi.pid",
    "pi-runtime",
    "trace.json",
    "tmp",
];

pub(super) fn run(directory: &Path, binary: &Path, names: &[String]) -> Result<()> {
    fs::create_dir_all(directory)?;
    let directory = directory.canonicalize()?;
    let binary = binary.canonicalize()?;
    let fixture = directory.join("gupi-runtime-gallery-performance");
    let trace = fixture.join("trace.json");
    let lock = File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(directory.join("performance.lock"))?;
    lock.try_lock().map_err(|error| match error {
        fs::TryLockError::WouldBlock => {
            XtaskError::msg("A performance recording is already running")
        }
        fs::TryLockError::Error(error) => error.into(),
    })?;
    for name in names {
        if name.is_empty()
            || !name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
        {
            return Err(XtaskError::msg(
                "Run names use letters, numbers, hyphens or underscores",
            ));
        }
        if FIXTURE_FILES.iter().any(|name| fixture.join(name).exists()) {
            return Err(XtaskError::msg(format!(
                "Previous data remains in {}; preserve it before recording again",
                fixture.display()
            )));
        }
        let output = directory.join(name);
        fs::create_dir(&output)?;
        println!("Recording: {}", output.display());
        let result = crate::gallery::record_runtime(
            binary.clone(),
            fixture.clone(),
            &Capture {
                trace: &trace,
                samples: &output.join("cpu.jsonl"),
            },
        );
        // Gallery waits for Gupi to exit. The bundle, metadata and original
        // bootstrap stay in place while the isolated fixture becomes evidence.
        for name in FIXTURE_FILES {
            let item = fixture.join(name);
            if item.exists() {
                fs::rename(item, output.join(name))?;
            }
        }
        result?;
        let saved_trace = output.join("trace.json");
        let mut file = File::open(&saved_trace)?;
        let mut last = [0];
        if file.seek(SeekFrom::End(-1)).is_err()
            || file.read_exact(&mut last).is_err()
            || last[0] != b']'
        {
            return Err(XtaskError::msg(format!(
                "Gallery exited without flushing {}",
                saved_trace.display()
            )));
        }
        println!("Saved: {}", output.display());
    }
    Ok(())
}

impl Capture<'_> {
    pub(crate) fn wait(&self, process: &mut Child, fixture: &Path) -> Result<ExitStatus> {
        let samples = self.sample(process, fixture);
        let status = process.wait()?;
        samples?;
        let mut file = File::options().append(true).open(self.samples)?;
        write_sample(&mut file, json!({"mark":"exit", "status":status.code()}))?;
        Ok(status)
    }

    fn sample(&self, process: &mut Child, fixture: &Path) -> Result<()> {
        let mut output = BufWriter::new(File::create_new(self.samples)?);
        let pid = process.id();
        let expected = fixture.join("Gupi UI Gallery.app/Contents/MacOS/gupi-bin");
        let (numer, denom) = timebase()?;
        write_sample(
            &mut output,
            json!({"mark":"launch", "pid":pid, "timebase_numer":numer, "timebase_denom":denom}),
        )?;
        let mut verified = false;
        let mut origin = false;
        while process.try_wait()?.is_none() {
            if !verified && executable_path_matches(pid, &expected) {
                verified = true;
                println!("Verified Gallery PID {pid}: {}", expected.display());
            }
            if !origin && let Ok(metadata) = self.trace.metadata() {
                write_sample(
                    &mut output,
                    json!({"mark":"trace_file_created", "origin_ns":wall_ns(metadata.created()?)?}),
                )?;
                origin = true;
            }
            match cpu_ticks(pid) {
                Ok((user, system)) => write_sample(
                    &mut output,
                    json!({"mark":"cpu", "user_ticks":user, "system_ticks":system}),
                )?,
                Err(error) if error.raw_os_error() == Some(libc::ESRCH) => {}
                Err(error) => write_sample(
                    &mut output,
                    json!({"mark":"sample_error", "error":error.to_string()}),
                )?,
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        if !verified {
            return Err(XtaskError::msg(
                "The isolated Gallery executable was not observed",
            ));
        }
        Ok(())
    }
}

fn write_sample(output: &mut impl Write, mut sample: Value) -> Result<()> {
    sample["wall_ns"] = wall_ns(SystemTime::now())?.into();
    writeln!(output, "{sample}")?;
    output.flush()?;
    Ok(())
}

fn wall_ns(time: SystemTime) -> Result<u64> {
    time.duration_since(UNIX_EPOCH)?
        .as_nanos()
        .try_into()
        .map_err(|_| XtaskError::msg("Timestamp cannot be represented in nanoseconds"))
}

pub(super) fn timebase() -> io::Result<(u32, u32)> {
    let mut info = mach2::mach_time::mach_timebase_info { numer: 0, denom: 0 };
    // SAFETY: points to writable storage of the exact type requested by Mach.
    let status = unsafe { mach2::mach_time::mach_timebase_info(&mut info) };
    if status != 0 || info.denom == 0 {
        return Err(io::Error::other(format!(
            "mach_timebase_info failed: {status}"
        )));
    }
    Ok((info.numer, info.denom))
}

fn cpu_ticks(pid: u32) -> io::Result<(u64, u64)> {
    let mut info = std::mem::MaybeUninit::<libc::rusage_info_v0>::uninit();
    // SAFETY: RUSAGE_INFO_V0 writes exactly rusage_info_v0 on success.
    let status = unsafe {
        libc::proc_pid_rusage(
            pid as libc::c_int,
            libc::RUSAGE_INFO_V0,
            info.as_mut_ptr().cast(),
        )
    };
    if status != 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: proc_pid_rusage succeeded and initialized info.
    let info = unsafe { info.assume_init() };
    Ok((info.ri_user_time, info.ri_system_time))
}

fn executable_path_matches(pid: u32, expected: &Path) -> bool {
    let mut bytes = [0u8; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
    // SAFETY: supplies a live writable byte buffer of the stated length.
    let length = unsafe {
        libc::proc_pidpath(
            pid as libc::c_int,
            bytes.as_mut_ptr().cast(),
            bytes.len() as u32,
        )
    };
    if length <= 0 {
        return false;
    }
    let path = &bytes[..length as usize];
    Path::new(OsStr::from_bytes(path.strip_suffix(b"\0").unwrap_or(path))) == expected
}
