//! Compact message thumbnails; the Pi message remains the image authority.
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::Sizable;
use gpui_kit::component::button::Button;
use gpui_kit::component::button::ButtonVariants;
use gpui_kit::component::message_scroller::MessageScrollerState;
use gpui_kit::component::spinner::Spinner;
use gpui_kit::*;
use gupi_conversation::history::DisplayMessage;
use gupi_settings::i18n::t;
use serde_json::Value;
use std::io::Cursor;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub(super) struct ImageSource {
    message: Arc<Value>,
    index: usize,
    history_entry: Option<String>,
}

impl PartialEq for ImageSource {
    fn eq(&self, other: &Self) -> bool {
        self.index == other.index
            && match (&self.history_entry, &other.history_entry) {
                (Some(entry), Some(other)) => entry == other,
                (None, None) => Arc::ptr_eq(&self.message, &other.message),
                _ => false,
            }
    }
}

impl ImageSource {
    pub(super) fn from_message(message: &DisplayMessage, index: usize) -> Self {
        Self {
            message: message.value.clone(),
            index,
            // Pi's persisted entry is stable across transcript snapshots.
            // A live update can temporarily replace its payload under the same ID.
            history_entry: message
                .entry
                .as_ref()
                .filter(|_| message.live_revision() == 0)
                .cloned(),
        }
    }

    pub(super) fn from_tool_result(result: Arc<Value>, index: usize) -> Self {
        Self {
            message: result,
            index,
            history_entry: None,
        }
    }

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
    pub row: ImageRow,
}

#[derive(Clone)]
pub(super) struct ImageRow {
    id: String,
    positions: super::RowPositions,
    scroller: WeakEntity<MessageScrollerState>,
}

