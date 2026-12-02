use std::path::{Path, PathBuf};
#[cfg(target_os = "linux")]
use std::{fs, process::Command};

use crate::error::{Result, XtaskError};
use tauri_bundler::{BundleSettings, PackageSettings};

use super::deb::{DebControl, DebFile, write_deb};

#[cfg(target_os = "linux")]
pub(crate) fn deb_dependencies(
    out_dir: &Path,
    binary_name: &str,
    declared: Option<Vec<String>>,
) -> Result<Vec<String>> {
    let binary = out_dir.join(binary_name);
    for args in [vec!["-l"], vec!["-d"]] {
        let output = Command::new("readelf").args(args).arg(&binary).output()?;
        if !output.status.success() {
            return Err(XtaskError::msg(
                "readelf failed to inspect the Linux binary",
            ));
        }
        if String::from_utf8_lossy(&output.stdout).contains("/nix/store/") {
            return Err(XtaskError::msg(
                "Linux release binaries must use native system libraries; build outside Nix to remove /nix/store interpreter/RPATH dependencies",
            ));
        }
    }

    // dpkg-shlibdeps needs a source control file, even for stdout-only output.
    let debian = out_dir.join("debian");
    fs::create_dir_all(&debian)?;
    fs::write(
        debian.join("control"),
        "Source: gupi\nSection: devel\nPriority: optional\nMaintainer: Sushao <48886207+suxiaoshao@users.noreply.github.com>\n\nPackage: gupi\nArchitecture: any\nDescription: A GPUI desktop host for Pi\n",
    )?;
    let output = Command::new("dpkg-shlibdeps")
        .args(["--ignore-missing-info", "-O"])
        .arg(&binary)
        .current_dir(out_dir)
        .output()?;
    if !output.status.success() {
        return Err(XtaskError::msg(format!(
            "dpkg-shlibdeps failed (install dpkg-dev and native library packages): {}",
            String::from_utf8_lossy(&output.stderr)
        )));
    }
    let mut depends = parse_shlib_dependencies(&String::from_utf8_lossy(&output.stdout))?;
    // These graphics libraries are loaded dynamically and invisible to shlibdeps.
    depends.extend([
        "libvulkan1".to_owned(),
        "libegl1".to_owned(),
        "libwayland-client0".to_owned(),
        "libwayland-egl1".to_owned(),
    ]);
    depends.extend(declared.unwrap_or_default());
    depends.sort();
    depends.dedup();
    Ok(depends)
}

/// Builds the deb with the same layout and control fields as the tauri-bundler packages
/// shipped up to 0.1.14, minus the macOS `.lproj` resources that leaked into them.
pub(crate) fn bundle_deb(
    out_dir: &Path,
    binary_name: &str,
    package: &PackageSettings,
    bundle: &BundleSettings,
    depends: Vec<String>,
    target: &str,
) -> Result<PathBuf> {
    if bundle
        .deep_link_protocols
        .as_ref()
        .is_some_and(|protocols| !protocols.is_empty())
    {
        return Err(XtaskError::msg(
            "deep link protocols are not supported by the deb writer",
        ));
    }
    let arch = match target.split('-').next() {
        Some("x86_64") => "amd64",
        Some("aarch64") => "arm64",
        _ => return Err(XtaskError::msg(format!("unsupported deb target {target}"))),
    };
    let product = &package.product_name;
    let mut files = vec![DebFile::file(
        format!("usr/bin/{binary_name}"),
        out_dir.join(binary_name),
        0o755,
    )];
    files.push(DebFile::bytes(
        format!("usr/share/applications/{product}.desktop"),
        desktop_entry(binary_name, product, bundle),
    ));
    files.extend(hicolor_icons(bundle, binary_name)?);
    let mut resources: Vec<(&String, &String)> = bundle
        .resources_map
        .iter()
        .flatten()
        .filter(|(_, destination)| {
            !destination
                .split(['/', '\\'])
                .next()
                .is_some_and(|first| first.ends_with(".lproj"))
        })
        .collect();
    resources.sort_by(|a, b| a.1.cmp(b.1));
    for (source, destination) in resources {
        files.push(DebFile::file(
            format!("usr/lib/{product}/{}", destination.replace('\\', "/")),
            source,
            0o644,
        ));
    }

    let maintainer = package
        .authors
        .as_ref()
        .filter(|authors| !authors.is_empty())
        .map(|authors| authors.join(", "))
        .or_else(|| bundle.publisher.clone())
        .ok_or_else(|| XtaskError::msg("deb needs package authors or a bundle publisher"))?;
    let control = DebControl {
        package: product.to_lowercase().replace([' ', '_'], "-"),
        version: package.version.clone(),
        architecture: arch.into(),
        maintainer,
        priority: "optional".into(),
        depends,
        description: bundle
            .short_description
            .clone()
            .unwrap_or_else(|| package.description.clone()),
        long_description: bundle.long_description.clone(),
    };
    let mtime = std::env::var("SOURCE_DATE_EPOCH")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or_else(|| {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|elapsed| elapsed.as_secs())
                .unwrap_or_default()
        });
    let output = out_dir
        .join("bundle/deb")
        .join(format!("{product}_{}_{arch}.deb", package.version));
    write_deb(&output, &control, &files, mtime)?;
    Ok(output)
}

