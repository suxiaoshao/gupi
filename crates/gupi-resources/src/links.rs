//! Destinations for document links, resource references and Markdown images.
mod runnable;

use gpui_kit::{
    ClickEvent, Image, ImageCacheError, ImageFormat, ImageSource, MouseButton, SharedUri,
};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use url::Url;

pub use runnable::could_run;

/// Resolve an embedded image or a regular local file supplied by the caller.
pub fn markdown_image(uri: &SharedUri, local: Option<PathBuf>) -> ImageSource {
    // A TextView image resolver takes over Kit's own data URL handling.
    if let Ok(data) = data_url::DataUrl::process(uri.as_ref()) {
        let mime = data.mime_type();
        if let Some(format) =
            ImageFormat::from_mime_type(&format!("{}/{}", mime.type_, mime.subtype))
            && let Ok((bytes, _)) = data.decode_to_vec()
        {
            return Arc::new(Image::from_bytes(format, bytes)).into();
        }
    } else if let Some(path) = local.filter(|path| is_local_path(path) && path.is_file()) {
        return path.into();
    }
    ImageSource::Custom(Arc::new(|_, _| {
        Some(Err(ImageCacheError::Asset(
            "Markdown image unavailable".into(),
        )))
    }))
}

pub fn external_url(value: &str) -> Option<Url> {
    let url = Url::parse(value).ok()?;
    matches!(url.scheme(), "http" | "https" | "mailto").then_some(url)
}

pub fn activates_link(event: &ClickEvent) -> bool {
    match event {
        ClickEvent::Mouse(click) => {
            matches!(click.up.button, MouseButton::Left | MouseButton::Middle)
        }
        ClickEvent::Keyboard(_) => true,
        ClickEvent::Touch(click) => !click.long_press,
    }
}

/// Reject network authorities and Windows device namespaces before filesystem access.
pub fn is_local_path(path: &Path) -> bool {
    #[cfg(windows)]
    if let Some(std::path::Component::Prefix(prefix)) = path.components().next() {
        use std::path::Prefix;
        return matches!(prefix.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_));
    }
    !matches!(
        path.as_os_str().as_encoded_bytes(),
        [b'/' | b'\\', b'/' | b'\\', ..]
    )
}
