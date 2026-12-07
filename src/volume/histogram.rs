use std::array;

use crate::volume::Volume;
use crate::volume::point::GREY_LUMINANCE;
pub struct Histogram {
    counts: Vec<u64>,
    total: u64,
}

impl Histogram {
    // getters
    pub fn total(&self) -> u64 {
        self.total
    }

    pub fn maxval(&self) -> u16 {
        (self.counts.len() - 1) as u16
    }

    // expect instead of typical error handling since volume::new() already rejects a 0x0 image.
    // something must have gone TERRIBLY wrong if we're here and have no non-zero bins
    pub fn min(&self) -> u16 {
        self.counts.iter().position(|&c| c > 0).expect("histogram is empty") as u16
    }

    pub fn max(&self) -> u16 {
        self.counts.iter().rposition(|&c| c > 0).expect("histogram is empty") as u16
    }

    /// groups the bins into at most `max_bars` bars for display.
    /// each bar is (centre, height, width), with centre and width in the image's own units
    pub fn display_bins(&self, max_bars: usize) -> Vec<(f64, f64, f64)> {
        let group_size = self.counts.len().div_ceil(max_bars);
        self.counts
            .chunks(group_size)
            .enumerate()
            .map(|(i, chunk)| {
                let height = chunk.iter().sum::<u64>() as f64;
                let width = chunk.len() as f64;
                let start = (i * group_size) as f64;

                let centre = start + (chunk.len() - 1) as f64 / 2.0;
                (centre, height, width)
            })
            .collect()
    }

    // entry i is how many samples are <= i
    pub fn cumulative(&self) -> Vec<u64> {
        self.counts
            .iter()
            .scan(0u64, |sum, &count| {
                *sum += count;
                Some(*sum)
            })
            .collect()
    }

    pub fn range_mean(&self, lo: usize, hi: usize) -> Option<f64> {
        let range = &self.counts[lo..hi];
        let count: u64 = range.iter().sum();
        if count == 0 {
            return None;
        }
        let weighted: f64 = range.iter().enumerate().map(|(i, &v)| (lo + i) as f64 * v as f64).sum();

        Some(weighted / count as f64)
    }
}

impl Volume {
    pub fn histograms(&self) -> [Histogram; 3] {
        let mut channels: [Vec<u64>; 3] = array::from_fn(|_| vec![0; self.maxval as usize + 1]);
        for chunk in self.data.chunks_exact(3) {
            for c in 0..3 {
                channels[c][chunk[c] as usize] += 1;
            }
        }
        channels.map(|counts| Histogram { counts, total: (self.w * self.h) as u64 })
    }

    pub fn grey_histogram(&self) -> Histogram {
        let [grey, _, _] = self.greyscale(GREY_LUMINANCE).histograms();
        grey
    }

    pub fn stretch(&self) -> Volume {
        let histograms = self.histograms();
        let edges: [(f64, f64); 3] = histograms.each_ref().map(|h| (h.min() as f64, h.max() as f64));
        let maxval = self.maxval as f64;

        self.map_point(|c, r| {
            let (lo, hi) = edges[c];
            // a single-value channel has nothing to stretch (and would divide by zero)
            if lo == hi { r } else { (r - lo) / (hi - lo) * maxval }
        })
    }

    /// each value maps to its share of the cumulative count,
    /// so the output histogram comes out as flat as the integer values allow
    pub fn equalize(&self) -> Volume {
        let histograms = self.histograms();
        let tables = histograms.each_ref().map(|h| {
            let cdf = h.cumulative();
            let cdf_min = cdf[h.min() as usize] as f64;
            (cdf, cdf_min, h.total() as f64)
        });
        let maxval = self.maxval as f64;

        self.map_point(|c, r| {
            let (cdf, cdf_min, total) = &tables[c];
            if total == cdf_min { r } else { (cdf[r as usize] as f64 - cdf_min) / (total - cdf_min) * maxval }
        })
    }
}
