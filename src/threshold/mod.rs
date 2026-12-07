mod manual;
mod mean_iterative;
mod percent_black;

use crate::volume::histogram::Histogram;
use eframe::egui;
use manual::Manual;
use mean_iterative::MeanIterative;
use percent_black::PercentBlack;

pub trait ThresholdMethod {
    fn name(&self) -> &'static str;
    /// T for this histogram: samples below T go black, T and above go white
    fn threshold(&self, histogram: &Histogram) -> u16;
    fn params(&mut self, _ui: &mut egui::Ui, _maxval: u16) {}
}

/// every method, in dropdown order. a new method only needs a line here
pub fn all() -> Vec<Box<dyn ThresholdMethod>> {
    vec![Box::new(Manual::new(127)), Box::new(PercentBlack::new(50.0)), Box::new(MeanIterative)]
}
