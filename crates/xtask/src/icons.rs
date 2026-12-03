use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::{fs, str};

use serde_json::{Value, json};

use crate::cmd::run_cmd_program_os;
use crate::context::workspace_root;
use crate::error::{Result, XtaskError};

const SVG_START: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 800 800">"#;
const CORAL: &str = "#F09082";
const BLUE: &str = "#4D9ABF";
const GOLD: &str = "#F1BE58";

enum Mark {
    Official,
    ColorGradient,
    Pride,
    Gradient(&'static [&'static str]),
    Stripes(&'static [&'static str]),
}

struct Variant {
    slug: &'static str,
    bundle: &'static str,
    background: &'static str,
    mark: Mark,
}

const VARIANTS: &[Variant] = &[
    Variant {
        slug: "classic-gradient",
        bundle: "GupiClassicGradient",
        background: "#B9BEDD",
        mark: Mark::Gradient(&["#292929", "#B8B8B8"]),
    },
    Variant {
        slug: "color",
        bundle: "GupiColor",
        background: "#40516B",
        mark: Mark::Official,
    },
    Variant {
        slug: "color-gradient",
        bundle: "GupiColorGradient",
        background: "#40516B",
        mark: Mark::ColorGradient,
    },
    Variant {
        slug: "pride",
        bundle: "GupiPride",
        background: "#C6B9DA",
        mark: Mark::Pride,
    },
    Variant {
        slug: "ukraine",
        bundle: "GupiUkraine",
        background: "#A67AD8",
        mark: Mark::Stripes(&["#0057B7", "#FFDD00"]),
    },
    Variant {
        slug: "ukraine-gradient",
        bundle: "GupiUkraineGradient",
        background: "#A67AD8",
        mark: Mark::Gradient(&["#0057B7", "#83C7DB", "#FFDD00"]),
    },
];

