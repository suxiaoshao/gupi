use super::*;
use crate::bundle::settings::read_bundle_settings;
use std::collections::BTreeMap;
use walkdir::os::unix::PermissionsExt as _;

fn project_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Every file and directory below the app with its permission bits.
fn tree(app: &Path) -> BTreeMap<String, u32> {
    walkdir::WalkDir::new(app)
        .max_open(10)
        .min_depth(1)
        .into_iter()
        .map(|entry| {
            let entry = entry.unwrap();
            assert!(!entry.file_type().is_symlink(), "{:?}", entry.path());
            let path = entry.path().strip_prefix(app).unwrap();
            let mode = entry.metadata().unwrap().permissions().mode() & 0o7777;
            (path.to_string_lossy().into_owned(), mode)
        })
        .collect()
}

fn gupi_app(dir: &Path, target: &str) -> (PathBuf, PackageSettings) {
    let root = project_root();
    let (package, bundle, localizations) = read_bundle_settings(&root.join("Cargo.toml")).unwrap();
    let binary = dir.join("gupi");
    fs::write(&binary, b"staged executable").unwrap();
    // Cargo output is executable; the bundle must not depend on that.
    fs::set_permissions(&binary, fs::Permissions::from_mode(0o644)).unwrap();
    let app = bundle_app(
        &package,
        &bundle,
        &localizations,
        &binary,
        &root.join("build-assets/icon/app-icon.png"),
        gupi_appcast::MACOS_MINIMUM_VERSION,
        &dir.join(target).join("bundle/macos"),
    )
    .unwrap();
    (app, package)
}

/// The app holds exactly the executable, icon, notices and macOS localizations,
/// with an executable main binary, and its Info.plist names them and identifies
/// the release that Sparkle and Gatekeeper compare against.
#[test]
fn gupi_app_has_the_published_layout_and_info_plist() {
    let dir = tempfile::tempdir().unwrap();
    let (app, package) = gupi_app(dir.path(), "aarch64-apple-darwin");
    assert_eq!(app.file_name().unwrap(), "Gupi.app");

    let plist = plist::Value::from_file(app.join("Contents/Info.plist")).unwrap();
    let plist = plist.as_dictionary().unwrap();
    let string = |key: &str| plist[key].as_string().unwrap().to_owned();
    assert_eq!(string("CFBundleIdentifier"), "top.sushao.gupi");
    assert_eq!(string("CFBundlePackageType"), "APPL");
    assert_eq!(string("CFBundleShortVersionString"), package.version);
    assert_eq!(string("CFBundleVersion"), package.version);
    assert_eq!(
        string("LSMinimumSystemVersion"),
        gupi_appcast::MACOS_MINIMUM_VERSION
    );
    assert_eq!(string("CFBundleDevelopmentRegion"), "en");
    let executable = string("CFBundleExecutable");
    let icon = string("CFBundleIconFile");
    let localizations: Vec<String> = plist["CFBundleLocalizations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tag| tag.as_string().unwrap().to_owned())
        .collect();
    assert_eq!(
        localizations,
        [
            "en", "zh_CN", "zh_TW", "ja", "ko", "de", "fr", "es", "pt_BR"
        ]
    );

    let mut expected = BTreeMap::from([
        ("Contents".to_owned(), 0o755),
        ("Contents/Info.plist".to_owned(), 0o644),
        ("Contents/MacOS".to_owned(), 0o755),
        (format!("Contents/MacOS/{executable}"), 0o755),
        ("Contents/Resources".to_owned(), 0o755),
        (format!("Contents/Resources/{icon}"), 0o644),
        (
            "Contents/Resources/THIRD_PARTY_NOTICES.md".to_owned(),
            0o644,
        ),
    ]);
    for tag in &localizations {
        expected.insert(format!("Contents/Resources/{tag}.lproj"), 0o755);
        expected.insert(
            format!("Contents/Resources/{tag}.lproj/InfoPlist.strings"),
            0o644,
        );
    }
    assert_eq!(tree(&app), expected);
    assert_eq!(
        fs::read(app.join("Contents/MacOS").join(&executable)).unwrap(),
        b"staged executable"
    );

    // Finder falls back to this icon below macOS 26; Retina needs the 1024 px entry.
    let icns =
        icns::IconFamily::read(fs::File::open(app.join("Contents/Resources").join(&icon)).unwrap())
            .unwrap();
    assert!(icns.has_icon_with_type(icns::IconType::RGBA32_512x512_2x));
}

/// Each architecture's app checks the feed published for its own package, and
/// leaves scheduling and prompts to Gupi.
#[test]
fn updater_keys_point_each_architecture_at_its_own_feed() {
    for arch in ["aarch64", "x86_64"] {
        let mut dict = plist::Dictionary::new();
        insert_updater_keys(&mut dict, "public-key", &format!("{arch}-apple-darwin"));
        let feed = gupi_appcast::feed_name(&format!("Gupi_0.1.0_{arch}_macos.zip")).unwrap();
        assert!(
            dict["SUFeedURL"]
                .as_string()
                .unwrap()
                .ends_with(&format!("/releases/latest/download/{feed}"))
        );
        assert_eq!(dict["SUPublicEDKey"].as_string(), Some("public-key"));
        for key in [
            "SUEnableAutomaticChecks",
            "SUAutomaticallyUpdate",
            "SUAllowsAutomaticUpdates",
        ] {
            assert_eq!(dict[key].as_boolean(), Some(false), "{key}");
        }
    }
}
