//! vxn-3's DSP kernels (ADR 0001 §1): generic, allocation-free, depending
//! on nothing. Written fresh for vxn-3.
//!
//! - [`Smoothed`]: parameter smoothing.
//! - [`OnePole`] and [`Svf`]: TPT (topology-preserving transform)
//!   filters, exact bilinear images of their analogue prototypes, safe
//!   to retune every sample.
//! - [`Noise`]: xorshift white noise from a seed.
//! - [`HalfBand`]: 2× up- and down-sampling through a half-band FIR.
//! - [`blep`] and [`blamp`]: two-sample polynomial residuals for steps
//!   and corners at fractional positions.
//! - [`Hold`] and [`StepTable`]: the modelled DAC's zero-order hold at a
//!   fractional clock, steps drawn with a windowed-sinc residual; with
//!   [`Quantiser`] (linear or µ-law) at each clock tick.
//! - [`Reconstruction`]: the DAC's Butterworth low-pass, 0–6 poles.
//! - [`Triangle`]: a triangle oscillator with BLAMP corners.
//! - [`SquareBank`]: up to six squares, their edges drawn with the
//!   [`StepTable`]'s windowed-sinc step.
//! - [`Resampler`]: a stored sound read at a rate, two octaves either
//!   way, through a stretched windowed sinc.
//! - [`Delay`] and [`Allpass`]: fixed lines, read inside and between
//!   samples.
//! - [`Plate`]: a Dattorro-style figure-eight plate reverb.
//! - [`Oversampler4`]: a function at 4×, through two half-band stages.
//! - [`Compressor`]: a soft-knee feed-forward compressor's gain.
//! - [`TapeEcho`]: a tape echo, its heads, wander and feedback losses.

mod blep;
mod compressor;
mod delay;
mod halfband;
mod hold;
mod noise;
mod one_pole;
mod oversample;
mod plate;
mod quantise;
mod recon;
mod resample;
mod smooth;
mod squares;
mod svf;
mod tape;
mod triangle;

pub use blep::{blamp, blep};
pub use compressor::Compressor;
pub use delay::{Allpass, Delay};
pub use halfband::{HalfBand, HalfBandDown, HalfBandUp};
pub use hold::{Hold, StepTable};
pub use noise::Noise;
pub use one_pole::OnePole;
pub use oversample::Oversampler4;
pub use plate::Plate;
pub use quantise::Quantiser;
pub use recon::Reconstruction;
pub use resample::{FAST_RATE, MAX_RATE, Resampler};
pub use smooth::Smoothed;
pub use squares::{MAX_SQUARES, SquareBank};
pub use svf::{Svf, SvfOut};
pub use tape::{MAX_SECONDS as TAPE_SECONDS, TapeEcho};
pub use triangle::Triangle;

/// `tan(π · cutoff / sample_rate)`: the TPT filters' prewarped gain, the
/// cutoff held below Nyquist.
#[inline]
fn prewarp(cutoff: f32, sample_rate: f32) -> f32 {
    (std::f32::consts::PI * (cutoff / sample_rate).clamp(1e-6, 0.49)).tan()
}

/// `I₀`, the modified Bessel function of the first kind, by its series:
/// for Kaiser windows.
fn bessel_i0(x: f64) -> f64 {
    let (mut sum, mut term, q) = (1.0, 1.0, x * x / 4.0);
    let mut k = 1.0;
    while term > 1e-12 * sum {
        term *= q / (k * k);
        sum += term;
        k += 1.0;
    }
    sum
}
