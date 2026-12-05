use std::array;

use crate::volume::Volume;
pub struct Histogram {
    counts: Vec<u64>,
    total: u64,
}

impl Volume {
    pub fn histograms(&self) -> [Histogram; 3] {
        let mut channels: [Vec<u64>; 3] = array::from_fn(|_| vec![0; self.maxval as usize+1]);
        for chunk in self.data.chunks_exact(3) {
            for c in 0..3 {
                channels[c][chunk[c] as usize] += 1;
            }
        }
        channels.map(|c| Histogram { counts: c, total: (self.w * self.h) as u64 })
    }
}
