//! The modelled DAC's reconstruction filter.

use crate::Svf;

/// The Butterworth sections' Q, by poles / 2.
const QS: [&[f32]; 3] = [
    &[std::f32::consts::FRAC_1_SQRT_2],
    &[0.541_196_1, 1.306_563],
    &[0.517_638_1, std::f32::consts::FRAC_1_SQRT_2, 1.931_851_6],
];

/// A Butterworth low-pass of 0 (off), 2, 4 or 6 poles: cascaded TPT
/// state-variable sections. Off, it is bit-transparent.
#[derive(Clone, Copy, Debug)]
pub struct Reconstruction {
    sections: [Svf; 3],
    /// Sections in use: 0–3.
    order: usize,
}

impl Reconstruction {
    /// `poles` (0, 2, 4 or 6; others round down) at `cutoff` Hz, at rest.
    #[must_use]
    pub fn new(poles: usize, cutoff: f32, sample_rate: f32) -> Self {
        let mut r = Self {
            sections: [Svf::new(cutoff, 0.707, sample_rate); 3],
            order: 0,
        };
        r.set(poles, cutoff, sample_rate);
        r
    }

    /// Change order or cutoff; the sections' state carries over.
    pub fn set(&mut self, poles: usize, cutoff: f32, sample_rate: f32) {
        let order = (poles / 2).min(3);
        if order != self.order {
            for s in &mut self.sections {
                s.reset();
            }
        }
        self.order = order;
        if order > 0 {
            for (s, &q) in self.sections.iter_mut().zip(QS[order - 1]) {
                s.set(cutoff, q, sample_rate);
            }
        }
    }

    /// One sample.
    #[inline]
    pub fn tick(&mut self, x: f32) -> f32 {
        let mut y = x;
        for s in &mut self.sections[..self.order] {
            y = s.tick(y).low;
        }
        y
    }

    /// Back to rest.
    pub fn reset(&mut self) {
        for s in &mut self.sections {
            s.reset();
        }
    }
}
