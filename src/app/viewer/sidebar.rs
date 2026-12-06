use eframe::egui;

use crate::app::ViewerApp;
use crate::theme;

const SIDEBAR_WIDTH: f32 = 280.0;

impl ViewerApp {
    /// left panel: file name and parameters on top, file controls and errors below
    pub(super) fn show_sidebar(&mut self, ui: &mut egui::Ui) {
        egui::Panel::left("sidebar").resizable(false).exact_size(SIDEBAR_WIDTH).show(ui, |ui| {
            if let Some(file) = &self.file {
                ui.heading(&file.name);
                let volume = file.original.volume();
                ui.label(format!("{} x {}, max: {}", volume.width(), volume.height(), volume.maxval()));
                // same pane size either way, so the current fit stays valid
                ui.checkbox(&mut self.show_original, "show original");
                ui.separator();
            }

            let full_width = egui::vec2(ui.available_width(), 0.0);
            if ui.add(egui::Button::new("open file").min_size(full_width)).clicked() {
                self.open_dialog();
            }
            if ui.add(egui::Button::new("export to JPEG").min_size(full_width)).clicked() {
                self.save_dialog();
            }
            ui.add(egui::Slider::new(&mut self.jpeg_quality, 1..=100).text("JPEG quality"));

            if self.file.is_some() {
                ui.separator();
                section_header(ui, "histogram");
                // two buttons side by side, each half the sidebar
                let half_width = egui::vec2((ui.available_width() - ui.spacing().item_spacing.x) / 2.0, 0.0);
                ui.horizontal(|ui| {
                    if ui.add(egui::Button::new("stretch").min_size(half_width)).clicked() {
                        self.apply_to_result(|v| Ok(v.stretch()));
                    }
                    if ui.add(egui::Button::new("equalize").min_size(half_width)).clicked() {
                        self.apply_to_result(|v| Ok(v.equalize()));
                    }
                });

                ui.separator();
                if ui.add(egui::Button::new("reset").min_size(full_width)).clicked() {
                    self.reset_result();
                }
            }

            if let Some(msg) = &self.error {
                ui.separator();
                ui.colored_label(ui.visuals().error_fg_color, msg);
            }
        });
    }
}

/// bold heading at the start of a sidebar section
fn section_header(ui: &mut egui::Ui, text: &str) {
    ui.add_space(4.0);
    ui.label(egui::RichText::new(text).size(16.0).family(egui::FontFamily::Name(theme::BOLD.into())));
    ui.add_space(4.0);
}
