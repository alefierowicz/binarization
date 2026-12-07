use eframe::egui;

use super::{HistogramMode, View};
use crate::app::ViewerApp;
use crate::app::layer::Layer;
use crate::theme;
use crate::volume::Volume;
use crate::volume::histogram::Histogram;
use egui_plot::{Bar, BarChart, ColorConflictHandling, Corner, Legend, Plot, VLine, uniform_grid_spacer};

const MIN_LABEL_ZOOM: f32 = 30.0;
const PANE_GAP: f32 = 8.0;
const HISTOGRAM_BARS: usize = 256;
const GHOST_ALPHA: u8 = 30;
const RESULT_ALPHA: u8 = 160;

impl View {
    /// zoom and offset that fit the whole image into a pane, centered
    fn fit(pane: egui::Vec2, image: egui::Vec2) -> Self {
        let zoom = (pane.x / image.x).min(pane.y / image.y);
        let offset = (pane - image * zoom) / 2.0;
        // ^ measured from left to right, divided by two so the image is centered
        Self { zoom, offset }
    }

    /// dragging and scroll-zooming on one pane. the offset is measured from the pane's
    /// top-left corner, so one View works for every pane of the same size
    fn handle_input(&mut self, ui: &egui::Ui, rect: egui::Rect, response: &egui::Response) {
        self.offset += response.drag_delta();

        if let Some(cursor) = response.hover_pos() {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);

            if scroll != 0.0 {
                let factor = (scroll * 0.002).exp();
                let cursor_in_pane = cursor - rect.min;
                self.offset = cursor_in_pane - (cursor_in_pane - self.offset) * factor;
                self.zoom *= factor;
            }
        }
    }
}

/// splits the canvas into `count` equally wide panes with a gap between them
fn split(area: egui::Rect, count: usize) -> Vec<egui::Rect> {
    let width = (area.width() - PANE_GAP * (count - 1) as f32) / count as f32;
    (0..count)
        .map(|i| {
            let left = area.min.x + i as f32 * (width + PANE_GAP);
            egui::Rect::from_min_size(egui::pos2(left, area.min.y), egui::vec2(width, area.height()))
        })
        .collect()
}

impl ViewerApp {
    /// central panel: the image (result, or the original when toggled) on the left,
    /// the result's histogram on the right
    pub(super) fn show_canvas(&mut self, ui: &mut egui::Ui) {
        // before `&mut self.view` is borrowed below, which would block this `&self` call
        let threshold = self.current_threshold();
        let Some(file) = &self.file else { return };

        egui::CentralPanel::default().show(ui, |ui| {
            let (title, layer) =
                if self.show_original { ("original", &file.original) } else { ("result", &file.result) };

            let rects = split(ui.available_rect_before_wrap(), 2);
            let (image_rect, histogram_rect) = (rects[0], rects[1]);

            // only the image pane takes pan/zoom input - the plot handles its own
            let response = ui.allocate_rect(image_rect, egui::Sense::click_and_drag());

            if self.view.is_none() || response.double_clicked() {
                let volume = layer.volume();
                let image_size = egui::vec2(volume.width() as f32, volume.height() as f32);
                self.view = Some(View::fit(image_rect.size(), image_size));
            }
            let Some(view) = &mut self.view else { return };
            view.handle_input(ui, image_rect, &response);
            Self::paint_pane(ui, image_rect, title, layer, view);

            // the plot gets its own child ui, limited to the right pane
            ui.scope_builder(egui::UiBuilder::new().max_rect(histogram_rect), |ui| {
                Self::show_histogram(
                    ui,
                    &file.original,
                    &file.result,
                    threshold,
                    &mut self.histogram_mode,
                    &mut self.channels,
                );
            });
        });
    }