fn desktop_entry(binary_name: &str, product: &str, bundle: &BundleSettings) -> String {
    let mut entry = String::from("[Desktop Entry]\n");
    if let Some(category) = bundle.category {
        entry.push_str(&format!(
            "Categories={}\n",
            category.freedesktop_categories()
        ));
    }
    if let Some(comment) = bundle
        .short_description
        .as_deref()
        .filter(|c| !c.is_empty())
    {
        entry.push_str(&format!("Comment={comment}\n"));
    }
    entry.push_str(&format!(
        "Exec={binary_name}\nStartupWMClass={binary_name}\nIcon={binary_name}\nName={product}\nTerminal=false\nType=Application\n"
    ));
    entry
}

/// One PNG per size; `@2x` sources keep tauri-bundler's `<pixels>x<pixels>@2` directories.
fn hicolor_icons(bundle: &BundleSettings, binary_name: &str) -> Result<Vec<DebFile>> {
    let mut icons = std::collections::BTreeMap::new();
    for icon in bundle.icon.iter().flatten() {
        let path = PathBuf::from(icon);
        if path.extension().and_then(|ext| ext.to_str()) != Some("png") {
            continue;
        }
        let (width, height) = image::image_dimensions(&path)
            .map_err(|err| XtaskError::msg(format!("failed to read {}: {err}", path.display())))?;
        let retina = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .is_some_and(|stem| stem.ends_with("@2x"));
        let size = format!("{width}x{height}{}", if retina { "@2" } else { "" });
        icons.entry(size).or_insert(path);
    }
    if icons.is_empty() {
        return Err(XtaskError::msg("no PNG icons for the deb"));
    }
    Ok(icons
        .into_iter()
        .map(|(size, path)| {
            DebFile::file(
                format!("usr/share/icons/hicolor/{size}/apps/{binary_name}.png"),
                path,
                0o644,
            )
        })
        .collect())
}

