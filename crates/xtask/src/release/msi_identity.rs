//! `release compare-msi`: compares the tables that decide whether an MSI upgrades the
//! installed Gupi with the same tables of a published MSI (#167).
//!
//! Either side is an `.msi` or a directory of `msiinfo export` files (`<Table>.idt`).
//! Values that change with every build or release, and identifiers WiX generates, are
//! normalized away. Every remaining difference fails the check, except changes that
//! cannot affect which installation an MSI finds, keeps or replaces; those are only
//! reported: components no registry value or shortcut depends on (the installed
//! payload), the WiX UI library's own properties, and properties that become secure.

#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use crate::error::{Result, XtaskError};

/// The tables #167 compares, in report order.
const TABLES: [&str; 8] = [
    "Upgrade",
    "Component",
    "Registry",
    "Shortcut",
    "AppSearch",
    "RegLocator",
    "InstallExecuteSequence",
    "Property",
];

/// A new ProductCode for every build, a new ProductVersion for every release.
const PER_BUILD_PROPERTIES: [&str; 2] = ["ProductCode", "ProductVersion"];

/// State of the WiX UI library's dialogs; it changes with the WiX version.
const WIX_UI_PROPERTIES: [&str; 4] = [
    "DefaultUIFont",
    "ErrorDialog",
    "WixUIRMOption",
    "WixUI_Mode",
];

struct RawTable {
    columns: Vec<String>,
    key_columns: usize,
    rows: Vec<Vec<String>>,
}

/// Primary key -> the other columns as (name, value), per table.
type Tables = BTreeMap<&'static str, BTreeMap<String, Vec<(String, String)>>>;

struct Package {
    tables: Tables,
    /// Components a registry value or a shortcut depends on.
    identity_components: BTreeSet<String>,
}

pub(crate) fn run(baseline: &Path, candidate: &Path) -> Result<()> {
    let report = compare(&read(baseline)?, &read(candidate)?);
    print!("{}", report.render(baseline, candidate));
    if report.identity.is_empty() {
        Ok(())
    } else {
        Err(XtaskError::msg(format!(
            "{} has {} identity difference(s) from {}",
            candidate.display(),
            report.identity.len(),
            baseline.display()
        )))
    }
}

fn read(path: &Path) -> Result<Package> {
    let raw = if path.is_dir() {
        read_exports(path)?
    } else {
        read_msi(path)?
    };
    Ok(normalize(raw))
}

fn read_msi(path: &Path) -> Result<BTreeMap<&'static str, RawTable>> {
    let mut package =
        msi::open(path).map_err(|error| XtaskError::msg(format!("{}: {error}", path.display())))?;
    let mut tables = BTreeMap::new();
    for name in TABLES {
        let Some(table) = package.get_table(name) else {
            continue;
        };
        let columns: Vec<String> = table.columns().iter().map(|c| c.name().into()).collect();
        let key_columns = table.primary_key_indices().len();
        let rows = package
            .select_rows(msi::Select::table(name))?
            .map(|row| {
                (0..row.len())
                    .map(|index| match &row[index] {
                        msi::Value::Null | msi::Value::Binary => String::new(),
                        msi::Value::Int(number) => number.to_string(),
                        msi::Value::Str(text) => text.clone(),
                    })
                    .collect()
            })
            .collect();
        tables.insert(
            name,
            RawTable {
                columns,
                key_columns,
                rows,
            },
        );
    }
    Ok(tables)
}

/// `msiinfo export` / MsiDatabaseExport format: names, types, table name and key
/// columns, then one tab-separated row per line. A missing file is an absent table.
fn read_exports(directory: &Path) -> Result<BTreeMap<&'static str, RawTable>> {
    let mut tables = BTreeMap::new();
    for name in TABLES {
        let path = directory.join(format!("{name}.idt"));
        if !path.is_file() {
            continue;
        }
        let text = fs::read_to_string(&path)?;
        let mut lines = text.lines().map(|line| line.trim_end_matches('\r'));
        let mut header = || {
            lines
                .next()
                .map(|line| line.split('\t').map(str::to_owned).collect::<Vec<_>>())
                .ok_or_else(|| XtaskError::msg(format!("{}: truncated header", path.display())))
        };
        let columns = header()?;
        header()?;
        let key_columns = header()?.len().saturating_sub(1);
        let rows = lines
            .filter(|line| !line.is_empty())
            .map(|line| {
                let mut row: Vec<String> = line.split('\t').map(str::to_owned).collect();
                row.resize(columns.len(), String::new());
                row
            })
            .collect();
        tables.insert(
            name,
            RawTable {
                columns,
                key_columns,
                rows,
            },
        );
    }
    Ok(tables)
}