pub fn run() -> Result<()> {
    let root = workspace_root()?;
    let icons = root.join("build-assets/icon");
    let brand = root.join("assets/brand");
    let classic = icons.join("Gupi.icon");
    let composer = icon_composer_tool()?;

    let template = fs::read_to_string(classic.join("icon.json"))?;
    let template: Value = serde_json::from_str(&template)
        .map_err(|error| XtaskError::msg(format!("Invalid Gupi.icon template: {error}")))?;
    let official = fs::read_to_string(brand.join("logo-color.svg"))?;
    let document = roxmltree::Document::parse(&official)
        .map_err(|error| XtaskError::msg(format!("Invalid Pi logo SVG: {error}")))?;
    let mut shape = String::new();
    for path in document
        .root_element()
        .children()
        .filter(|node| node.has_tag_name("path"))
    {
        let data = path
            .attribute("d")
            .ok_or_else(|| XtaskError::msg("Pi logo SVG path has no geometry"))?;
        let _ = write!(shape, r#"<path d="{data}"/>"#);
    }
    if shape.is_empty() {
        return Err(XtaskError::msg("Pi logo SVG has no paths"));
    }

    export_preview(&composer, &classic, &brand.join("icon-classic.png"))?;
    for variant in VARIANTS {
        let svg = match variant.mark {
            Mark::Official => official.clone(),
            Mark::ColorGradient => color_gradient_svg(&shape),
            Mark::Pride => pride_svg(&shape),
            Mark::Gradient(colors) => gradient_svg(&shape, colors),
            Mark::Stripes(colors) => stripe_svg(&shape, colors),
        };
        let icon = icons.join(format!("{}.icon", variant.bundle));
        let assets = icon.join("Assets");
        fs::create_dir_all(&assets)?;
        fs::write(assets.join("logo.svg"), &svg)?;
        fs::write(brand.join(format!("icon-{}.svg", variant.slug)), &svg)?;
        fs::write(
            icon.join("icon.json"),
            icon_config(&template, variant.background)?,
        )?;
        export_preview(
            &composer,
            &icon,
            &brand.join(format!("icon-{}.png", variant.slug)),
        )?;
    }
    fs::write(icons.join("default-icon"), "Gupi\n")?;
    Ok(())
}

fn icon_composer_tool() -> Result<PathBuf> {
    let selected = Command::new("xcode-select").arg("-p").output()?;
    if !selected.status.success() {
        return Err(XtaskError::msg("xcode-select -p could not find Xcode"));
    }
    let developer_dir = str::from_utf8(&selected.stdout)
        .map_err(|error| XtaskError::msg(format!("Invalid Xcode path: {error}")))?;
    let tool = Path::new(developer_dir.trim())
        .parent()
        .ok_or_else(|| XtaskError::msg("Xcode developer directory has no parent"))?
        .join("Applications/Icon Composer.app/Contents/Executables/ictool");
    if !tool.is_file() {
        return Err(XtaskError::msg(format!(
            "Xcode Icon Composer ictool not found at {}",
            tool.display()
        )));
    }
    Ok(tool)
}

fn export_preview(tool: &Path, icon: &Path, output: &Path) -> Result<()> {
    run_cmd_program_os(
        tool.as_os_str(),
        &[
            icon.as_os_str(),
            "--export-preview".as_ref(),
            "macOS".as_ref(),
            "Default".as_ref(),
            "512".as_ref(),
            "512".as_ref(),
            "1".as_ref(),
            output.as_os_str(),
        ],
        None,
    )
}

fn icon_config(template: &Value, background: &str) -> Result<String> {
    let mut config = template.clone();
    let layer = config
        .pointer_mut("/groups/0/layers/0")
        .and_then(Value::as_object_mut)
        .ok_or_else(|| XtaskError::msg("Gupi.icon template has no first layer"))?;
    layer.remove("fill-specializations");
    let [red, green, blue] = [1, 3, 5].map(|index| {
        f64::from(u8::from_str_radix(&background[index..index + 2], 16).expect("theme RGB")) / 255.0
    });
    let fill = json!({
        "automatic-gradient": format!("extended-srgb:{red:.5},{green:.5},{blue:.5},1.00000")
    });
    config["fill-specializations"] = json!([
        { "value": fill },
        { "appearance": "dark", "value": fill },
    ]);
    config.sort_all_objects();
    let mut output = serde_json::to_string_pretty(&config).map_err(|error| {
        XtaskError::msg(format!("Could not encode icon configuration: {error}"))
    })?;
    output.push('\n');
    Ok(output)
}

fn clipped_svg(shape: &str, fills: &str) -> String {
    format!(
        "{SVG_START}<defs><clipPath id=\"mark\">{shape}</clipPath></defs>\
        <g clip-path=\"url(#mark)\">{fills}</g></svg>\n"
    )
}

fn pride_svg(shape: &str) -> String {
    // Ten cells follow the mark; adjacent cells use distinct Pride flag colors.
    let cells = [
        (0, 0, "#E40303"),
        (1, 0, "#FF8C00"),
        (2, 0, "#FFED00"),
        (0, 1, "#008026"),
        (2, 1, "#24408E"),
        (0, 2, "#732982"),
        (1, 2, "#E40303"),
        (3, 2, "#FF8C00"),
        (0, 3, "#008026"),
        (3, 3, "#24408E"),
    ];
    let grid = [165.29, 282.65, 400.0, 517.36, 634.72];
    let mut fills = String::new();
    for (column, row, color) in cells {
        let x = grid[column];
        let y = grid[row];
        let width = grid[column + 1] - x;
        let height = grid[row + 1] - y;
        let _ = write!(
            fills,
            r#"<rect x="{x:.2}" y="{y:.2}" width="{width:.2}" height="{height:.2}" fill="{color}"/>"#,
        );
    }
    clipped_svg(shape, &fills)
}

fn stripe_svg(shape: &str, colors: &[&str]) -> String {
    let height = 469.43 / colors.len() as f64;
    let mut fills = String::new();
    for (index, color) in colors.iter().enumerate() {
        let y = 165.29 + index as f64 * height;
        let overlap = height + 0.01;
        let _ = write!(
            fills,
            r#"<rect x="165" y="{y:.5}" width="470" height="{overlap:.5}" fill="{color}"/>"#,
        );
    }
    clipped_svg(shape, &fills)
}

fn gradient_svg(shape: &str, colors: &[&str]) -> String {
    let mut stops = String::new();
    for (index, color) in colors.iter().enumerate() {
        let offset = index as f64 / (colors.len() - 1) as f64;
        let _ = write!(
            stops,
            r#"<stop offset="{offset:.6}" stop-color="{color}"/>"#
        );
    }
    format!(
        "{SVG_START}<defs><linearGradient id=\"color\" x1=\"0\" y1=\"165.29\" \
        x2=\"0\" y2=\"634.72\" gradientUnits=\"userSpaceOnUse\">{stops}</linearGradient></defs>\
        <g fill=\"url(#color)\">{shape}</g></svg>\n"
    )
}

fn color_gradient_svg(shape: &str) -> String {
    // The coral mark is above the blue and gold marks in the official logo.
    format!(
        r#"{SVG_START}
  <defs>
    <clipPath id="mark">{shape}</clipPath>
    <linearGradient id="base" x1="224" y1="517" x2="576" y2="517" gradientUnits="userSpaceOnUse">
      <stop offset="0" stop-color="{BLUE}"/>
      <stop offset="1" stop-color="{GOLD}"/>
    </linearGradient>
    <linearGradient id="top" x1="341" y1="205" x2="341" y2="540" gradientUnits="userSpaceOnUse">
      <stop offset="0" stop-color="{CORAL}"/>
      <stop offset="1" stop-color="{CORAL}" stop-opacity="0"/>
    </linearGradient>
  </defs>
  <g clip-path="url(#mark)">
    <rect width="800" height="800" fill="url(#base)"/>
    <rect width="800" height="800" fill="url(#top)"/>
  </g>
</svg>
"#,
    )
}
