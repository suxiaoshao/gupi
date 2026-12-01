use std::ffi::OsStr;
use std::fs::File;
use std::fs::OpenOptions;
use std::io;
use std::io::Read;
use std::io::Seek;
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::path::Component;
use std::path::Path;
use std::path::PathBuf;
use std::path::Prefix;
use windows_sys::Win32::Storage::FileSystem::{
    FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT,
    FILE_LIST_DIRECTORY, FILE_READ_ATTRIBUTES, FILE_SHARE_READ, FILE_SHARE_WRITE,
};

struct LockedDirectory {
    path: PathBuf,
    _ancestors: Vec<File>,
}

impl LockedDirectory {
    fn open(path: &Path) -> io::Result<Self> {
        let mut components = path.components();
        if !matches!(
            components.next(),
            Some(Component::Prefix(prefix))
                if matches!(prefix.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_))
        ) || components.next() != Some(Component::RootDir)
            || components.any(|component| !matches!(component, Component::Normal(_)))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "update paths must be absolute local drive paths",
            ));
        }

        let ancestors: Vec<_> = path.ancestors().filter(|path| path.has_root()).collect();
        let mut handles = Vec::with_capacity(ancestors.len());
        for ancestor in ancestors.into_iter().rev() {
            // A file handle alone does not pin its containing pathname.
            let handle = OpenOptions::new()
                .access_mode(FILE_LIST_DIRECTORY | FILE_READ_ATTRIBUTES)
                .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
                .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
                .open(ancestor)?;
            let metadata = handle.metadata()?;
            if !metadata.is_dir() || metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
            {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "invalid update directory",
                ));
            }
            handles.push(handle);
        }

        Ok(Self {
            path: path.to_path_buf(),
            _ancestors: handles,
        })
    }

    fn read_file(self, filename: &OsStr) -> io::Result<LockedFile> {
        let path = self.path.join(filename);
        let file = OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_READ)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(&path)?;
        let metadata = file.metadata()?;
        if !metadata.is_file() || metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid update file",
            ));
        }
        Ok(LockedFile {
            file,
            path,
            _directory: self,
        })
    }
}

pub(super) struct LockedFile {
    pub(super) file: File,
    pub(super) path: PathBuf,
    _directory: LockedDirectory,
}

impl LockedFile {
    pub(super) fn open(path: &Path) -> io::Result<Self> {
        let (directory, filename) = split(path)?;
        LockedDirectory::open(directory)?.read_file(filename)
    }
}

fn split(path: &Path) -> io::Result<(&Path, &OsStr)> {
    path.parent()
        .zip(path.file_name())
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "missing update file name"))
}

fn write_new(path: &Path, mut source: impl Read) -> io::Result<()> {
    let mut destination = OpenOptions::new()
        .write(true)
        .create_new(true)
        .share_mode(0)
        .open(path)?;
    io::copy(&mut source, &mut destination)?;
    Ok(())
}

pub(super) fn stage_installer(source: &Path, destination: &Path) -> io::Result<()> {
    let mut source = LockedFile::open(source)?;
    let (directory, filename) = split(destination)?;
    let directory = LockedDirectory::open(directory)?;
    write_new(&directory.path.join(filename), &mut source.file)
}

pub(super) fn stage_helper(source: &Path, destination: &Path) -> io::Result<LockedFile> {
    // Trust starts at the installed directory, with user-writable custom
    // installations outside this handoff's protection.
    let mut installed = LockedFile::open(source)?;
    let (directory, filename) = split(destination)?;
    let directory = LockedDirectory::open(directory)?;
    write_new(&directory.path.join(filename), &mut installed.file)?;
    let mut staged = directory.read_file(filename)?;
    installed.file.rewind()?;
    verify_copy(&mut installed.file, &mut staged.file)?;
    Ok(staged)
}

fn verify_copy(installed: &mut File, staged: &mut File) -> io::Result<()> {
    let mut remaining = installed.metadata()?.len();
    let mismatch = || {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "update helper copy does not match installation",
        )
    };
    if staged.metadata()?.len() != remaining {
        return Err(mismatch());
    }
    let mut source = [0; 8192];
    let mut copy = [0; 8192];
    while remaining > 0 {
        let count = remaining.min(source.len() as u64) as usize;
        installed.read_exact(&mut source[..count])?;
        staged.read_exact(&mut copy[..count])?;
        if source[..count] != copy[..count] {
            return Err(mismatch());
        }
        remaining -= count as u64;
    }
    Ok(())
}
