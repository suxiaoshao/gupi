//! Debian binary package writer (`dpkg-deb` format 2.0): an `ar` archive holding
//! `debian-binary`, `control.tar.gz` and `data.tar.gz`.
//!
//! Keeps the layout and control fields of the packages Gupi already ships, so an
//! installed package upgrades in place.

use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use flate2::{Compression, write::GzEncoder};

use crate::error::{Result, XtaskError};

#[derive(Debug)]
pub(crate) struct DebControl {
    pub(crate) package: String,
    pub(crate) version: String,
    pub(crate) architecture: String,
    pub(crate) maintainer: String,
    pub(crate) priority: String,
    pub(crate) depends: Vec<String>,
    pub(crate) description: String,
    pub(crate) long_description: Option<String>,
}

#[derive(Debug)]
pub(crate) enum DebSource {
    File(PathBuf),
    Bytes(Vec<u8>),
}

#[derive(Debug)]
pub(crate) struct DebFile {
    /// Install path relative to `/`, without a leading slash.
    pub(crate) path: String,
    pub(crate) source: DebSource,
    pub(crate) mode: u32,
}

impl DebFile {
    pub(crate) fn file(path: impl Into<String>, source: impl Into<PathBuf>, mode: u32) -> Self {
        Self {
            path: path.into(),
            source: DebSource::File(source.into()),
            mode,
        }
    }

    pub(crate) fn bytes(path: impl Into<String>, contents: impl Into<Vec<u8>>) -> Self {
        Self {
            path: path.into(),
            source: DebSource::Bytes(contents.into()),
            mode: 0o644,
        }
    }

    fn contents(&self) -> Result<Vec<u8>> {
        match &self.source {
            DebSource::File(path) => fs::read(path).map_err(|err| {
                XtaskError::msg(format!("failed to read {}: {err}", path.display()))
            }),
            DebSource::Bytes(bytes) => Ok(bytes.clone()),
        }
    }
}

/// Writes `output`. File timestamps use `mtime` (seconds since the epoch); owners are root.
pub(crate) fn write_deb(
    output: &Path,
    control: &DebControl,
    files: &[DebFile],
    mtime: u64,
) -> Result<()> {
    validate(control, files)?;
    let mut contents = Vec::with_capacity(files.len());
    for file in files {
        contents.push(file.contents()?);
    }

    let data = data_archive(files, &contents, mtime)?;
    let installed_kib = contents.iter().map(|bytes| bytes.len() as u64).sum::<u64>() / 1024;
    let control_file = control_text(control, installed_kib);
    let md5sums: String = files
        .iter()
        .zip(&contents)
        .map(|(file, bytes)| format!("{:x}  {}\n", md5::compute(bytes), file.path))
        .collect();
    let control_archive = gzip_tar(|builder| {
        append_bytes(builder, "control", control_file.as_bytes(), 0o644, mtime)?;
        append_bytes(builder, "md5sums", md5sums.as_bytes(), 0o644, mtime)
    })?;

    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut archive = ar::Builder::new(BufWriter::new(File::create(output)?));
    for (name, bytes) in [
        ("debian-binary", b"2.0\n".as_slice()),
        ("control.tar.gz", &control_archive),
        ("data.tar.gz", &data),
    ] {
        let mut header = ar::Header::new(name.as_bytes().to_vec(), bytes.len() as u64);
        header.set_mode(0o100644);
        header.set_mtime(mtime);
        archive.append(&header, bytes)?;
    }
    archive.into_inner()?.flush()?;
    Ok(())
}

