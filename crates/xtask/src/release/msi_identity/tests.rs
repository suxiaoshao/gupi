use std::fs::{self, OpenOptions};
use std::path::Path;

use super::run;

const DESKTOP: &str = "{B0023A55-D9AD-5802-9645-4BBE59661539}";

struct Build {
    product_code: &'static str,
    version: &'static str,
    registry_id: &'static str,
    shortcut_alias: &'static str,
    payload: (&'static str, &'static str),
    desktop_guid: &'static str,
    remove_existing_products: &'static str,
    upgrade_language: &'static str,
    secure: &'static str,
    wix_ui_mode: Option<&'static str>,
}

const PUBLISHED: Build = Build {
    product_code: "{92700A25-D43F-4DC0-99A2-DF08BDAD5EEC}",
    version: "0.1.16",
    registry_id: "regB5FCCEA8E8FBEDB99E5E937611E7AF02",
    shortcut_alias: "0vszqfhy|",
    payload: (
        "I24187466a9e140d4910cc193a799f431",
        "{A1F0632E-363F-4A7E-AC31-A3B8CE69B591}",
    ),
    desktop_guid: DESKTOP,
    remove_existing_products: "1501",
    upgrade_language: "",
    secure: "ARPNOREPAIR;AUTOLAUNCHAPP;WIX_UPGRADE_DETECTED",
    wix_ui_mode: Some("InstallDir"),
};

/// (table, columns, primary key column count, rows): a subset of v0.1.16's tables.
type Table = (&'static str, Vec<&'static str>, usize, Vec<Vec<String>>);

fn tables(build: &Build) -> Vec<Table> {
    let row = |values: &[&str]| values.iter().map(|value| value.to_string()).collect();
    vec![
        (
            "Upgrade",
            vec![
                "UpgradeCode",
                "VersionMin",
                "VersionMax",
                "Language",
                "Attributes",
                "Remove",
                "ActionProperty",
            ],
            5,
            vec![row(&[
                "{F313F9E4-E812-52D2-BCC7-2E5A5473D456}",
                "0",
                "",
                build.upgrade_language,
                "257",
                "",
                "WIX_UPGRADE_DETECTED",
            ])],
        ),
        (
            "Component",
            vec![
                "Component",
                "ComponentId",
                "Directory_",
                "Attributes",
                "Condition",
                "KeyPath",
            ],
            1,
            vec![
                row(&[
                    "Path",
                    "{BEB3C201-4AD0-548B-A84E-9D0970B27037}",
                    "INSTALLDIR",
                    "256",
                    "",
                    "Path",
                ]),
                row(&[
                    "ApplicationShortcutDesktop",
                    build.desktop_guid,
                    "DesktopFolder",
                    "260",
                    "NOT WIX_UPGRADE_DETECTED OR DESKTOPSHORTCUTEXISTS",
                    build.registry_id,
                ]),
                row(&[
                    build.payload.0,
                    build.payload.1,
                    "INSTALLDIR",
                    "256",
                    "",
                    "",
                ]),
            ],
        ),
        (
            "Registry",
            vec!["Registry", "Root", "Key", "Name", "Value", "Component_"],
            1,
            vec![row(&[
                build.registry_id,
                "1",
                "Software\\CN=Sushao\\Gupi",
                "Desktop Shortcut",
                "#1",
                "ApplicationShortcutDesktop",
            ])],
        ),
        (
            "Shortcut",
            vec!["Shortcut", "Directory_", "Name", "Component_", "Target"],
            1,
            vec![row(&[
                "ApplicationDesktopShortcut",
                "DesktopFolder",
                &format!("{}Gupi Desktop", build.shortcut_alias),
                "ApplicationShortcutDesktop",
                "[!Path]",
            ])],
        ),
        (
            "InstallExecuteSequence",
            vec!["Action", "Condition", "Sequence"],
            1,
            vec![
                row(&["InstallInitialize", "", "1500"]),
                row(&["RemoveExistingProducts", "", build.remove_existing_products]),
                row(&["InstallFinalize", "", "6600"]),
            ],
        ),
        (
            "Property",
            vec!["Property", "Value"],
            1,
            vec![
                row(&["UpgradeCode", "{F313F9E4-E812-52D2-BCC7-2E5A5473D456}"]),
                row(&["ProductCode", build.product_code]),
                row(&["ProductVersion", build.version]),
                row(&["ALLUSERS", "1"]),
                row(&["SecureCustomProperties", build.secure]),
            ]
            .into_iter()
            .chain(build.wix_ui_mode.map(|mode| row(&["WixUI_Mode", mode])))
            .collect(),
        ),
    ]
}

