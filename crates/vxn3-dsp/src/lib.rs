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

mod blep;
mod halfband;
mod noise;
mod one_pole;
mod smooth;
mod svf;

pub use blep::{blamp, blep};
pub use halfband::{HalfBand, HalfBandDown, HalfBandUp};
pub use noise::Noise;
pub use one_pole::OnePole;
pub use smooth::Smoothed;
pub use svf::{Svf, SvfOut};

/// `tan(π · cutoff / sample_rate)`: the TPT filters' prewarped gain, the
/// cutoff held below Nyquist.
#[inline]
fn prewarp(cutoff: f32, sample_rate: f32) -> f32 {
    (std::f32::consts::PI * (cutoff / sample_rate).clamp(1e-6, 0.49)).tan()
}
