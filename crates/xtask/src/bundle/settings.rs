use crate::error::{Result, XtaskError};
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

pub(crate) struct PackageSettings {
    pub(crate) product_name: String,
    pub(crate) version: String,
    #[cfg(any(target_os = "linux", test))]
    pub(crate) description: String,
    #[cfg(any(target_os = "linux", test))]
    pub(crate) authors: Option<Vec<String>>,
}

pub(crate) struct BundleSettings {
    #[cfg(any(target_os = "macos", all(test, unix)))]
    pub(crate) identifier: Option<String>,
    pub(crate) publisher: Option<String>,
    #[cfg(any(target_os = "linux", target_os = "macos", test))]
    pub(crate) category: Option<BundleCategory>,
    #[cfg(any(target_os = "linux", test))]
    pub(crate) short_description: Option<String>,
    #[cfg(any(target_os = "linux", test))]
    pub(crate) long_description: Option<String>,
    #[cfg(target_os = "linux")]
    pub(crate) deb_dependencies: Option<Vec<String>>,
    pub(crate) resources: HashMap<String, String>,
}

#[cfg(any(target_os = "linux", target_os = "macos", test))]
#[derive(Clone, Copy, Deserialize)]
pub(crate) enum BundleCategory {
    DeveloperTool,
}

