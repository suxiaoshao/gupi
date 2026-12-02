//! Compact message thumbnails; the Pi message remains the image authority.
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::Sizable;
use gpui_kit::component::button::Button;
use gpui_kit::component::button::ButtonVariants;
use gpui_kit::component::spinner::Spinner;
use gpui_kit::*;
use gupi_settings::i18n::t;
use serde_json::Value;
use std::io::Cursor;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub(super) struct ImageSource {
    pub(super) message: Arc<Value>,
    pub(super) index: usize,
}

impl PartialEq for ImageSource {
    fn eq(&self, other: &Self) -> bool {
        self.index == other.index && Arc::ptr_eq(&self.message, &other.message)
    }
}

impl ImageSource {
    fn decode(&self) -> Option<LoadedImage> {
        let part = &self.message["content"][self.index];
        let format = ImageFormat::from_mime_type(part["mimeType"].as_str()?)?;
        let bytes = STANDARD.decode(part["data"].as_str()?).ok()?;
        let dimensions = image::ImageReader::new(Cursor::new(&bytes))
            .with_guessed_format()
            .ok()
            .and_then(|reader| reader.into_dimensions().ok())
            .filter(|&(width, height)| width > 0 && height > 0);
        Some(LoadedImage {
            image: Arc::new(Image::from_bytes(format, bytes)),
            dimensions,
        })
    }
}

#[derive(IntoElement)]
pub(super) struct MessageImage {
    pub preview_host: Entity<super::super::image_preview::PreviewHost>,
    pub id: String,
    pub source: ImageSource,
}

#[derive(IntoElement)]
pub(super) struct ToolImage {
    pub id: String,
    pub source: ImageSource,
}

struct LoadedImage {
    image: Arc<Image>,
    dimensions: Option<(u32, u32)>,
}

enum Load {
    Loading,
    Ready(LoadedImage),
    Unavailable,
}

struct ImageState {
    source: ImageSource,
    load: Load,
    _task: Task<()>,
}

impl ImageState {
    fn start(source: ImageSource, cx: &mut Context<Self>) -> Self {
        let input = source.clone();
        let decode = cx.background_spawn(async move { input.decode() });
        let task = cx.spawn(async move |owner, cx| {
            let load = decode.await.map_or(Load::Unavailable, Load::Ready);
            let _ = owner.update(cx, |state, cx| {
                state.load = load;
                cx.notify();
            });
        });
        Self {
            source,
            load: Load::Loading,
            _task: task,
        }
    }

    fn for_element(
        id: &str,
        source: ImageSource,
        window: &mut Window,
        cx: &mut App,
    ) -> Entity<Self> {
        let state = window.use_keyed_state(SharedString::from(id.to_owned()), cx, |_, cx| {
            Self::start(source.clone(), cx)
        });
        if state.read(cx).source != source {
            state.update(cx, |state, cx| *state = Self::start(source, cx));
        }
        state
    }
}

impl RenderOnce for MessageImage {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = ImageState::for_element(&self.id, self.source, window, cx);
        let unavailable = t(cx, "tool-detail-image-unavailable");
        let load = &state.read(cx).load;
        let Load::Ready(LoadedImage {
            image,
            dimensions: Some(dimensions),
        }) = load
        else {
            return match load {
                Load::Loading => div()
                    .flex()
                    .justify_center()
                    .items_center()
                    .size(rems(10.))
                    .child(Spinner::new().small())
                    .into_any_element(),
                _ => div().text_sm().child(unavailable).into_any_element(),
            };
        };
        let preview_host = self.preview_host;
        let dimensions = *dimensions;
        let (width, height) = (dimensions.0 as f32, dimensions.1 as f32);
        // Reserve the actual aspect ratio before pixels decode, keeping virtual rows stable.
        let scale = (12. / width).min(10. / height);
        let image = image.clone();
        let preview = image.clone();
        let label = t(cx, "image-preview-open");
        Button::new(self.id)
            .ghost()
            .p_0()
            .w(rems(width * scale))
            .h(rems(height * scale))
            .rounded(cx.theme().radius_lg)
            .overflow_hidden()
            .accessibility_label(label.clone())
            .tooltip(label.clone())
            .child(
                img(image)
                    .size_full()
                    .rounded(cx.theme().radius_lg)
                    .object_fit(ObjectFit::Contain)
                    .with_fallback(move || div().child(unavailable.clone()).into_any_element()),
            )
            .on_click(move |_, window, cx| {
                super::super::image_preview::open_message(
                    &preview_host,
                    preview.clone(),
                    dimensions,
                    window,
                    cx,
                );
            })
            .into_any_element()
    }
}

impl RenderOnce for ToolImage {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = ImageState::for_element(&self.id, self.source, window, cx);
        let unavailable = t(cx, "tool-detail-image-unavailable");
        match &state.read(cx).load {
            Load::Loading => div()
                .flex()
                .justify_center()
                .items_center()
                .w_full()
                .h_64()
                .child(Spinner::new().small())
                .into_any_element(),
            Load::Ready(loaded) => img(loaded.image.clone())
                .w_full()
                .h_64()
                .object_fit(ObjectFit::Contain)
                .with_fallback(move || div().child(unavailable.clone()).into_any_element())
                .into_any_element(),
            Load::Unavailable => div().child(unavailable).into_any_element(),
        }
    }
}
