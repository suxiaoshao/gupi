use gpui_kit::*;
use gupi_resources::persistence;
use serde::Deserialize;
use serde::Serialize;
use std::collections::BTreeSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

pub fn minimum_window_size() -> Size<Pixels> {
    size(px(800.), px(600.))
}

pub fn default_window_size() -> Size<Pixels> {
    size(px(960.), px(740.))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GitView {
    #[default]
    List,
    Tree,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct LayoutState {
    #[serde(default)]
    pub git_view: GitView,
    pub main_window: Option<WindowPlacement>,
    #[serde(default = "default_sidebar_visible")]
    pub sidebar_visible: bool,
    #[serde(
        default,
        deserialize_with = "read_projects",
        skip_serializing_if = "BTreeSet::is_empty"
    )]
    sidebar_expanded_projects: BTreeSet<PathBuf>,
    #[serde(
        default = "default_sidebar_width_rem",
        deserialize_with = "read_number"
    )]
    pub sidebar_width_rem: f32,
    #[serde(
        default = "default_navigator_width_rem",
        deserialize_with = "read_number"
    )]
    pub navigator_width_rem: f32,
    #[serde(default, deserialize_with = "read_pin")]
    pub workspace_pinned: bool,
    /// Remember history as an overlay in wide windows under the existing on-disk key.
    #[serde(default, deserialize_with = "read_pin")]
    pub history_pinned: bool,
    #[serde(
        default = "default_history_width_rem",
        deserialize_with = "read_number"
    )]
    pub history_width_rem: f32,
    #[serde(
        default = "default_source_split_ratio",
        deserialize_with = "read_number"
    )]
    pub source_split_ratio: f32,
}
impl Global for LayoutState {}
impl Default for LayoutState {
    fn default() -> Self {
        Self {
            git_view: GitView::List,
            main_window: None,
            sidebar_visible: default_sidebar_visible(),
            sidebar_expanded_projects: BTreeSet::new(),
            sidebar_width_rem: default_sidebar_width_rem(),
            navigator_width_rem: default_navigator_width_rem(),
            workspace_pinned: false,
            history_pinned: false,
            history_width_rem: default_history_width_rem(),
            source_split_ratio: default_source_split_ratio(),
        }
    }
}
impl LayoutState {
    pub fn sidebar_expanded_projects(&self) -> &BTreeSet<PathBuf> {
        &self.sidebar_expanded_projects
    }

    pub fn set_sidebar_expanded_projects(&mut self, paths: impl IntoIterator<Item = PathBuf>) {
        self.sidebar_expanded_projects = valid_projects(paths);
    }
}

fn valid_projects(paths: impl IntoIterator<Item = PathBuf>) -> BTreeSet<PathBuf> {
    paths
        .into_iter()
        .filter(|p| p.is_absolute() && p.to_str().is_some_and(|s| !s.contains('\0')))
        .collect()
}

fn read_projects<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<BTreeSet<PathBuf>, D::Error> {
    let paths = toml::Value::deserialize(deserializer)?;
    Ok(valid_projects(
        paths
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(toml::Value::as_str)
            .map(PathBuf::from),
    ))
}

