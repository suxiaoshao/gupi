//! Unsigned macOS `.app` skeleton: Info.plist, executable, icon and resources.
//!
//! Sparkle, the Liquid Glass icon, signing, notarization and the ZIP/DMG exports
//! modify this bundle afterwards in `macos.rs`. Keys, key order, file names and
//! the icns entries follow the tauri-bundler 2.10 output shipped through v0.1.15,
//! so the bundle bytes stay the same after the switch (#167).

use std::collections::HashMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Component, Path, PathBuf};

use tauri_bundler::{AppCategory, BundleSettings, PackageSettings};

use crate::bundle::settings::BundleLocalization;
use crate::error::{Result, XtaskError};

/// Metadata written to `Contents/Info.plist`.
pub(crate) struct AppSpec<'a> {
    pub(crate) product_name: &'a str,
    pub(crate) executable: &'a str,
    pub(crate) identifier: &'a str,
    pub(crate) version: &'a str,
    /// `LSApplicationCategoryType`, e.g. `public.app-category.developer-tools`.
    pub(crate) category: Option<&'a str>,
    pub(crate) minimum_system_version: &'a str,
    pub(crate) localizations: &'a [BundleLocalization],
}

/// `(pixel size, density)` per icns entry, in the order tauri-bundler added them
/// from the generated iconset; the order determines the file layout.
const ICNS_ENTRIES: [(u32, u32); 7] = [
    (256, 1),
    (32, 1),
    (128, 1),
    (256, 2),
    (512, 2),
    (512, 1),
    (1024, 2),
];

/// Builds Gupi's app from the manifest bundle settings into `bundle_dir`.
pub(crate) fn bundle_app(
    package: &PackageSettings,
    bundle: &BundleSettings,
    localizations: &[BundleLocalization],
    binary: &Path,
    icon_source: &Path,
    minimum_system_version: &str,
    bundle_dir: &Path,
) -> Result<PathBuf> {
    // The previous bundler turned these into CFBundleURLTypes; refuse rather than drop them.
    if bundle.deep_link_protocols.is_some() {
        return Err(XtaskError::msg(
            "deep link protocols are not supported by the macOS app writer",
        ));
    }
    let identifier = bundle
        .identifier
        .as_deref()
        .ok_or_else(|| XtaskError::msg("bundle identifier is required"))?;
    let executable = binary
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| XtaskError::msg("app executable needs a UTF-8 file name"))?;
    let spec = AppSpec {
        product_name: &package.product_name,
        executable,
        identifier,
        version: &package.version,
        category: bundle
            .category
            .map(AppCategory::macos_application_category_type),
        minimum_system_version,
        localizations,
    };
    let no_resources = HashMap::new();
    write_app(
        &spec,
        binary,
        icon_source,
        bundle.resources_map.as_ref().unwrap_or(&no_resources),
        bundle_dir,
    )
}

/// Writes `<bundle_dir>/<product>.app` and returns its path.
///
/// `resources` maps source files to paths below `Contents/Resources`.
pub(crate) fn write_app(
    spec: &AppSpec<'_>,
    binary: &Path,
    icon_source: &Path,
    resources: &HashMap<String, String>,
    bundle_dir: &Path,
) -> Result<PathBuf> {
    let app = bundle_dir.join(format!("{}.app", spec.product_name));
    if app.exists() {
        fs::remove_dir_all(&app)?;
    }
    fs::create_dir_all(bundle_dir)?;
    let contents = app.join("Contents");
    let resources_dir = contents.join("Resources");
    for directory in [&app, &contents, &contents.join("MacOS"), &resources_dir] {
        create_dir(directory)?;
    }

    install_file(binary, &contents.join("MacOS").join(spec.executable), 0o755)?;
    write_icns(
        icon_source,
        &resources_dir.join(format!("{}.icns", spec.product_name)),
    )?;
    let mut resources: Vec<_> = resources.iter().collect();
    resources.sort_by(|left, right| left.1.cmp(right.1));
    for (source, destination) in resources {
        let relative = Path::new(destination);
        if relative.as_os_str().is_empty()
            || !relative
                .components()
                .all(|part| matches!(part, Component::Normal(_)))
        {
            return Err(XtaskError::msg(format!(
                "bundle resource must stay inside Contents/Resources: {destination}"
            )));
        }
        let target = resources_dir.join(relative);
        let mut directory = resources_dir.clone();
        for part in relative.parent().into_iter().flat_map(Path::components) {
            directory.push(part);
            create_dir(&directory)?;
        }
        install_file(Path::new(source), &target, 0o644)?;
    }

    let plist = contents.join("Info.plist");
    plist::Value::Dictionary(info_plist(spec)).to_file_xml(&plist)?;
    fs::set_permissions(&plist, fs::Permissions::from_mode(0o644))?;
    Ok(app)
}