impl ImageRow {
    pub(super) fn new(id: &str, view: &super::super::SessionView) -> Self {
        Self {
            id: id.to_owned(),
            positions: view.row_positions.clone(),
            scroller: view.scroller.downgrade(),
        }
    }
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
    fn start(source: ImageSource, row: Option<ImageRow>, cx: &mut Context<Self>) -> Self {
        let input = source.clone();
        let decode = cx.background_spawn(async move { input.decode() });
        let task = cx.spawn(async move |owner, cx| {
            let load = decode.await.map_or(Load::Unavailable, Load::Ready);
            let _ = owner.update(cx, |state, cx| {
                state.load = load;
                if let Some(row) = row {
                    super::remeasure_row(&row.scroller, &row.positions, &row.id, cx);
                }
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
        row: Option<ImageRow>,
        window: &mut Window,
        cx: &mut App,
    ) -> Entity<Self> {
        let state = window.use_keyed_state(SharedString::from(id.to_owned()), cx, |_, cx| {
            Self::start(source.clone(), row.clone(), cx)
        });
        if state.read(cx).source != source {
            state.update(cx, |state, cx| *state = Self::start(source, row, cx));
        }
        state
    }
}

impl RenderOnce for MessageImage {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = ImageState::for_element(&self.id, self.source, Some(self.row), window, cx);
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
        // Reserve the final thumbnail bounds before GPUI decodes the pixels.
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
        let state = ImageState::for_element(&self.id, self.source, None, window, cx);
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

#[cfg(test)]
mod tests {
    use super::ImageState;

    #[gpui_kit::test]
    fn appending_a_message_keeps_the_loaded_history_thumbnail(cx: &mut gpui_kit::TestAppContext) {
        use super::super::super::panes::tests::setup_initialized;
        use base64::Engine as _;
        use gpui_kit::test::TestWindowExt as _;
        use serde_json::json;
        use std::cell::Cell;
        use std::rc::Rc;

        let mut png = std::io::Cursor::new(Vec::new());
        image::DynamicImage::new_rgb8(240, 10)
            .write_to(&mut png, image::ImageFormat::Png)
            .unwrap();
        let data = base64::engine::general_purpose::STANDARD.encode(png.get_ref());
        let completed = Rc::new(Cell::new(0));
        // The load completion also requests a row remeasurement.
        let _watch = cx.update(|cx| {
            cx.observe_new::<ImageState>({
                let completed = completed.clone();
                move |_, _, cx| {
                    let completed = completed.clone();
                    cx.observe_self(move |_, _| completed.set(completed.get() + 1))
                        .detach();
                }
            })
        });
        let (home, visual) = setup_initialized(
            cx,
            Default::default(),
            false,
            |home, window, cx| {
                home.update(cx, |home, cx| {
                home.state.update(cx, |state, _| {
                    let session = state.sessions_for_test().get_mut("empty").unwrap();
                    session.replace_entries_for_test(serde_json::from_value(json!({
                        "leafId": "photo",
                        "entries": [{
                            "id": "photo",
                            "parentId": null,
                            "type": "message",
                            "timestamp": "2026-12-02T00:00:00Z",
                            "message": {
                                "role": "user",
                                "timestamp": 1,
                                "content": [{"type": "image", "mimeType": "image/png", "data": data}],
                            },
                        }],
                    })).unwrap());
                    *session.content_revision_for_test() += 1;
                });
                home.sync(false, window, cx);
            });
            },
        );
        const PHOTO: &str = "user-image-empty-photo-0";
        visual.run_until_parked();
        let size = visual.update(|window, cx| {
            window.render_frame(cx);
            window.find(PHOTO).bounds().size
        });
        assert_eq!(completed.get(), 1);

        let first_frame = visual.update(|window, cx| {
            home.update(cx, |home, cx| {
                home.state.update(cx, |state, _| {
                    let session = state.sessions_for_test().get_mut("empty").unwrap();
                    session.receive_message_for_test(
                        "message_end",
                        &json!({
                            "message": {
                                "role": "user",
                                "timestamp": 2,
                                "content": "Following message",
                            },
                        }),
                    );
                    *session.content_revision_for_test() += 1;
                });
                home.sync(false, window, cx);
            });
            window.render_frame(cx);
            assert!(window.find("user-text-empty-live-user-2").visible());
            window
                .try_find(PHOTO)
                .map(|thumbnail| thumbnail.bounds().size)
        });
        visual.run_until_parked();
        assert_eq!(
            (first_frame, completed.get()),
            (Some(size), 1),
            "appending a message must keep the old thumbnail ready without completing another load"
        );
    }

    #[gpui_kit::test]
    fn offscreen_user_image_load_updates_transcript_scroll_geometry(
        cx: &mut gpui_kit::TestAppContext,
    ) {
        use super::super::super::panes::tests::setup_initialized;
        use base64::Engine as _;
        use gpui_kit::test::TestWindowExt as _;
        use gpui_kit::{ScrollDelta, point, px, rems};
        use gupi_conversation::history::DisplayMessage;
        use std::cell::Cell;
        use std::rc::Rc;

        let mut png = std::io::Cursor::new(Vec::new());
        image::DynamicImage::new_rgb8(240, 10)
            .write_to(&mut png, image::ImageFormat::Png)
            .unwrap();
        let images = [
            (
                "photo",
                1,
                base64::engine::general_purpose::STANDARD.encode(png.get_ref()),
            ),
            ("unavailable", 2, "!".to_owned()),
        ];
        let (home, visual) = setup_initialized(cx, Default::default(), false, |_, _, _| {});
        let (scroller, _watch) = visual.update(|window, cx| {
            let scroller = home.update(cx, |home, cx| {
                home.state.update(cx, |state, _| {
                    let session = state.sessions_for_test().get_mut("empty").unwrap();
                    session.mark_transcript_message_for_test();
                    session.live_for_test().extend(images.into_iter().map(|(id, timestamp, data)| {
                        DisplayMessage::new(
                            id.into(),
                            serde_json::json!({
                                "role": "user",
                                "timestamp": timestamp,
                                "content": [{ "type": "image", "mimeType": "image/png", "data": data }],
                            }),
                        )
                    }));
                    session.live_for_test().extend((0..50).map(|index| {
                        DisplayMessage::new(
                            format!("summary-{index}"),
                            serde_json::json!({
                                "role": "compaction",
                                "content": format!("Summary {index}"),
                            }),
                        )
                    }));
                    *session.content_revision_for_test() += 1;
                });
                home.sync(false, window, cx);
                home.views["empty"].scroller.clone()
            });
            scroller.update(cx, |state, cx| assert!(state.scroll_to_item(0, cx)));
            // Choose the next scroll anchor as the second image finishes, before
            // GPUI's headless test app can synchronously redraw visible rows.
            let completed = Rc::new(Cell::new(0));
            let watch = cx.observe_new::<ImageState>({
                let scroller = scroller.downgrade();
                move |_, _, cx| {
                    let completed = completed.clone();
                    let scroller = scroller.clone();
                    cx.observe_self(move |_, cx| {
                        completed.set(completed.get() + 1);
                        if completed.get() == 2 {
                            let _ = scroller.update(cx, |state, cx| state.scroll_to_item(2, cx));
                        }
                    })
                    .detach();
                }
            });
            window.render_frame(cx);
            assert!(window.find("user-images-empty-photo").visible());
            assert!(window.find("user-images-empty-unavailable").visible());
            assert!(window.try_find("user-image-empty-photo-0").is_none());
            (scroller, watch)
        });

        visual.run_until_parked();
        visual.update(|window, cx| {
            window.render_frame(cx);
            assert!(window.find("summary-details-summary-0").visible());
            assert_eq!(scroller.read(cx).logical_scroll_top().item_ix, 2);
            // This covers both completed rows, but misses the top if either
            // row still uses its 10-rem loading placeholder.
            let distance = rems(10.).to_pixels(window.rem_size());
            window.scroll(
                "summary-details-summary-0",
                ScrollDelta::Pixels(point(px(0.), distance)),
                cx,
            );
            let top = scroller.read(cx).logical_scroll_top();
            assert_eq!(
                (top.item_ix, top.offset_in_item),
                (0, px(0.)),
                "scrolling back by more than the completed image rows' height must reach the top"
            );
        });
        visual.run_until_parked();
        visual.update(|window, cx| {
            window.render_frame(cx);
            assert!(window.find("user-image-empty-photo-0").visible());
            assert!(window.find("user-images-empty-unavailable").visible());
        });
    }
}
