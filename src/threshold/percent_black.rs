use crate::threshold::ThresholdMethod;
use crate::volume::histogram::Histogram;
use eframe::egui;

/// T is the lowest value at which `percent` of all samples are at or below it
pub struct PercentBlack {
    percent: f64,
}

impl PercentBlack {
    pub fn new(percent: f64) -> Self {
        Self { percent }
    }
}

impl ThresholdMethod for PercentBlack {
    fn name(&self) -> &'static str {
        "percent black"
    }

    fn threshold(&self, histogram: &Histogram) -> u16 {
        let cdf = histogram.cumulative();
        let target = self.percent / 100.0 * histogram.total() as f64;

        // the last cdf entry equals total, which is always >= target, so a match always exists
        cdf.iter().position(|&count| count as f64 >= target).expect("cdf never reaches total") as u16
    }

    fn params(&mut self, ui: &mut egui::Ui, _maxval: u16) {
        ui.add(egui::Slider::new(&mut self.percent, 0.0..=100.0).text("% black"));
    }
}