fn normalize(mut raw: BTreeMap<&'static str, RawTable>) -> Package {
    let column = |table: &RawTable, name: &str| table.columns.iter().position(|c| c == name);
    let empty = RawTable {
        columns: Vec::new(),
        key_columns: 0,
        rows: Vec::new(),
    };

    let version = raw
        .get("Property")
        .and_then(|table| {
            table
                .rows
                .iter()
                .find(|row| row[0] == "ProductVersion")
                .map(|row| row[1].clone())
        })
        .unwrap_or_default();
    if let Some(table) = raw.get_mut("Property") {
        table
            .rows
            .retain(|row| !PER_BUILD_PROPERTIES.contains(&row[0].as_str()));
    }
    if let Some(table) = raw.get_mut("Upgrade") {
        // A bounded upgrade range would name the package's own version.
        for name in ["VersionMin", "VersionMax"] {
            if let Some(index) = column(table, name) {
                for row in &mut table.rows {
                    if !version.is_empty() && row[index] == version {
                        row[index] = "[ProductVersion]".into();
                    }
                }
            }
        }
    }

    // WiX names registry rows by hashing them, differently in each major version.
    // Key them by location and point registry key paths at that location instead.
    let mut registry_locations = BTreeMap::new();
    if let Some(table) = raw.get_mut("Registry") {
        let [root, key, name] = ["Root", "Key", "Name"].map(|c| column(table, c).unwrap_or(0));
        for row in &mut table.rows {
            let location = format!("{}:{}\\{}", row[root], row[key], row[name]);
            registry_locations.insert(row[0].clone(), location.clone());
            row[0] = location;
        }
    }
    if let Some(table) = raw.get_mut("Component")
        && let Some(index) = column(table, "KeyPath")
    {
        for row in &mut table.rows {
            if let Some(location) = registry_locations.get(&row[index]) {
                row[index] = format!("registry {location}");
            }
        }
    }
    if let Some(table) = raw.get_mut("Shortcut")
        && let Some(index) = column(table, "Name")
    {
        // `short|long`: the 8.3 alias is a hash that differs between WiX versions.
        for row in &mut table.rows {
            if let Some((_, long)) = row[index].split_once('|') {
                row[index] = long.to_owned();
            }
        }
    }

    let mut identity_components = BTreeSet::new();
    let registry = raw.get("Registry").unwrap_or(&empty);
    if let Some(index) = column(registry, "Component_") {
        identity_components.extend(registry.rows.iter().map(|row| row[index].clone()));
    }
    let shortcuts = raw.get("Shortcut").unwrap_or(&empty);
    let mut shortcut_files = BTreeSet::new();
    if let (Some(component), Some(target)) =
        (column(shortcuts, "Component_"), column(shortcuts, "Target"))
    {
        for row in &shortcuts.rows {
            identity_components.insert(row[component].clone());
            let target = row[target].as_str();
            if let Some(file) = target
                .strip_prefix("[!")
                .or_else(|| target.strip_prefix("[#"))
                .and_then(|rest| rest.strip_suffix(']'))
            {
                shortcut_files.insert(file.to_owned());
            }
        }
    }
    let components = raw.get("Component").unwrap_or(&empty);
    if let Some(index) = column(components, "KeyPath") {
        identity_components.extend(
            components
                .rows
                .iter()
                .filter(|row| shortcut_files.contains(&row[index]))
                .map(|row| row[0].clone()),
        );
    }

    let tables = TABLES
        .into_iter()
        .map(|name| {
            let rows = raw
                .remove(name)
                .map(|table| {
                    table
                        .rows
                        .into_iter()
                        .map(|row| {
                            let key = row[..table.key_columns].join(" / ");
                            let values = table.columns[table.key_columns..]
                                .iter()
                                .cloned()
                                .zip(row[table.key_columns..].iter().cloned())
                                .collect();
                            (key, values)
                        })
                        .collect()
                })
                .unwrap_or_default();
            (name, rows)
        })
        .collect();
    Package {
        tables,
        identity_components,
    }
}

