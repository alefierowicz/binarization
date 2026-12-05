use std::array;

use crate::volume::Volume;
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
}