#[cfg(any(target_os = "linux", target_os = "macos", test))]
impl BundleCategory {
    #[cfg(any(target_os = "macos", all(test, unix)))]
    pub(crate) fn macos(self) -> &'static str {
        match self {
            Self::DeveloperTool => "public.app-category.developer-tools",
        }
    }

    #[cfg(any(target_os = "linux", test))]
    pub(crate) fn freedesktop(self) -> &'static str {
        match self {
            Self::DeveloperTool => "Development;",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct BundleLocalization {
    pub(crate) locale_tag: &'static str,
    pub(crate) bundle_locale_tag: &'static str,
    pub(crate) source_lproj_dir: &'static str,
    pub(crate) bundle_lproj_dir: &'static str,
    pub(crate) wix_language: &'static str,
    pub(crate) wix_locale_file: &'static str,
}

const BUNDLE_LOCALIZATIONS: [BundleLocalization; 9] = [
    BundleLocalization {
        locale_tag: "en-US",
        bundle_locale_tag: "en",
        source_lproj_dir: "en-US.lproj",
        bundle_lproj_dir: "en.lproj",
        wix_language: "en-US",
        wix_locale_file: "en-US.wxl",
    },
    BundleLocalization {
        locale_tag: "zh-CN",
        bundle_locale_tag: "zh_CN",
        source_lproj_dir: "zh-Hans.lproj",
        bundle_lproj_dir: "zh_CN.lproj",
        wix_language: "zh-CN",
        wix_locale_file: "zh-CN.wxl",
    },
    BundleLocalization {
        locale_tag: "zh-TW",
        bundle_locale_tag: "zh_TW",
        source_lproj_dir: "zh-Hant.lproj",
        bundle_lproj_dir: "zh_TW.lproj",
        wix_language: "zh-TW",
        wix_locale_file: "zh-TW.wxl",
    },
    BundleLocalization {
        locale_tag: "ja",
        bundle_locale_tag: "ja",
        source_lproj_dir: "ja.lproj",
        bundle_lproj_dir: "ja.lproj",
        wix_language: "ja-JP",
        wix_locale_file: "ja-JP.wxl",
    },
    BundleLocalization {
        locale_tag: "ko",
        bundle_locale_tag: "ko",
        source_lproj_dir: "ko.lproj",
        bundle_lproj_dir: "ko.lproj",
        wix_language: "ko-KR",
        wix_locale_file: "ko-KR.wxl",
    },
    BundleLocalization {
        locale_tag: "de",
        bundle_locale_tag: "de",
        source_lproj_dir: "de.lproj",
        bundle_lproj_dir: "de.lproj",
        wix_language: "de-DE",
        wix_locale_file: "de-DE.wxl",
    },
    BundleLocalization {
        locale_tag: "fr",
        bundle_locale_tag: "fr",
        source_lproj_dir: "fr.lproj",
        bundle_lproj_dir: "fr.lproj",
        wix_language: "fr-FR",
        wix_locale_file: "fr-FR.wxl",
    },
    BundleLocalization {
        locale_tag: "es",
        bundle_locale_tag: "es",
        source_lproj_dir: "es.lproj",
        bundle_lproj_dir: "es.lproj",
        wix_language: "es-ES",
        wix_locale_file: "es-ES.wxl",
    },
    BundleLocalization {
        locale_tag: "pt-BR",
        bundle_locale_tag: "pt_BR",
        source_lproj_dir: "pt-BR.lproj",
        bundle_lproj_dir: "pt_BR.lproj",
        wix_language: "pt-BR",
        wix_locale_file: "pt-BR.wxl",
    },
];

const DEFAULT_MACOS_LOCALIZATION_TAGS: [&str; 2] = ["en-US", "zh-CN"];

pub(crate) fn resolve_bundle_localizations(
    declared_localizations: Option<&[String]>,
) -> Result<Vec<BundleLocalization>> {
    let requested = match declared_localizations {
        Some([]) => {
            return Err(XtaskError::msg(
                "bundle.localizations must contain at least one locale",
            ));
        }
        Some(localizations) => localizations.iter().map(String::as_str).collect::<Vec<_>>(),
        None => DEFAULT_MACOS_LOCALIZATION_TAGS.to_vec(),
    };
    let mut seen = std::collections::HashSet::new();
    requested
        .into_iter()
        .map(|tag| {
            if !seen.insert(tag) {
                return Err(XtaskError::msg(format!(
                    "duplicate bundle localization {tag}"
                )));
            }
            BUNDLE_LOCALIZATIONS
                .iter()
                .find(|localization| localization.locale_tag == tag)
                .copied()
                .ok_or_else(|| XtaskError::msg(format!("unsupported bundle localization {tag}")))
        })
        .collect()
}

#[derive(Deserialize)]
struct Manifest {
    package: ManifestPackage,
}

#[derive(Deserialize)]
struct ManifestPackage {
    name: String,
    version: String,
    #[cfg(any(target_os = "linux", test))]
    description: Option<String>,
    #[cfg(any(target_os = "linux", test))]
    authors: Option<Vec<String>>,
    metadata: Option<ManifestMetadata>,
}

#[derive(Deserialize)]
struct ManifestMetadata {
    #[serde(default)]
    bundle: Option<ManifestBundle>,
}

#[derive(Default, Deserialize)]
struct ManifestBundle {
    name: Option<String>,
    identifier: Option<String>,
    publisher: Option<String>,
    #[cfg(any(target_os = "macos", target_os = "linux", test))]
    category: Option<BundleCategory>,
    #[cfg(any(target_os = "linux", test))]
    short_description: Option<String>,
    #[cfg(any(target_os = "linux", test))]
    long_description: Option<String>,
    deep_link_protocols: Option<Vec<toml::Value>>,
    localizations: Option<Vec<String>>,
    #[cfg(target_os = "linux")]
    deb: Option<ManifestDeb>,
}

#[cfg(target_os = "linux")]
#[derive(Deserialize)]
struct ManifestDeb {
    depends: Option<Vec<String>>,
}

pub fn read_bundle_settings(
    manifest_path: &Path,
) -> Result<(PackageSettings, BundleSettings, Vec<BundleLocalization>)> {
    let content = fs::read_to_string(manifest_path).map_err(|err| {
        XtaskError::msg(format!("failed to read {}: {err}", manifest_path.display()))
    })?;
    let manifest_dir = manifest_path.parent().ok_or_else(|| {
        XtaskError::msg(format!(
            "failed to resolve manifest dir for {}",
            manifest_path.display()
        ))
    })?;
    let mut value: toml::Value = toml::from_str(&content).map_err(|err| {
        XtaskError::msg(format!(
            "failed to parse {}: {err}",
            manifest_path.display()
        ))
    })?;
    if value
        .get("package")
        .and_then(|v| v.get("version"))
        .and_then(|v| v.get("workspace"))
        .and_then(toml::Value::as_bool)
        == Some(true)
    {
        let version = value
            .get("workspace")
            .and_then(|value| value.get("package"))
            .and_then(|value| value.get("version"))
            .and_then(toml::Value::as_str)
            .ok_or_else(|| XtaskError::msg("root workspace package version is missing"))?
            .to_owned();
        value["package"]["version"] = toml::Value::String(version);
    }
    let manifest: Manifest = value.try_into().map_err(|err| {
        XtaskError::msg(format!(
            "failed to parse {}: {err}",
            manifest_path.display()
        ))
    })?;

    let Manifest { package } = manifest;
    let bundle = package
        .metadata
        .and_then(|metadata| metadata.bundle)
        .unwrap_or_default();
    if bundle
        .deep_link_protocols
        .is_some_and(|protocols| !protocols.is_empty())
    {
        return Err(XtaskError::msg(
            "deep link protocols are not supported by the bundle writers",
        ));
    }
    let localizations = resolve_bundle_localizations(bundle.localizations.as_deref())?;
    let mut resources = macos_bundle_localization_resources(manifest_dir, &localizations)?;
    resources.insert(
        manifest_dir
            .join("THIRD_PARTY_NOTICES.md")
            .to_string_lossy()
            .into_owned(),
        "THIRD_PARTY_NOTICES.md".into(),
    );
    let package_settings = PackageSettings {
        product_name: bundle.name.unwrap_or(package.name),
        version: package.version,
        #[cfg(any(target_os = "linux", test))]
        description: package.description.unwrap_or_default(),
        #[cfg(any(target_os = "linux", test))]
        authors: package.authors,
    };
    let bundle_settings = BundleSettings {
        publisher: bundle.publisher.or_else(|| {
            bundle
                .identifier
                .as_deref()
                .and_then(infer_publisher_from_identifier)
        }),
        #[cfg(any(target_os = "macos", all(test, unix)))]
        identifier: bundle.identifier,
        #[cfg(any(target_os = "linux", target_os = "macos", test))]
        category: bundle.category,
        #[cfg(any(target_os = "linux", test))]
        short_description: bundle.short_description,
        #[cfg(any(target_os = "linux", test))]
        long_description: bundle.long_description,
        #[cfg(target_os = "linux")]
        deb_dependencies: bundle.deb.and_then(|deb| deb.depends),
        resources,
    };

    Ok((package_settings, bundle_settings, localizations))
}

fn macos_bundle_localization_resources(
    manifest_dir: &Path,
    localizations: &[BundleLocalization],
) -> Result<HashMap<String, String>> {
    let resources_root = fs::canonicalize(manifest_dir.join("locales/macos")).map_err(|err| {
        XtaskError::msg(format!(
            "failed to resolve macOS localization root relative to {}: {err}",
            manifest_dir.display()
        ))
    })?;
    let mut resources_map = HashMap::new();

    for localization in localizations {
        let lproj_dir = resources_root.join(localization.source_lproj_dir);
        if !lproj_dir.exists() {
            return Err(XtaskError::msg(format!(
                "missing macOS localization directory {}",
                lproj_dir.display()
            )));
        }

        for entry in walkdir::WalkDir::new(&lproj_dir).max_open(10) {
            let entry = entry.map_err(|err| {
                XtaskError::msg(format!(
                    "failed to walk macOS localization resources under {}: {err}",
                    lproj_dir.display()
                ))
            })?;

            if !entry.file_type().is_file() {
                continue;
            }

            let path = fs::canonicalize(entry.path()).map_err(|err| {
                XtaskError::msg(format!(
                    "failed to resolve macOS localization resource {}: {err}",
                    entry.path().display()
                ))
            })?;
            let relative = path.strip_prefix(&resources_root).map_err(|err| {
                XtaskError::msg(format!(
                    "failed to strip localization root {} from {}: {err}",
                    resources_root.display(),
                    path.display()
                ))
            })?;
            let destination = Path::new(localization.bundle_lproj_dir).join(
                relative
                    .strip_prefix(localization.source_lproj_dir)
                    .map_err(|err| {
                        XtaskError::msg(format!(
                            "failed to strip localization dir {} from {}: {err}",
                            localization.source_lproj_dir,
                            relative.display()
                        ))
                    })?,
            );

            resources_map.insert(
                path.to_string_lossy().into_owned(),
                destination.to_string_lossy().into_owned(),
            );
        }
    }

    Ok(resources_map)
}

fn infer_publisher_from_identifier(identifier: &str) -> Option<String> {
    let mut parts = identifier.split('.');
    parts.next()?;
    parts
        .next()
        .filter(|value| !value.is_empty())
        .map(ToString::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn workspace_product_version_is_used_for_bundles() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let (package, _, _) = read_bundle_settings(&root.join("Cargo.toml")).unwrap();
        let value: toml::Value =
            toml::from_str(&fs::read_to_string(root.join("Cargo.toml")).unwrap()).unwrap();
        assert_eq!(
            Some(package.version.as_str()),
            value["workspace"]["package"]["version"].as_str()
        );
    }

    #[test]
    fn unsupported_or_duplicate_bundle_localizations_fail() {
        assert!(resolve_bundle_localizations(Some(&["en-US".into(), "en-US".into()])).is_err());
        assert!(resolve_bundle_localizations(Some(&["en-GB".into()])).is_err());
        assert!(resolve_bundle_localizations(Some(&[])).is_err());
    }
}