fn info_plist(spec: &AppSpec<'_>) -> plist::Dictionary {
    let mut dict = plist::Dictionary::new();
    let mut set = |key: &str, value: plist::Value| {
        dict.insert(key.to_owned(), value);
    };
    set("CFBundleDevelopmentRegion", "en".into());
    set("CFBundleDisplayName", spec.product_name.into());
    set("CFBundleExecutable", spec.executable.into());
    set("CFBundleIdentifier", spec.identifier.into());
    set("CFBundleInfoDictionaryVersion", "6.0".into());
    set("CFBundleName", spec.product_name.into());
    set("CFBundlePackageType", "APPL".into());
    // Sparkle compares CFBundleVersion; both stay the release version.
    set("CFBundleShortVersionString", spec.version.into());
    set("CFBundleVersion", spec.version.into());
    set("CSResourcesFileMapped", true.into());
    if let Some(category) = spec.category {
        set("LSApplicationCategoryType", category.into());
    }
    set("LSMinimumSystemVersion", spec.minimum_system_version.into());
    set(
        "CFBundleIconFile",
        format!("{}.icns", spec.product_name).into(),
    );
    set("LSRequiresCarbon", true.into());
    set("NSHighResolutionCapable", true.into());
    set("CFBundleAllowMixedLocalizations", true.into());
    set(
        "CFBundleLocalizations",
        plist::Value::Array(
            spec.localizations
                .iter()
                .map(|localization| localization.bundle_locale_tag.into())
                .collect(),
        ),
    );
    dict
}

/// Adds the Sparkle configuration; `target` selects the per-architecture feed.
pub(crate) fn insert_updater_keys(dict: &mut plist::Dictionary, public_key: &str, target: &str) {
    dict.insert("SUPublicEDKey".into(), public_key.into());
    let arch = target.split('-').next().unwrap_or(target);
    dict.insert(
        "SUFeedURL".into(),
        format!(
            "https://github.com/suxiaoshao/gupi/releases/latest/download/appcast-macos-{arch}.xml"
        )
        .into(),
    );
    // Gupi owns the update schedule and prompts; Sparkle only installs.
    for name in [
        "SUEnableAutomaticChecks",
        "SUAutomaticallyUpdate",
        "SUAllowsAutomaticUpdates",
        "SUSendProfileInfo",
        "SUShowReleaseNotes",
    ] {
        dict.insert(name.into(), false.into());
    }
}

fn write_icns(source: &Path, destination: &Path) -> Result<()> {
    let image = image::open(source).map_err(|err| {
        XtaskError::msg(format!("failed to open icon {}: {err}", source.display()))
    })?;
    let mut family = icns::IconFamily::new();
    for (size, density) in ICNS_ENTRIES {
        let icon_type = icns::IconType::from_pixel_size_and_density(size, size, density)
            .expect("ICNS_ENTRIES lists supported icon types");
        let resized = image
            .resize_exact(size, size, image::imageops::FilterType::Lanczos3)
            .to_rgba8();
        let entry =
            icns::Image::from_data(icns::PixelFormat::RGBA, size, size, resized.into_raw())?;
        family.add_icon_with_type(&entry, icon_type)?;
    }
    let file = fs::File::create(destination)?;
    family.write(file)?;
    fs::set_permissions(destination, fs::Permissions::from_mode(0o644))?;
    Ok(())
}

/// Creates one directory level with the same mode on every host umask.
fn create_dir(path: &Path) -> Result<()> {
    if !path.is_dir() {
        fs::create_dir(path)?;
    }
    fs::set_permissions(path, fs::Permissions::from_mode(0o755))?;
    Ok(())
}

fn install_file(source: &Path, destination: &Path, mode: u32) -> Result<()> {
    if !source.is_file() {
        return Err(XtaskError::msg(format!(
            "bundle input {} is not a file",
            source.display()
        )));
    }
    fs::copy(source, destination).map_err(|err| {
        XtaskError::msg(format!(
            "failed to copy {} to {}: {err}",
            source.display(),
            destination.display()
        ))
    })?;
    fs::set_permissions(destination, fs::Permissions::from_mode(mode))?;
    Ok(())
}

#[cfg(test)]
mod tests;
