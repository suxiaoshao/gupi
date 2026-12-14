use gpui_kit::*;
use std::{ops::Range, rc::Rc};

use super::content::{Document, Line, LineVariant};

pub(super) struct Metrics {
    pub(super) text: TextStyle,
    pub(super) font_size: Pixels,
    pub(super) line_height: Pixels,
    pub(super) padding: Edges<Pixels>,
    pub(super) gutter_gap: Pixels,
    pub(super) marker_gap: Pixels,
    pub(super) muted_foreground: Hsla,
    pub(super) highlight: Hsla,
    pub(super) danger: Hsla,
    pub(super) selection: Hsla,
}

pub(super) struct Layout {
    rows: Vec<Row>,
    pub(super) size: Size<Pixels>,
    pub(super) line_height: Pixels,
    text_left: Pixels,
    padding: Edges<Pixels>,
}

struct Row {
    bytes: Range<usize>,
    y: Pixels,
    height: Pixels,
    number: Option<ShapedLine>,
    marker: Option<ShapedLine>,
    variant: LineVariant,
    background: Option<Hsla>,
    text: Option<WrappedLine>,
}

impl Layout {
    pub(super) fn build(
        document: &Document,
        start: Option<usize>,
        width: Option<Pixels>,
        wrap: bool,
        metrics: &Metrics,
        window: &mut Window,
    ) -> Rc<Self> {
        let mut muted = metrics.text.clone();
        muted.color = metrics.muted_foreground;
        let mut danger = muted.clone();
        danger.color = metrics.danger;
        let number_width = start.map_or(px(0.), |start| {
            let last = start.saturating_add(document.lines.len().saturating_sub(1));
            // The theme supplies a monospace font. Measure a digit once and reserve
            // the largest displayed width for every row, including wrapped rows.
            let widest = "0".repeat(last.to_string().len());
            shape_label(widest.into(), &muted, metrics.font_size, window).width()
                + metrics.gutter_gap
        });
        let marker_width = if document
            .lines
            .iter()
            .any(|line| line.variant.marker().is_some())
        {
            shape_label("+".into(), &muted, metrics.font_size, window)
                .width()
                .max(shape_label("−".into(), &danger, metrics.font_size, window).width())
                + metrics.marker_gap
        } else {
            px(0.)
        };
        let text_left = metrics.padding.left + marker_width + number_width;
        let wrap_width = width
            .filter(|_| wrap)
            .map(|width| (width - text_left - metrics.padding.right).max(px(1.)));
        let mut y = metrics.padding.top;
        let mut widest = px(0.);
        let rows = document
            .lines
            .iter()
            .enumerate()
            .map(|(index, line)| {
                let raw = &document.source[line.bytes.clone()];
                let number = start.map(|start| {
                    shape_label(
                        start.saturating_add(index).to_string().into(),
                        &muted,
                        metrics.font_size,
                        window,
                    )
                });
                let marker = line.variant.marker().map(|symbol| {
                    let style = if line.variant == LineVariant::Removed {
                        &danger
                    } else {
                        &muted
                    };
                    shape_label(symbol.into(), style, metrics.font_size, window)
                });
                let text = shape_body_line(raw, line, metrics, wrap_width, window);
                // Shaping an empty line may yield no glyphs. It still occupies one row.
                let height = text.as_ref().map_or(metrics.line_height, |line| {
                    line.size(metrics.line_height).height
                });
                if let Some(ref shaped) = text {
                    widest = widest.max(shaped.width());
                }
                let row = Row {
                    bytes: line.bytes.clone(),
                    y,
                    height,
                    number,
                    marker,
                    variant: line.variant,
                    background: line.background,
                    text,
                };
                y += height;
                row
            })
            .collect();
        Rc::new(Self {
            rows,
            size: size(
                width
                    .unwrap_or_default()
                    .max(text_left + widest + metrics.padding.right),
                y + metrics.padding.bottom,
            ),
            line_height: metrics.line_height,
            text_left,
            padding: metrics.padding,
        })
    }

    pub(super) fn index_at(&self, position: Point<Pixels>, source_len: usize) -> usize {
        let row = self
            .rows
            .partition_point(|row| row.y + row.height <= position.y);
        let Some(row) = self.rows.get(row) else {
            return source_len;
        };
        let x = position.x - self.text_left;
        let y = (position.y - row.y).max(px(0.));
        let within = row.text.as_ref().map_or(0, |line| {
            line.closest_index_for_position(point(x, y), self.line_height)
                .unwrap_or_else(|index| index)
        });
        row.bytes.start + within
    }

    pub(super) fn position_for_index(&self, index: usize) -> Point<Pixels> {
        let row_index = self
            .rows
            .partition_point(|row| row.bytes.start <= index)
            .saturating_sub(1);
        let row = &self.rows[row_index];
        let position = row
            .text
            .as_ref()
            .map(|text| {
                let index = index.min(row.bytes.end) - row.bytes.start;
                let mut row_start = 0;
                let mut row_index = 0;
                for boundary in text.wrap_boundaries() {
                    let byte = text.runs()[boundary.run_ix].glyphs[boundary.glyph_ix].index;
                    if byte > index {
                        break;
                    }
                    row_start = byte;
                    row_index += 1;
                }
                point(
                    text.unwrapped_layout.x_for_index(index)
                        - text.unwrapped_layout.x_for_index(row_start),
                    self.line_height * row_index,
                )
            })
            .unwrap_or_default();
        position + point(self.text_left, row.y)
    }