fn default_sidebar_visible() -> bool {
    true
}
fn default_sidebar_width_rem() -> f32 {
    14.
}
fn default_navigator_width_rem() -> f32 {
    20.
}
fn default_history_width_rem() -> f32 {
    20.
}
fn default_source_split_ratio() -> f32 {
    0.4
}
fn read_pin<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<bool, D::Error> {
    Ok(toml::Value::deserialize(deserializer)?
        .as_bool()
        .unwrap_or(false))
}
fn read_number<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<f32, D::Error> {
    let value = toml::Value::deserialize(deserializer)?;
    Ok(value
        .as_float()
        .or_else(|| value.as_integer().map(|n| n as f64))
        .map(|n| n as f32)
        .unwrap_or(f32::NAN))
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WindowPlacement {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    maximized: bool,
}
impl WindowPlacement {
    fn validate(&self) -> Result<(), String> {
        if [self.x, self.y, self.width, self.height]
            .iter()
            .any(|v| !v.is_finite())
            || self.width <= 0.
            || self.height <= 0.
        {
            return Err("invalid window dimensions".into());
        }
        Ok(())
    }
    pub fn restored(self, cx: &App) -> WindowBounds {
        let displays = cx.displays();
        let chosen = displays
            .iter()
            .find(|display| {
                let b = display.bounds();
                self.x < f32::from(b.right())
                    && self.x + self.width > f32::from(b.left())
                    && self.y < f32::from(b.bottom())
                    && self.y + self.height > f32::from(b.top())
            })
            .or_else(|| displays.first());
        let Some(display) = chosen else {
            return WindowBounds::Windowed(Bounds::centered(None, default_window_size(), cx));
        };
        let b = display.bounds();
        let minimum = minimum_window_size();
        let width = self
            .width
            .max(minimum.width.into())
            .min(f32::from(b.size.width));
        let height = self
            .height
            .max(minimum.height.into())
            .min(f32::from(b.size.height));
        let intersects = self.x < f32::from(b.right())
            && self.x + self.width > f32::from(b.left())
            && self.y < f32::from(b.bottom())
            && self.y + self.height > f32::from(b.top());
        let (x, y) = if intersects {
            (
                self.x
                    .clamp(f32::from(b.left()), f32::from(b.right()) - width),
                self.y
                    .clamp(f32::from(b.top()), f32::from(b.bottom()) - height),
            )
        } else {
            (
                f32::from(b.left()) + (f32::from(b.size.width) - width) / 2.,
                f32::from(b.top()) + (f32::from(b.size.height) - height) / 2.,
            )
        };
        let bounds = Bounds::new(point(px(x), px(y)), size(px(width), px(height)));
        if self.maximized {
            WindowBounds::Maximized(bounds)
        } else {
            WindowBounds::Windowed(bounds)
        }
    }
}
pub fn load(path: &Path) -> LayoutState {
    match read(path) {
        Ok(layout) => layout,
        Err(error) => {
            tracing::warn!(%error, "layout unavailable; discarding saved state");
            if let Err(error) = fs::remove_file(path)
                && error.kind() != std::io::ErrorKind::NotFound
            {
                tracing::warn!(%error, "discard layout failed");
            }
            LayoutState::default()
        }
    }
}

pub fn read(path: &Path) -> Result<LayoutState, String> {
    let Some(bytes) = persistence::read(path).map_err(|e| e.to_string())? else {
        return Ok(LayoutState::default());
    };
    let mut value: LayoutState =
        toml::from_str(std::str::from_utf8(&bytes).map_err(|e| e.to_string())?)
            .map_err(|_| "invalid window state".to_owned())?;
    if let Some(placement) = value.main_window {
        placement.validate()?;
    }
    if !value.sidebar_width_rem.is_finite() || value.sidebar_width_rem <= 0. {
        value.sidebar_width_rem = default_sidebar_width_rem();
    }
    if !value.navigator_width_rem.is_finite() || value.navigator_width_rem <= 0. {
        value.navigator_width_rem = default_navigator_width_rem();
    }
    if !value.history_width_rem.is_finite() || value.history_width_rem <= 0. {
        value.history_width_rem = default_history_width_rem();
    }
    if !value.source_split_ratio.is_finite()
        || value.source_split_ratio <= 0.
        || value.source_split_ratio >= 1.
    {
        value.source_split_ratio = default_source_split_ratio();
    }
    Ok(value)
}
pub fn capture(window: &Window, previous: &LayoutState) -> LayoutState {
    let (bounds, maximized) = match window.window_bounds() {
        WindowBounds::Windowed(b) => (b, false),
        WindowBounds::Maximized(b) | WindowBounds::Fullscreen(b) => (b, true),
    };
    LayoutState {
        git_view: previous.git_view,
        main_window: Some(WindowPlacement {
            x: bounds.origin.x.into(),
            y: bounds.origin.y.into(),
            width: bounds.size.width.into(),
            height: bounds.size.height.into(),
            maximized,
        }),
        sidebar_visible: previous.sidebar_visible,
        sidebar_expanded_projects: previous.sidebar_expanded_projects.clone(),
        sidebar_width_rem: previous.sidebar_width_rem,
        navigator_width_rem: previous.navigator_width_rem,
        workspace_pinned: previous.workspace_pinned,
        history_pinned: previous.history_pinned,
        history_width_rem: previous.history_width_rem,
        source_split_ratio: previous.source_split_ratio,
    }
}
pub fn save(path: &Path, value: &LayoutState) -> Result<(), String> {
    let bytes = toml::to_string_pretty(value).map_err(|e| e.to_string())?;
    // Layout is disposable application state: replacing it must not depend on
    // being able to read the previous file or reconcile external edits.
    let parent = path.parent().ok_or("missing parent")?;
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let mut temp = tempfile::NamedTempFile::new_in(parent).map_err(|e| e.to_string())?;
    temp.write_all(bytes.as_bytes())
        .map_err(|e| e.to_string())?;
    temp.as_file().sync_all().map_err(|e| e.to_string())?;
    temp.persist(path).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    fs::File::open(parent)
        .and_then(|dir| dir.sync_all())
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{GitView, LayoutState, load, read, save};
    use std::fs;

    #[test]
    fn panel_preferences_default_validate_and_round_trip() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("state.toml");
        assert!(load(&path).sidebar_visible);
        fs::write(
            &path,
            "workspace_pinned = 'invalid'\nhistory_pinned = true\nhistory_width_rem = -2\n",
        )
        .unwrap();
        let mut value = read(&path).unwrap();
        assert!(value.sidebar_visible);
        assert!(!value.workspace_pinned);
        assert!(value.history_pinned);
        assert_eq!(value.history_width_rem, 20.);
        assert_eq!(value.git_view, GitView::List);
        value.git_view = GitView::Tree;
        value.source_split_ratio = 0.55;
        value.workspace_pinned = true;
        value.history_width_rem = 25.;
        save(&path, &value).unwrap();
        let restored = read(&path).unwrap();
        assert!(restored.workspace_pinned && restored.history_pinned);
        assert_eq!(restored.history_width_rem, 25.);
        assert_eq!(restored.git_view, GitView::Tree);
        assert_eq!(restored.source_split_ratio, 0.55);
    }

    #[test]
    fn bad_project_entries_do_not_discard_other_window_preferences() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("state.toml");
        let a = directory.path().join("a/project");
        let b = directory.path().join("b/project");
        for invalid in ["false", "['', 12, 'relative']"] {
            fs::write(
                &path,
                format!("sidebar_visible = false\nsidebar_expanded_projects = {invalid}\n"),
            )
            .unwrap();
            let state = read(&path).unwrap();
            assert!(!state.sidebar_visible);
            assert!(state.sidebar_expanded_projects().is_empty());
        }
        let mut state = LayoutState::default();
        state.set_sidebar_expanded_projects([a.clone(), b.clone(), a.clone()]);
        save(&path, &state).unwrap();
        let text = fs::read_to_string(&path)
            .unwrap()
            .replacen('[', "[false, ", 1);
        fs::write(&path, text).unwrap();
        assert_eq!(
            read(&path).unwrap().sidebar_expanded_projects(),
            &[a, b].into()
        );
    }

    #[test]
    fn source_split_ratio_defaults_validates_and_round_trips() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("state.toml");
        fs::write(&path, "sidebar_width_rem = 18\n").unwrap();
        assert_eq!(read(&path).unwrap().source_split_ratio, 0.4);
        for invalid in ["0", "1", "-0.1", "nan", "inf", "'invalid'"] {
            fs::write(
                &path,
                format!("sidebar_width_rem = 18\nsource_split_ratio = {invalid}\n"),
            )
            .unwrap();
            let value = read(&path).unwrap();
            assert_eq!(value.source_split_ratio, 0.4);
            assert_eq!(value.sidebar_width_rem, 18.);
        }
        for ratio in [0.1, 0.55, 0.9] {
            let value = LayoutState {
                source_split_ratio: ratio,
                ..Default::default()
            };
            save(&path, &value).unwrap();
            assert_eq!(read(&path).unwrap().source_split_ratio, ratio);
        }
    }

    #[test]
    fn rem_preferences_round_trip_without_pixel_range_clamps() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("state.toml");
        for (sidebar, navigator) in [(0.5, 1.25), (14., 20.), (300., 800.)] {
            let value = LayoutState {
                sidebar_width_rem: sidebar,
                navigator_width_rem: navigator,
                ..Default::default()
            };
            save(&path, &value).unwrap();
            let loaded = read(&path).unwrap();
            assert_eq!(loaded.sidebar_width_rem, sidebar);
            assert_eq!(loaded.navigator_width_rem, navigator);
        }
        fs::write(&path, "sidebar_width_rem = -1\nnavigator_width_rem = 0\n").unwrap();
        let loaded = read(&path).unwrap();
        assert_eq!(loaded.sidebar_width_rem, 14.);
        assert_eq!(loaded.navigator_width_rem, 20.);
    }

    #[test]
    fn old_pixel_layout_is_discarded_without_migration() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("state.toml");
        fs::write(&path, "sidebar_width = 480\nhistory_width = 520\n").unwrap();
        assert!(read(&path).is_err());
        let loaded = load(&path);
        assert_eq!(loaded.sidebar_width_rem, 14.);
        assert_eq!(loaded.navigator_width_rem, 20.);
        assert!(!path.exists());
    }
}
