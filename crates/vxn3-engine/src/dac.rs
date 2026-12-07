//! The modelled DAC's settings as kernels (ADR 0001 §5): shared by the
//! voices' DACs (0012–0013) and the reverb return's (0019), so the
//! return degrades through the same stage, not a copy. The kernels are
//! `vxn3-dsp`'s `Hold`, `Quantiser`, `OnePole` and `Reconstruction`.

use vxn3_dsp::Quantiser;

/// A tracking reconstruction filter's cutoff, against the clock: just
/// under the clock's Nyquist.
pub const RECON_TRACKING: f32 = 0.45;

/// A Bits parameter's position (4 … 16 bits, then Off) and a Law
/// parameter's (linear, µ-law) as a quantiser.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub fn quantiser(bits: f32, law: f32) -> Quantiser {
    let i = bits.round().max(0.0) as u32;
    if i >= 13 {
        Quantiser::OFF
    } else {
        Quantiser::new(4 + i, law >= 0.5)
    }
}

/// The input filter's cutoff at `amount` (`0..=1`) for a clock running
/// at `clock` Hz: the clock's Nyquist at 1, two octaves above at 0.
pub fn prefilter_cutoff(clock: f32, amount: f32) -> f32 {
    0.5 * clock * 4f32.powf(1.0 - amount)
}