    pub(super) fn paint(
        &self,
        bounds: Bounds<Pixels>,
        selected: Range<usize>,
        caret: Option<usize>,
        metrics: &Metrics,
        window: &mut Window,
        cx: &mut App,
    ) {
        let clip = window.content_mask().bounds;
        let first = self
            .rows
            .partition_point(|row| bounds.origin.y + row.y + row.height <= clip.top());
        let marker_x = bounds.origin.x + self.padding.left;
        let text_x = bounds.origin.x + self.text_left;
        for row in &self.rows[first..] {
            let y = bounds.origin.y + row.y;
            if y >= clip.bottom() {
                break;
            }
            let background = row.background.or(match row.variant {
                LineVariant::Default => None,
                LineVariant::Highlighted | LineVariant::Added => Some(metrics.highlight),
                LineVariant::Removed => Some(metrics.danger.opacity(0.10)),
            });
            if let Some(color) = background {
                let row_bounds = Bounds::new(
                    point(bounds.origin.x, y),
                    size(bounds.size.width, row.height),
                );
                window.paint_quad(fill(row_bounds, color));
            }
            let paint_origin = point(text_x, y);
            if let Some(text) = &row.text {
                let _ = text.paint_background(
                    paint_origin,
                    self.line_height,
                    TextAlign::Left,
                    None,
                    window,
                    cx,
                );
            }
            row.paint_selection(&selected, bounds, paint_origin, metrics, window);
            if let Some(text) = &row.text {
                let _ = text.paint(
                    paint_origin,
                    self.line_height,
                    TextAlign::Left,
                    None,
                    window,
                    cx,
                );
            }
            if let Some(number) = &row.number {
                let origin = point(text_x - metrics.gutter_gap - number.width(), y);
                let _ = number.paint(origin, self.line_height, TextAlign::Left, None, window, cx);
            }
            if let Some(marker) = &row.marker {
                let _ = marker.paint(
                    point(marker_x, y),
                    self.line_height,
                    TextAlign::Left,
                    None,
                    window,
                    cx,
                );
            }
        }
        if let Some(index) = caret {
            let origin = bounds.origin + self.position_for_index(index);
            window.paint_quad(fill(
                Bounds::new(origin, size(px(1.), self.line_height)),
                metrics.text.color,
            ));
        }
    }
}

impl Row {
    fn paint_selection(
        &self,
        selection: &Range<usize>,
        bounds: Bounds<Pixels>,
        origin: Point<Pixels>,
        metrics: &Metrics,
        window: &mut Window,
    ) {
        if selection.is_empty()
            || selection.end <= self.bytes.start
            || selection.start > self.bytes.end
        {
            return;
        }
        let start = selection.start.saturating_sub(self.bytes.start);
        let end = selection.end - self.bytes.start;
        let len = self.bytes.len();
        if let Some(text) = &self.text {
            let layout = &text.unwrapped_layout;
            let mut row_start = 0;
            let boundaries = text
                .wrap_boundaries()
                .iter()
                .map(|boundary| layout.runs[boundary.run_ix].glyphs[boundary.glyph_ix].index)
                .chain([len]);
            for (row, row_end) in boundaries.enumerate() {
                let left = start.max(row_start);
                let right = end.min(row_end);
                let selects_newline = row == text.wrap_boundaries().len() && end > len;
                if left < right || (selects_newline && left == right) {
                    let x_start = layout.x_for_index(row_start);
                    let x_left = origin.x + layout.x_for_index(left) - x_start;
                    let x_right = if selects_newline {
                        bounds.right()
                    } else {
                        origin.x + layout.x_for_index(right) - x_start
                    };
                    paint_selection(
                        x_left,
                        x_right,
                        origin.y + metrics.line_height * row,
                        metrics,
                        window,
                    );
                }
                row_start = row_end;
            }
        } else if end > len {
            paint_selection(origin.x, bounds.right(), origin.y, metrics, window);
        }
    }
}

fn paint_selection(left: Pixels, right: Pixels, y: Pixels, metrics: &Metrics, window: &mut Window) {
    let bounds = Bounds::new(
        point(left.min(right), y),
        size((right - left).abs(), metrics.line_height),
    );
    window.paint_quad(fill(bounds, metrics.selection));
}

fn shape_label(
    text: SharedString,
    style: &TextStyle,
    font_size: Pixels,
    window: &mut Window,
) -> ShapedLine {
    let run = style.to_run(text.len());
    window
        .text_system()
        .shape_line(text, font_size, &[run], None)
}

fn shape_body_line(
    raw: &str,
    line: &Line,
    metrics: &Metrics,
    wrap_width: Option<Pixels>,
    window: &mut Window,
) -> Option<WrappedLine> {
    if raw.is_empty() {
        return None;
    }
    let mut runs = Vec::new();
    let mut offset = 0;
    for (range, highlight) in &line.highlights {
        let start = range.start.max(offset);
        let end = range.end.min(raw.len());
        if start >= end || !raw.is_char_boundary(start) || !raw.is_char_boundary(end) {
            continue;
        }
        if start > offset {
            runs.push(metrics.text.to_run(start - offset));
        }
        runs.push(
            metrics
                .text
                .clone()
                .highlight(*highlight)
                .to_run(end - start),
        );
        offset = end;
    }
    if offset < raw.len() {
        runs.push(metrics.text.to_run(raw.len() - offset));
    }
    window
        .text_system()
        .shape_text(raw.into(), metrics.font_size, &runs, wrap_width, None)
        .ok()?
        .into_iter()
        .next()
}
