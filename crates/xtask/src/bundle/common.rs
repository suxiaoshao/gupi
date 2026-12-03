use std::fs::{self, File};
use std::io::BufWriter;
use std::path::{Path, PathBuf};

use super::settings::BundleSettings;
use crate::error::{Result, XtaskError};
use image::codecs::ico::{IcoEncoder, IcoFrame};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum BundleIconOutputKind {
    WindowsIco,
    MacOsIconset,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct BundleIconOutput {
    relative_path: &'static str,
    kind: BundleIconOutputKind,
}

const BUNDLE_ICON_OUTPUTS: [BundleIconOutput; 8] = [
    BundleIconOutput {
        relative_path: "app-icon.ico",
        kind: BundleIconOutputKind::WindowsIco,
    },
    BundleIconOutput {
        relative_path: "app-icon.iconset/icon_32x32.png",
        kind: BundleIconOutputKind::MacOsIconset,
    },
    BundleIconOutput {
        relative_path: "app-icon.iconset/icon_128x128.png",
        kind: BundleIconOutputKind::MacOsIconset,
    },
    BundleIconOutput {
        relative_path: "app-icon.iconset/icon_128x128@2x.png",
        kind: BundleIconOutputKind::MacOsIconset,
    },
    BundleIconOutput {
        relative_path: "app-icon.iconset/icon_256x256.png",
        kind: BundleIconOutputKind::MacOsIconset,
    },
    BundleIconOutput {
        relative_path: "app-icon.iconset/icon_256x256@2x.png",
        kind: BundleIconOutputKind::MacOsIconset,
    },
    BundleIconOutput {
        relative_path: "app-icon.iconset/icon_512x512.png",
        kind: BundleIconOutputKind::MacOsIconset,
    },
    BundleIconOutput {
        relative_path: "app-icon.iconset/icon_512x512@2x.png",
        kind: BundleIconOutputKind::MacOsIconset,
    },
];
const ICO_FRAME_SIZES: [u32; 7] = [16, 24, 32, 48, 64, 128, 256];

pub(crate) struct BundleIconAssets {
    _temp_dir: tempfile::TempDir,
    staged_icon_dir: PathBuf,
}

impl BundleIconAssets {
    pub(crate) fn windows_icon_path(&self) -> PathBuf {
        BUNDLE_ICON_OUTPUTS
            .into_iter()
            .find(|output| output.kind == BundleIconOutputKind::WindowsIco)
            .map(|output| self.staged_icon_dir.join(output.relative_path))
            .expect("bundle icon outputs should include a Windows ICO")
    }

    #[cfg(any(target_os = "linux", test))]
    pub(crate) fn iconset_png_paths(&self) -> impl Iterator<Item = PathBuf> {
        BUNDLE_ICON_OUTPUTS
            .into_iter()
            .filter(|output| output.kind == BundleIconOutputKind::MacOsIconset)
            .map(|output| self.staged_icon_dir.join(output.relative_path))
    }
}

pub(crate) fn prepare_bundle_icons(app_dir: &Path) -> Result<BundleIconAssets> {
    let source_icon_dir = app_dir.join("build-assets/icon");
    let src_png = source_icon_dir.join("app-icon.png");

    if !src_png.exists() {
        return Err(XtaskError::msg(format!(
            "missing bundle base icon {}",
            src_png.display()
        )));
    }

    let temp_dir = tempfile::Builder::new()
        .prefix("xtask-bundle-icons-")
        .tempdir()
        .map_err(|err| {
            XtaskError::msg(format!("failed to create icon staging directory: {err}"))
        })?;
    let assets = BundleIconAssets {
        staged_icon_dir: temp_dir.path().join("build-assets/icon"),
        _temp_dir: temp_dir,
    };

    let iconset_dir = assets.staged_icon_dir.join("app-icon.iconset");
    fs::create_dir_all(&iconset_dir).map_err(|err| {
        XtaskError::msg(format!(
            "failed to create iconset dir {}: {err}",
            iconset_dir.display()
        ))
    })?;
    fs::copy(&src_png, assets.staged_icon_dir.join("app-icon.png")).map_err(|err| {
        XtaskError::msg(format!(
            "failed to copy {} to staged bundle icon dir {}: {err}",
            src_png.display(),
            assets.staged_icon_dir.display()
        ))
    })?;

    let source_image = image::ImageReader::open(&src_png)
        .map_err(|err| {
            XtaskError::msg(format!(
                "failed to open source icon {}: {err}",
                src_png.display()
            ))
        })?
        .decode()
        .map_err(|err| {
            XtaskError::msg(format!(
                "failed to decode source icon {}: {err}",
                src_png.display()
            ))
        })?;

    for size in [16_u32, 32, 128, 256, 512] {
        let base = format!("icon_{size}x{size}.png");
        let retina = format!("icon_{size}x{size}@2x.png");

        let base_image =
            source_image.resize_exact(size, size, image::imageops::FilterType::Lanczos3);
        base_image
            .save(iconset_dir.join(base))
            .map_err(|err| XtaskError::msg(format!("failed to save iconset image: {err}")))?;

        let doubled = size * 2;
        let retina_image =
            source_image.resize_exact(doubled, doubled, image::imageops::FilterType::Lanczos3);
        retina_image
            .save(iconset_dir.join(retina))
            .map_err(|err| XtaskError::msg(format!("failed to save iconset image: {err}")))?;
    }

    save_windows_ico(&source_image, &assets.windows_icon_path())
        .map_err(|err| XtaskError::msg(format!("failed to save app icon ico: {err}")))?;

    Ok(assets)
}

fn save_windows_ico(source_image: &image::DynamicImage, path: &Path) -> Result<()> {
    let mut frames = Vec::with_capacity(ICO_FRAME_SIZES.len());
    for size in ICO_FRAME_SIZES {
        let image = source_image
            .resize_exact(size, size, image::imageops::FilterType::Lanczos3)
            .to_rgba8();
        frames.push(IcoFrame::as_png(
            image.as_raw(),
            size,
            size,
            image::ExtendedColorType::Rgba8,
        )?);
    }

    let file = File::create(path)?;
    IcoEncoder::new(BufWriter::new(file)).encode_images(&frames)?;
    Ok(())
}

/// Resources installed beside the executable on Windows and Linux, sorted by
/// destination: everything but the macOS `.lproj` folders that tauri-bundler also
/// shipped there.
pub(crate) fn installed_resources(bundle: &BundleSettings) -> Vec<(&String, &String)> {
    let mut resources: Vec<_> = bundle
        .resources
        .iter()
        .filter(|(_, destination)| {
            !destination
                .split(['/', '\\'])
                .next()
                .is_some_and(|first| first.ends_with(".lproj"))
        })
        .collect();
    resources.sort_by(|a, b| a.1.cmp(b.1));
    resources
}