fn parse_shlib_dependencies(output: &str) -> Result<Vec<String>> {
    let value = output
        .lines()
        .find_map(|line| line.strip_prefix("shlibs:Depends="))
        .ok_or_else(|| XtaskError::msg("dpkg-shlibdeps did not report shlibs:Depends"))?;
    let dependencies = value
        .split(',')
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .collect::<Vec<_>>();
    if dependencies.is_empty() {
        return Err(XtaskError::msg(
            "dpkg-shlibdeps reported no runtime dependencies",
        ));
    }
    Ok(dependencies)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::io::Read as _;

    #[test]
    fn gupi_deb_contains_the_published_install_paths_and_runtime_dependencies() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let (package, mut bundle, _) =
            super::super::settings::read_bundle_settings(&root.join("Cargo.toml")).unwrap();
        let icons = super::super::common::prepare_bundle_icons(&root).unwrap();
        icons.apply_to_bundle_settings(&mut bundle);
        let staging = tempfile::tempdir().unwrap();
        fs::write(staging.path().join("gupi"), b"staged executable").unwrap();
        let depends = ["libc6 (>= 2.35)", "libvulkan1", "libwayland-client0"];
        let deb = bundle_deb(
            staging.path(),
            "gupi",
            &package,
            &bundle,
            depends.map(str::to_owned).to_vec(),
            "x86_64-unknown-linux-gnu",
        )
        .unwrap();
        assert!(deb.ends_with(format!("Gupi_{}_amd64.deb", package.version)));
        let mut archive = ar::Archive::new(fs::File::open(deb).unwrap());
        let member = |entry: ar::Entry<'_, fs::File>| {
            let mut tar = tar::Archive::new(flate2::read::GzDecoder::new(entry));
            tar.entries()
                .unwrap()
                .filter_map(|entry| {
                    let mut entry = entry.unwrap();
                    if !entry.header().entry_type().is_file() {
                        return None;
                    }
                    let path = entry.path().unwrap().to_string_lossy().into_owned();
                    let mode = entry.header().mode().unwrap();
                    let mut contents = Vec::new();
                    entry.read_to_end(&mut contents).unwrap();
                    Some((path, (mode, contents)))
                })
                .collect::<std::collections::BTreeMap<_, _>>()
        };
        let format = archive.next_entry().unwrap().unwrap();
        assert_eq!(format.header().identifier(), b"debian-binary");
        drop(format);
        let control = member(archive.next_entry().unwrap().unwrap());
        let control_text = std::str::from_utf8(&control["control"].1).unwrap();
        assert!(control_text.contains("Package: gupi\n"));
        assert!(control_text.contains("Architecture: amd64\n"));
        assert!(control_text.contains(&format!("Depends: {}\n", depends.join(", "))));
        let data = member(archive.next_entry().unwrap().unwrap());
        assert!(archive.next_entry().is_none());
        assert_eq!(data.len(), 10);
        assert_eq!(
            (data["usr/bin/gupi"].0, data["usr/bin/gupi"].1.as_slice()),
            (0o755, b"staged executable".as_slice())
        );
        assert!(
            std::str::from_utf8(&data["usr/share/applications/Gupi.desktop"].1)
                .unwrap()
                .contains("Categories=Development;\n")
        );
        assert!(data.contains_key("usr/lib/Gupi/THIRD_PARTY_NOTICES.md"));
        for size in [
            "32x32",
            "128x128",
            "256x256",
            "512x512",
            "256x256@2",
            "512x512@2",
            "1024x1024@2",
        ] {
            assert!(data.contains_key(&format!("usr/share/icons/hicolor/{size}/apps/gupi.png")));
        }
        let checksums = std::str::from_utf8(&control["md5sums"].1).unwrap();
        for (path, (_, data)) in &data {
            let expected = format!("{:x}  {path}", md5::compute(data));
            assert!(checksums.lines().any(|line| line == expected));
        }
    }

    #[test]
    fn deb_dependencies_retain_symbol_version_constraints() {
        let deps = parse_shlib_dependencies(
            "shlibs:Depends=libc6 (>= 2.35), libfontconfig1 (>= 2.12.6)\n",
        )
        .unwrap();
        assert_eq!(deps, ["libc6 (>= 2.35)", "libfontconfig1 (>= 2.12.6)"]);
        assert!(parse_shlib_dependencies("shlibs:Depends=\n").is_err());
        assert!(parse_shlib_dependencies("other:value=libc6\n").is_err());
    }
}
