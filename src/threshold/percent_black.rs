use crate::threshold::ThresholdMethod;
use crate::volume::histogram::Histogram;
use eframe::egui;

/// T is the smallest value with at least `percent` of all samples below it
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

        if target <= 0.0 {
            return 0;
        }
        // first value whose cumulative count (samples <= it) reaches the target.
        let last_black = cdf.iter().position(|&count| count as f64 >= target).expect("cdf never reaches total");

        // black is `< T`, so T sits one above the last black value.
        (last_black + 1).min(histogram.maxval() as usize) as u16
    }

    fn params(&mut self, ui: &mut egui::Ui, _maxval: u16) {
        ui.add(egui::Slider::new(&mut self.percent, 0.0..=100.0).text("% black"));
    }
}
