use crate::{threshold::ThresholdMethod, volume::histogram::Histogram};
use eframe::egui;

/// T picked directly by the user
pub struct Manual {
    t: u16,
}

impl Manual {
    pub fn new(t: u16) -> Self {
        Self { t }
    }
}

impl ThresholdMethod for Manual {
    fn name(&self) -> &'static str {
        "manual"
    }

    fn threshold(&self, histogram: &Histogram) -> u16 {
        self.t.min(histogram.maxval())
    }

    fn params(&mut self, ui: &mut egui::Ui, maxval: u16) {
        ui.add(egui::Slider::new(&mut self.t, 0..=maxval).text("threshold"));
    }
}
