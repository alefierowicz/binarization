use crate::{threshold::ThresholdMethod, volume::histogram::Histogram};

pub struct MeanIterative;

impl ThresholdMethod for MeanIterative {
    fn name(&self) -> &'static str {
        "mean iterative"
    }

    fn threshold(&self, histogram: &Histogram) -> u16 {
        let len = histogram.maxval() as usize + 1;
        let mut t = histogram.range_mean(0, len).expect("the whole histogram can never be empty.").round() as usize;
        for _ in 0..100 {
            let (Some(below), Some(above)) = (histogram.range_mean(0, t), histogram.range_mean(t, len)) else {
                break;
            };
            let next = ((below + above) / 2.0).round() as usize;
            if next == t {
                break;
            }

            t = next;
        }
        t as u16
    }
}
