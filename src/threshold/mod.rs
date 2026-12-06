use crate::volume::histogram::Histogram;
use eframe::egui;

pub trait ThresholdMethod {
    fn name(&self) -> &'static str;
    fn threshold(&self, histogram: Histogram) -> u16;
    fn params(&self, ui: &mut egui::Ui, maxval: u16) {}
}
