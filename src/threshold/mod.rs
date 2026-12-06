use crate::volume::histogram::Histogram;
use eframe::egui;

pub trait ThresholdMethod {
    fn name(&self) -> &'static str;
    fn threshold(&self, histogram: &Histogram) -> u16;
    fn params(&mut self, _ui: &mut egui::Ui, _maxval: u16) {}
}

pub struct Manual {
    t: u16,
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

pub fn all() -> Vec<Box<dyn ThresholdMethod>> {
    vec![Box::new(Manual { t: 127 })]
}
