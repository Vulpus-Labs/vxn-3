//! The modelled DAC's settings as kernels (ADR 0001 §5): shared by the
//! voices' DACs (0012–0013) and the reverb return's (0019), so the
//! return degrades through the same stage, not a copy. The kernels are
//! `vxn3-dsp`'s `Hold`, `Quantiser`, `OnePole` and `Reconstruction`.

use vxn3_dsp::Quantiser;
use vxn3_params::def::{DAC_BITS, DAC_CLOCKS, DEGRADE_BITS};

/// A tracking reconstruction filter's cutoff, against the clock: just
/// under the clock's Nyquist.
pub const RECON_TRACKING: f32 = 0.45;

/// A Bits parameter's position (12, 8, 6 or 4 bits) and a Law parameter's
/// (linear, µ-law) as a quantiser, coarsened by Degrade (`0..=1`): up to
/// [`DEGRADE_BITS`] fewer bits. At 0, exactly the position's depth.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss
)]
pub fn quantiser(bits: f32, law: f32, degradation: f32) -> Quantiser {
    let i = (bits.round().max(0.0) as usize).min(DAC_BITS.len() - 1);
    if degradation > 0.0 {
        Quantiser::fractional(
            DAC_BITS[i] as f32 - DEGRADE_BITS * degradation.min(1.0),
            law >= 0.5,
        )
    } else {
        Quantiser::new(DAC_BITS[i], law >= 0.5)
    }
}

/// A Clock parameter's position as its rate in Hz.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub fn clock(position: f32) -> f32 {
    DAC_CLOCKS[(position.round().max(0.0) as usize).min(DAC_CLOCKS.len() - 1)]
}

/// A Reconstruction parameter's position as poles: 0 (off), 2, 4, 6.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub fn poles(position: f32) -> usize {
    2 * (position.round().clamp(0.0, 3.0) as usize)
}

/// The input filter's cutoff at `amount` (`0..=1`) for a clock running
/// at `clock` Hz: the clock's Nyquist at 1, two octaves above at 0.
pub fn prefilter_cutoff(clock: f32, amount: f32) -> f32 {
    0.5 * clock * 4f32.powf(1.0 - amount)
}