#[derive(Default)]
struct Report {
    identity: Vec<String>,
    other: Vec<String>,
    row_counts: Vec<(&'static str, usize, usize)>,
}

fn compare(baseline: &Package, candidate: &Package) -> Report {
    let mut report = Report::default();
    for name in TABLES {
        let before = &baseline.tables[name];
        let after = &candidate.tables[name];
        report.row_counts.push((name, before.len(), after.len()));
        for key in before.keys().chain(after.keys()).collect::<BTreeSet<_>>() {
            let (old, new) = (before.get(key), after.get(key));
            if old == new {
                continue;
            }
            if name == "Property" && key == "SecureCustomProperties" {
                // Only a property that stops being secure changes what the installer does.
                let secure = |row: Option<&Vec<(String, String)>>| -> BTreeSet<String> {
                    row.map(|row| row[0].1.split(';').map(str::to_owned).collect())
                        .unwrap_or_default()
                };
                let (old, new) = (secure(old), secure(new));
                let removed: Vec<_> = old.difference(&new).cloned().collect();
                let added: Vec<_> = new.difference(&old).cloned().collect();
                if !removed.is_empty() {
                    report.identity.push(format!(
                        "Property SecureCustomProperties: no longer secure {}",
                        removed.join(";")
                    ));
                }
                if !added.is_empty() {
                    report.other.push(format!(
                        "Property SecureCustomProperties: also secure {}",
                        added.join(";")
                    ));
                }
                continue;
            }
            let line = match (old, new) {
                (Some(old), Some(new)) => {
                    let changes = old
                        .iter()
                        .zip(new)
                        .filter(|(a, b)| a != b)
                        .map(|((column, a), (_, b))| format!("{column} {a:?} -> {b:?}"))
                        .collect::<Vec<_>>();
                    format!("{name} {key}: {}", changes.join(", "))
                }
                (Some(old), None) => format!("{name} {key}: removed {}", render_row(old)),
                (None, Some(new)) => format!("{name} {key}: added {}", render_row(new)),
                (None, None) => unreachable!(),
            };
            let payload = name == "Component"
                && !baseline.identity_components.contains(key)
                && !candidate.identity_components.contains(key);
            let wix_ui = name == "Property" && WIX_UI_PROPERTIES.contains(&key.as_str());
            if payload || wix_ui {
                report.other.push(line);
            } else {
                report.identity.push(line);
            }
        }
    }
    report
}

fn render_row(values: &[(String, String)]) -> String {
    values
        .iter()
        .map(|(column, value)| format!("{column}={value:?}"))
        .collect::<Vec<_>>()
        .join(" ")
}

impl Report {
    fn render(&self, baseline: &Path, candidate: &Path) -> String {
        let mut text = format!(
            "MSI identity tables\n  baseline:  {}\n  candidate: {}\n",
            baseline.display(),
            candidate.display()
        );
        for (name, before, after) in &self.row_counts {
            let _ = writeln!(text, "  {name}: {before} -> {after} rows");
        }
        let _ = writeln!(
            text,
            "Ignored: Property {}; generated Registry ids; shortcut 8.3 aliases.",
            PER_BUILD_PROPERTIES.join(", ")
        );
        let _ = writeln!(text, "Identity differences: {}", self.identity.len());
        for line in &self.identity {
            let _ = writeln!(text, "  {line}");
        }
        let _ = writeln!(text, "Other changes (not identity): {}", self.other.len());
        for line in &self.other {
            let _ = writeln!(text, "  {line}");
        }
        text
    }
}