/// What `msiinfo export` writes: CRLF lines, header rows, then tab-separated rows.
fn exports(directory: &Path, build: &Build) {
    fs::create_dir_all(directory).unwrap();
    for (name, columns, keys, rows) in tables(build) {
        let mut text = format!(
            "{}\r\n{}\r\n{name}\t{}\r\n",
            columns.join("\t"),
            vec!["s255"; columns.len()].join("\t"),
            columns[..keys].join("\t")
        );
        for row in rows {
            text.push_str(&row.join("\t"));
            text.push_str("\r\n");
        }
        fs::write(directory.join(format!("{name}.idt")), text).unwrap();
    }
}

fn msi(path: &Path, build: &Build) {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)
        .unwrap();
    let mut package = msi::Package::create(msi::PackageType::Installer, file).unwrap();
    for (name, columns, keys, rows) in tables(build) {
        let columns = columns
            .iter()
            .enumerate()
            .map(|(index, column)| {
                let column = msi::Column::build(*column);
                if index == 0 {
                    column.primary_key().string(255)
                } else if index < keys {
                    column.primary_key().nullable().string(255)
                } else {
                    column.nullable().string(255)
                }
            })
            .collect();
        package.create_table(name, columns).unwrap();
        for row in rows {
            let values = row
                .into_iter()
                .map(|value| {
                    if value.is_empty() {
                        msi::Value::Null
                    } else {
                        msi::Value::from(value)
                    }
                })
                .collect();
            package
                .insert_rows(msi::Insert::into(name).row(values))
                .unwrap();
        }
    }
    package.flush().unwrap();
}

#[test]
fn rebuilt_msi_with_new_codes_generated_ids_and_payload_keeps_its_identity() {
    let root = tempfile::tempdir().unwrap();
    exports(&root.path().join("published"), &PUBLISHED);
    // A WiX 7 build of the next release: new ProductCode and version, WiX 7's registry
    // row id and 8.3 alias, Files-harvested payload instead of tauri's components, and
    // the WiX 7 UI library's secure property and missing WixUI_Mode.
    let candidate = root.path().join("Gupi_0.1.17_x64_en-US.msi");
    msi(
        &candidate,
        &Build {
            product_code: "{0F6C4C2B-6C1D-4B8B-9C55-7A2D4E8E1A11}",
            version: "0.1.17",
            registry_id: "reg3F6E0C2B9A6D4C1E8F7B5A4D3C2B1A09",
            shortcut_alias: "tpbcdgon|",
            payload: (
                "cmp9D0B5C2E4A7F48E1B3C6D8E0F2A4B6C8",
                "{6D1E1F0A-5C1B-5E77-9A0B-2C3D4E5F6A7B}",
            ),
            secure: "ARPNOREPAIR;AUTOLAUNCHAPP;BURNMSIMODIFY;WIX_UPGRADE_DETECTED",
            wix_ui_mode: None,
            ..PUBLISHED
        },
    );

    run(&root.path().join("published"), &candidate).unwrap();
}

#[test]
fn msi_that_would_not_replace_the_installed_gupi_is_rejected() {
    let root = tempfile::tempdir().unwrap();
    exports(&root.path().join("published"), &PUBLISHED);
    // WiX 4+ defaults: a new GUID for the desktop shortcut's registry key path and an
    // Upgrade row limited to English (one row removed, one added). Also the old product
    // removed after InstallFinalize, and AUTOLAUNCHAPP no longer secure.
    exports(
        &root.path().join("candidate"),
        &Build {
            desktop_guid: "{BC6CDA99-B1B4-534E-BFB6-902607C9627F}",
            upgrade_language: "1033",
            remove_existing_products: "6601",
            secure: "ARPNOREPAIR;WIX_UPGRADE_DETECTED",
            ..PUBLISHED
        },
    );

    let error = run(
        &root.path().join("published"),
        &root.path().join("candidate"),
    )
    .unwrap_err()
    .to_string();
    assert!(error.contains("5 identity difference(s)"), "{error}");
}
