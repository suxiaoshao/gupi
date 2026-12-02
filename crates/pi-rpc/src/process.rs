use std::io;
use tokio::process::{Child, Command};

#[cfg(unix)]
mod unix;

pub(crate) struct Tree {
    #[cfg(unix)]
    group: i32,
    #[cfg(windows)]
    job: crate::windows_job::Job,
}

impl Tree {
    pub(crate) fn spawn(command: &mut Command) -> io::Result<(Child, Self)> {
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt as _;
            command.as_std_mut().process_group(0);
            let child = command.spawn()?;
            let group = child
                .id()
                .and_then(|id| i32::try_from(id).ok())
                .ok_or_else(|| io::Error::other("Pi did not provide a process group"))?;
            Ok((child, Self { group }))
        }
        #[cfg(windows)]
        {
            use windows_sys::Win32::System::Threading::{CREATE_NO_WINDOW, CREATE_SUSPENDED};
            // Assign the job before Pi can start any descendants.
            command.creation_flags(CREATE_NO_WINDOW | CREATE_SUSPENDED);
            let job = crate::windows_job::Job::new(false)?;
            let child = command.spawn()?;
            job.attach_and_resume(&child)?;
            Ok((child, Self { job }))
        }
    }

    pub(crate) async fn terminate(&self, child: Option<u32>) {
        #[cfg(unix)]
        {
            let group = self.group;
            if child == Some(group as u32) {
                let _ = tokio::task::spawn_blocking(move || unix::terminate(group)).await;
            }
        }
        #[cfg(windows)]
        {
            let _ = child;
            self.job.terminate();
        }
    }
}