fn validate(control: &DebControl, files: &[DebFile]) -> Result<()> {
    let fields = [
        &control.package,
        &control.version,
        &control.architecture,
        &control.maintainer,
        &control.priority,
        &control.description,
    ];
    if fields
        .iter()
        .any(|value| value.trim().is_empty() || value.contains(['\r', '\n', '\0']))
        || control
            .depends
            .iter()
            .any(|dep| dep.trim().is_empty() || dep.contains(['\r', '\n', '\0', ',']))
    {
        return Err(XtaskError::msg("invalid Debian control field"));
    }
    let mut seen = BTreeSet::new();
    for file in files {
        if file
            .path
            .split('/')
            .any(|part| matches!(part, "" | "." | ".."))
            || file.path.contains(['\\', ':'])
            || file
                .path
                .chars()
                .any(|ch| ch.is_control() || ch.is_whitespace())
        {
            return Err(XtaskError::msg(format!(
                "invalid package path {:?}",
                file.path
            )));
        }
        if !seen.insert(file.path.as_str()) {
            return Err(XtaskError::msg(format!(
                "duplicate package path {}",
                file.path
            )));
        }
    }
    Ok(())
}

fn control_text(control: &DebControl, installed_kib: u64) -> String {
    let mut text = format!(
        "Package: {}\nVersion: {}\nArchitecture: {}\nInstalled-Size: {installed_kib}\nMaintainer: {}\nPriority: {}\n",
        control.package,
        control.version,
        control.architecture,
        control.maintainer,
        control.priority
    );
    if !control.depends.is_empty() {
        text.push_str(&format!("Depends: {}\n", control.depends.join(", ")));
    }
    text.push_str(&format!("Description: {}\n", control.description));
    if let Some(long) = &control.long_description {
        for line in long.lines() {
            let line = line.trim_end();
            text.push_str(if line.is_empty() { " .\n" } else { " " });
            if !line.is_empty() {
                text.push_str(line);
                text.push('\n');
            }
        }
    }
    text
}

fn data_archive(files: &[DebFile], contents: &[Vec<u8>], mtime: u64) -> Result<Vec<u8>> {
    // Every parent directory gets its own entry, as dpkg-deb would produce.
    let directories: BTreeSet<String> = files
        .iter()
        .flat_map(|file| {
            Path::new(&file.path)
                .ancestors()
                .skip(1)
                .filter(|dir| !dir.as_os_str().is_empty())
                .map(|dir| dir.to_string_lossy().into_owned())
                .collect::<Vec<_>>()
        })
        .collect();
    let mut order: Vec<usize> = (0..files.len()).collect();
    order.sort_by(|a, b| files[*a].path.cmp(&files[*b].path));
    gzip_tar(|builder| {
        for directory in &directories {
            let mut header = tar::Header::new_gnu();
            header.set_entry_type(tar::EntryType::Directory);
            header.set_mode(0o755);
            header.set_size(0);
            header.set_mtime(mtime);
            header.set_uid(0);
            header.set_gid(0);
            builder.append_data(&mut header, format!("{directory}/"), std::io::empty())?;
        }
        for index in order {
            append_bytes(
                builder,
                &files[index].path,
                &contents[index],
                files[index].mode,
                mtime,
            )?;
        }
        Ok(())
    })
}

fn append_bytes(
    builder: &mut tar::Builder<GzEncoder<Vec<u8>>>,
    path: &str,
    bytes: &[u8],
    mode: u32,
    mtime: u64,
) -> Result<()> {
    let mut header = tar::Header::new_gnu();
    header.set_entry_type(tar::EntryType::Regular);
    header.set_mode(mode);
    header.set_size(bytes.len() as u64);
    header.set_mtime(mtime);
    header.set_uid(0);
    header.set_gid(0);
    builder.append_data(&mut header, path, bytes)?;
    Ok(())
}

