//! Windows MSIs from `build-assets/wix/gupi.wxs`, one per culture, with WiX Toolset 7
//! (#167). The upgrade identity lives in that file; `release compare-msi` checks it.

use std::ffi::OsString;
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use tracing::info;

use super::common::installed_resources;
use super::settings::{BundleLocalization, BundleSettings};
use crate::cmd::run_cmd_program_os;
use crate::error::{Result, XtaskError};

/// WiX's own command-line installer: wix.exe runs on the .NET Framework that ships with
/// Windows and carries the UI extension, so no .NET SDK or NuGet feed is involved.
const WIX_VERSION: &str = "7.0.1";
const WIX_INSTALLER: &str =
    "https://github.com/wixtoolset/wix/releases/download/v7.0.1/wix-cli-x64.msi";
const WIX_INSTALLER_SHA256: &str =
    "93673c89ab33b1fd3f07ad5e609b7cae694bd716b2914259b61a41c02303b64c";

pub(crate) struct MsiBuild<'a> {
    pub project_dir: &'a Path,
    /// Staging directory that holds the release executable.
    pub out_dir: &'a Path,
    pub executable: &'a Path,
    pub product_name: &'a str,
    pub version: &'a str,
    pub icon: &'a Path,
    pub localizations: &'a [BundleLocalization],
    /// OSMF EULA id (`wix7`) the person running the build accepts; see docs/releasing.md.
    pub accept_eula: Option<&'a str>,
}

impl MsiBuild<'_> {
    pub(super) fn run(&self, bundle: &BundleSettings, wix: &WixToolset) -> Result<Vec<PathBuf>> {
        let work = self.out_dir.join("msi");
        if work.exists() {
            fs::remove_dir_all(&work)?;
        }
        let payload = work.join("payload");
        fs::create_dir_all(&payload)?;
        for (source, destination) in installed_resources(bundle) {
            let target = payload.join(destination);
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(source, &target)?;
        }

        let source = self.project_dir.join("build-assets/wix/gupi.wxs");
        let mut msis = Vec::new();
        for localization in self.localizations {
            let culture = localization.wix_language;
            let msi = work.join(format!(
                "{}_{}_x64_{culture}.msi",
                self.product_name, self.version
            ));
            let mut args: Vec<OsString> = vec![
                "build".into(),
                source.clone().into(),
                "-arch".into(),
                "x64".into(),
                "-culture".into(),
                culture.into(),
            ];
            if culture != "en-US" {
                // WiX UI strings a culture lacks fall back to English.
                args.extend(["-culture".into(), "en-US".into()]);
            }
            args.extend([
                "-loc".into(),
                self.project_dir
                    .join("build-assets/locales/wix")
                    .join(localization.wix_locale_file)
                    .into(),
                "-ext".into(),
                wix.ui_extension.clone().into(),
                "-d".into(),
                format!("Version={}", self.version).into(),
                "-d".into(),
                define("MainExe", self.executable),
                "-d".into(),
                define("PayloadDir", &payload),
                "-d".into(),
                define("IconFile", self.icon),
                "-intermediatefolder".into(),
                work.join(format!("obj-{culture}")).into(),
                "-pdbtype".into(),
                "none".into(),
                "-o".into(),
                msi.clone().into(),
            ]);
            if let Some(eula) = self.accept_eula {
                args.extend(["-acceptEula".into(), eula.into()]);
            }
            info!(culture, "running WiX {WIX_VERSION}");
            let args: Vec<_> = args.iter().map(OsString::as_os_str).collect();
            run_cmd_program_os(wix.exe.as_os_str(), &args, None)?;
            msis.push(msi);
        }
        Ok(msis)
    }
}

fn define(name: &str, path: &Path) -> OsString {
    let mut value = OsString::from(format!("{name}="));
    value.push(path);
    value
}

pub(super) struct WixToolset {
    exe: PathBuf,
    ui_extension: PathBuf,
}

pub(super) fn prepare_wix(target_root: &Path) -> Result<WixToolset> {
    // msiexec needs DOS path separators even when Cargo was given target/native.
    let cache = std::path::absolute(target_root.join("wix"))?;
    let installer = crate::updater::pinned_download(&cache, WIX_INSTALLER, WIX_INSTALLER_SHA256)?;
    let image = cache.join(WIX_VERSION);
    let toolset = WixToolset {
        exe: image.join("PFiles64/WiX Toolset v7.0/bin/wix.exe"),
        ui_extension: image
            .join("CFiles64/WixToolset/extensions/WixToolset.UI.wixext")
            .join(WIX_VERSION)
            .join("wixext7/WixToolset.UI.wixext.dll"),
    };
    let marker = image.join(".verified");
    if !fs::read_to_string(&marker).is_ok_and(|hash| hash == WIX_INSTALLER_SHA256)
        || !toolset.exe.is_file()
        || !toolset.ui_extension.is_file()
    {
        if image.exists() {
            fs::remove_dir_all(&image)?;
        }
        fs::create_dir_all(&image)?;
        // An administrative install only unpacks the package into TARGETDIR; it
        // registers nothing and leaves any installed WiX alone.
        let mut target = OsString::from("TARGETDIR=\"");
        target.push(&image);
        target.push("\"");
        info!(installer = %installer.display(), "extracting WiX {WIX_VERSION} with msiexec /a");
        let status = Command::new("msiexec.exe")
            .arg("/a")
            .arg(&installer)
            .arg("/qn")
            .arg("/L*v")
            .arg(cache.join(format!("wix-{WIX_VERSION}-admin.log")))
            // msiexec parses property quotes itself; keep them out of CRT escaping.
            .raw_arg(target)
            .status()?;
        if !status.success() {
            return Err(XtaskError::msg(format!(
                "msiexec /a {} failed with {status}; see {}",
                installer.display(),
                cache.display()
            )));
        }
        if !toolset.exe.is_file() || !toolset.ui_extension.is_file() {
            return Err(XtaskError::msg(format!(
                "WiX administrative image lacks the CLI or UI extension in {}",
                image.display()
            )));
        }
        fs::write(marker, WIX_INSTALLER_SHA256)?;
    }
    Ok(toolset)
}