    /// right pane: the result's histogram (R/G/B or luma), with the original's drawn faintly
    /// behind it, the threshold line on top, and the mode / channel controls in the corner
    fn show_histogram(
        ui: &mut egui::Ui,
        original: &Layer,
        result: &Layer,
        threshold: Option<u16>,
        mode: &mut HistogramMode,
        channels: &mut [bool; 3],
    ) {
        // same order as histograms(): R, G, B
        const CHANNELS: [(&str, [u8; 3]); 3] = [("R", [255, 0, 0]), ("G", [0, 255, 0]), ("B", [0, 0, 255])];
        const GREY: [u8; 3] = [200, 200, 200];
        // width : height of the plot - a histogram reads better wide than tall
        const ASPECT: f32 = 1.5;

        // what gets drawn: (name, colour, original's histogram, result's histogram)
        let series: Vec<(&str, [u8; 3], &Histogram, &Histogram)> = match *mode {
            HistogramMode::Grey => vec![("luma", GREY, original.grey_histogram(), result.grey_histogram())],
            HistogramMode::Rgb => CHANNELS
                .iter()
                .zip(original.histograms())
                .zip(result.histograms())
                .zip(channels.iter())
                .filter(|(_, on)| **on)
                .map(|(((&(name, rgb), orig), res), _)| (name, rgb, orig, res))
                .collect(),
        };

        let maxval = result.histograms()[0].maxval() as f64;
        // tallest bar of whatever is drawn, so the y range fits it
        let tallest = series
            .iter()
            .flat_map(|&(_, _, orig, res)| [orig, res])
            .flat_map(|histogram| histogram.display_bins(HISTOGRAM_BARS))
            .map(|(_, height, _)| height)
            .fold(1.0, f64::max);

        // fixed aspect instead of filling the tall pane, centred vertically
        let width = ui.available_width();
        let height = (width / ASPECT).min(ui.available_height());
        ui.add_space((ui.available_height() - height) / 2.0);

        let unit = (maxval + 1.0) / HISTOGRAM_BARS as f64;
        let x_steps = [8.0 * unit, 32.0 * unit, 64.0 * unit];

        let plot = Plot::new("histogram")
            .width(width)
            .height(height)
            .x_grid_spacer(uniform_grid_spacer(move |_| x_steps))
            .allow_zoom(false)
            .allow_drag(false)
            .allow_scroll(false)
            .allow_boxed_zoom(false)
            .legend(
                // top-left, the controls take the top-right corner
                Legend::default()
                    .position(Corner::LeftTop)
                    .color_conflict_handling(ColorConflictHandling::PickLast)
                    .follow_insertion_order(true),
            )
            .show(ui, |plot_ui| {
                plot_ui.set_plot_bounds_x(-0.5..=maxval + 0.5);
                plot_ui.set_plot_bounds_y(0.0..=tallest * 1.05);

                // original first, so the result is drawn over it
                for (is_original, alpha, suffix) in [(true, GHOST_ALPHA, " (original)"), (false, RESULT_ALPHA, "")] {
                    for &(name, [r, g, b], orig, res) in &series {
                        let histogram = if is_original { orig } else { res };
                        let color = egui::Color32::from_rgba_unmultiplied(r, g, b, alpha);
                        let tooltip = format!("{name}{suffix}");
                        plot_ui.bar_chart(Self::build_bar_chart(histogram, name, &tooltip, color));
                    }
                }

                // after the bars so it's drawn on top. bar T is centred on T and goes black,
                // so the actual cut is its right edge, T + 0.5
                if let Some(t) = threshold {
                    plot_ui.vline(VLine::new(format!("T = {t}"), t as f64 + 0.5).color(theme::ACCENT).width(2.0));
                }
            });

        // controls over the plot's top-right corner, added after it so they get the clicks
        let corner = plot.response.rect.shrink(8.0);
        let builder = egui::UiBuilder::new().max_rect(corner).layout(egui::Layout::right_to_left(egui::Align::Min));
        ui.scope_builder(builder, |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.horizontal(|ui| {
                    egui::ComboBox::from_id_salt("histogram_mode").selected_text(mode.label()).show_ui(ui, |ui| {
                        for option in HistogramMode::ALL {
                            ui.selectable_value(mode, option, option.label());
                        }
                    });
                    if *mode == HistogramMode::Rgb {
                        for (on, (name, [r, g, b])) in channels.iter_mut().zip(CHANNELS) {
                            let text = egui::RichText::new(name).color(egui::Color32::from_rgb(r, g, b));
                            ui.toggle_value(on, text);
                        }
                    }
                });
            });
        });
    }

    fn build_bar_chart(histogram: &Histogram, name: &str, tooltip: &str, color: egui::Color32) -> BarChart {
        let bins = histogram.display_bins(HISTOGRAM_BARS);
        let bars = bins
            .into_iter()
            .map(|(centre, height, width)| Bar::new(centre, height).width(width).fill(color).stroke(egui::Stroke::NONE))
            .collect();

        let tooltip = tooltip.to_owned();
        BarChart::new(name, bars).color(color).element_formatter(Box::new(move |bar, _| {
            // a bar covers `bar_width` values centred on `argument`
            let first = (bar.argument - (bar.bar_width - 1.0) / 2.0).round();
            let last = first + bar.bar_width - 1.0;
            if bar.bar_width <= 1.0 {
                format!("{tooltip}  {first}: {}", bar.value)
            } else {
                format!("{tooltip}  {first}-{last}: {}", bar.value)
            }
        }))
    }

    fn paint_pane(ui: &egui::Ui, rect: egui::Rect, title: &str, layer: &Layer, view: &View) {
        let painter = ui.painter_at(rect);

        let Some(texture) = layer.texture() else { return };
        let image_size = texture.resolution_vec2();
        let image_rect = egui::Rect::from_min_size(rect.min + view.offset, image_size * view.zoom);
        let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
        painter.image(texture.id(), image_rect, uv, egui::Color32::WHITE);

        if view.zoom >= MIN_LABEL_ZOOM {
            Self::draw_pixel_values(&painter, rect, image_rect, view.zoom, layer.volume());
        }

        // title in the top-left corner, with a shadow so it reads on any image
        let pos = rect.left_top() + egui::vec2(8.0, 8.0);
        let font = egui::FontId::proportional(14.0);
        painter.text(pos + egui::vec2(1.0, 1.0), egui::Align2::LEFT_TOP, title, font.clone(), egui::Color32::BLACK);
        painter.text(pos, egui::Align2::LEFT_TOP, title, font, egui::Color32::WHITE);
    }

    fn draw_pixel_values(
        painter: &egui::Painter,
        rect: egui::Rect,
        image_rect: egui::Rect,
        zoom: f32,
        volume: &Volume,
    ) {
        let image_size = egui::vec2(volume.width() as f32, volume.height() as f32);
        let first = ((rect.min - image_rect.min) / zoom).floor().max(egui::Vec2::ZERO);

        let last = ((rect.max - image_rect.min) / zoom).ceil().min(image_size);
        let font = egui::FontId::monospace(10.0);

        for y in first.y as usize..last.y as usize {
            for x in first.x as usize..last.x as usize {
                let Some(val) = volume.pixel_value(x, y) else {
                    continue;
                };

                let text = format!("{}\n{}\n{}", val[0], val[1], val[2]);
                let center = image_rect.min + egui::vec2(x as f32 + 0.5, y as f32 + 0.5) * zoom;
                // cool shadow
                painter.text(
                    center + egui::vec2(1.0, 1.0),
                    egui::Align2::CENTER_CENTER,
                    &text,
                    font.clone(),
                    egui::Color32::BLACK,
                );
                painter.text(center, egui::Align2::CENTER_CENTER, &text, font.clone(), egui::Color32::WHITE);
            }
        }
    }
}