fn gzip_tar(
    fill: impl FnOnce(&mut tar::Builder<GzEncoder<Vec<u8>>>) -> Result<()>,
) -> Result<Vec<u8>> {
    let mut builder = tar::Builder::new(GzEncoder::new(Vec::new(), Compression::default()));
    builder.mode(tar::HeaderMode::Deterministic);
    fill(&mut builder)?;
    Ok(builder.into_inner()?.finish()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    fn control() -> DebControl {
        DebControl {
            package: "gupi".into(),
            version: "1.2.3".into(),
            architecture: "amd64".into(),
            maintainer: "Example <dev@example.com>".into(),
            priority: "optional".into(),
            depends: vec!["libc6 (>= 2.35)".into(), "libvulkan1".into()],
            description: "Short".into(),
            long_description: Some("First paragraph.\n\nSecond paragraph.".into()),
        }
    }

    fn members(deb: &Path) -> Vec<(String, Vec<u8>)> {
        let mut archive = ar::Archive::new(File::open(deb).unwrap());
        let mut members = Vec::new();
        while let Some(entry) = archive.next_entry() {
            let mut entry = entry.unwrap();
            let name = String::from_utf8(entry.header().identifier().to_vec()).unwrap();
            let mut bytes = Vec::new();
            entry.read_to_end(&mut bytes).unwrap();
            members.push((name, bytes));
        }
        members
    }

    fn entries(gzip_tar: &[u8]) -> Vec<(String, u32, Vec<u8>)> {
        let mut archive = tar::Archive::new(flate2::read::GzDecoder::new(gzip_tar));
        archive
            .entries()
            .unwrap()
            .map(|entry| {
                let mut entry = entry.unwrap();
                let path = entry.path().unwrap().to_string_lossy().into_owned();
                let mode = entry.header().mode().unwrap();
                let mut bytes = Vec::new();
                entry.read_to_end(&mut bytes).unwrap();
                (path, mode, bytes)
            })
            .collect()
    }

    #[test]
    fn package_has_dpkg_members_control_md5sums_and_every_parent_directory() {
        let dir = tempfile::tempdir().unwrap();
        let binary = dir.path().join("gupi");
        fs::write(&binary, vec![7u8; 4096]).unwrap();
        let deb = dir.path().join("out/gupi.deb");
        write_deb(
            &deb,
            &control(),
            &[
                DebFile::file("usr/bin/gupi", &binary, 0o755),
                DebFile::bytes("usr/share/applications/Gupi.desktop", "[Desktop Entry]\n"),
            ],
            1_700_000_000,
        )
        .unwrap();

        let members = members(&deb);
        let names: Vec<&str> = members.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, ["debian-binary", "control.tar.gz", "data.tar.gz"]);
        assert_eq!(members[0].1, b"2.0\n");

        let control = entries(&members[1].1);
        let text = String::from_utf8(control[0].2.clone()).unwrap();
        assert_eq!(
            text,
            "Package: gupi\nVersion: 1.2.3\nArchitecture: amd64\nInstalled-Size: 4\nMaintainer: Example <dev@example.com>\nPriority: optional\nDepends: libc6 (>= 2.35), libvulkan1\nDescription: Short\n First paragraph.\n .\n Second paragraph.\n"
        );
        let md5sums = String::from_utf8(control[1].2.clone()).unwrap();
        assert!(md5sums.contains(&format!(
            "{:x}  usr/bin/gupi\n",
            md5::compute(vec![7u8; 4096])
        )));

        let data = entries(&members[2].1);
        let listed: Vec<(&str, u32)> = data
            .iter()
            .map(|(path, mode, _)| (path.as_str(), *mode))
            .collect();
        assert_eq!(
            listed,
            [
                ("usr/", 0o755),
                ("usr/bin/", 0o755),
                ("usr/share/", 0o755),
                ("usr/share/applications/", 0o755),
                ("usr/bin/gupi", 0o755),
                ("usr/share/applications/Gupi.desktop", 0o644),
            ]
        );
    }

    #[test]
    fn unsafe_or_duplicate_paths_and_multiline_fields_are_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let deb = dir.path().join("x.deb");
        for path in ["/usr/bin/gupi", "usr/../etc/passwd", "", "usr/bin/a b"] {
            assert!(write_deb(&deb, &control(), &[DebFile::bytes(path, "x")], 0).is_err());
        }
        let twice = [DebFile::bytes("usr/a", "x"), DebFile::bytes("usr/a", "y")];
        assert!(write_deb(&deb, &control(), &twice, 0).is_err());
        let mut bad = control();
        bad.description = "two\nlines".into();
        assert!(write_deb(&deb, &bad, &[DebFile::bytes("usr/a", "x")], 0).is_err());
    }
}
