use crate::volume::Volume;
pub const GREY_LUMINANCE: [f64; 3] = [0.299, 0.587, 0.114];

impl Volume {
    pub(super) fn map_point(&self, t: impl Fn(usize, f64) -> f64) -> Volume {
        let tables = [0, 1, 2].map(|c| build_table(self.maxval, |r| t(c, r)));
        let new_data: Vec<u16> = self.data.iter().enumerate().map(|(i, &v)| tables[i % 3][v as usize]).collect();

        Volume { h: self.h, w: self.w, maxval: self.maxval, data: new_data }
    }

    pub fn greyscale(&self, weights: [f64; 3]) -> Volume {
        let mut out = Vec::with_capacity(self.data.len());
        for chunk in self.data.chunks_exact(3) {
            let grey = chunk.iter().zip(weights).map(|(&v, w)| v as f64 * w).sum::<f64>();
            let g = grey.round().clamp(0.0, self.maxval as f64) as u16;
            out.extend_from_slice(&[g, g, g]);
        }

        Volume { h: self.h, w: self.w, maxval: self.maxval, data: out }
    }

    pub fn binarize(&self, t: u16) -> Volume {
        let grey = self.greyscale(GREY_LUMINANCE);
        let (t, maxval) = (t as f64, self.maxval as f64);

        // samples below T go black, T and above go white
        grey.map_point(|_, r| if r < t { 0.0 } else { maxval })
    }
}

/// building lookup tables for map_point to use and cut down on calculations
fn build_table(maxval: u16, t: impl Fn(f64) -> f64) -> Vec<u16> {
    let mut table = Vec::with_capacity(maxval as usize + 1);
    for r in 0..=maxval {
        let s = t(r as f64);
        let s = s.clamp(0.0, maxval as f64);
        table.push(s.round() as u16);
    }
    table
}
