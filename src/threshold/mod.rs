mod percent_black;
mod mean_iterative;

use crate::{threshold::mean_iterative::MeanIterative, volume::histogram::Histogram};
use eframe::egui;
use percent_black::PercentBlack;

pub trait ThresholdMethod {
    fn name(&self) -> &'static str;
    /// T for this histogram: samples below T go black, T and above go white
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
    vec![Box::new(Manual { t: 127 }), Box::new(PercentBlack::new(50.0)), Box::new(MeanIterative{})]
}
