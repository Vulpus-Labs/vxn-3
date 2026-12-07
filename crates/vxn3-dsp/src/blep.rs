//! Band-limited step and ramp residuals: two-sample polynomial kernels
//! (the integrals of a two-sample triangle), the cheapest that move a
//! discontinuity off the sample grid. Ticket 0004 measures them against
//! longer kernels for the degradation stage.
//!
//! A discontinuity at `d` samples before sample `n` (`0 <= d < 1`)
//! corrects sample `n − 1` and sample `n`; a generator therefore runs
//! one sample late, so `n − 1` is still in hand when `n` is computed.

/// A unit step's residuals, `(at n − 1, at n)`, for a step `d` samples
/// before sample `n`: scale by the step's height (new value minus old)
/// and add to the naive samples.
#[inline]
#[must_use]
pub fn blep(d: f32) -> (f32, f32) {
    let e = 1.0 - d;
    (0.5 * d * d, -0.5 * e * e)
}

/// A unit corner's residuals, `(at n − 1, at n)`, for a change of slope
/// `d` samples before sample `n`: scale by the change of slope (per
/// sample) and add to the naive samples.
#[inline]
#[must_use]
pub fn blamp(d: f32) -> (f32, f32) {
    let e = 1.0 - d;
    (d * d * d / 6.0, e * e * e / 6.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[allow(clippy::float_cmp)] // exact by construction
    fn the_residuals_are_continuous_across_the_sample() {
        // A step exactly on sample n (d = 0) needs no help before it,
        // and one a whole sample earlier (d → 1) none at n.
        assert_eq!(blep(0.0).0, 0.0);
        assert!(blep(1.0).1.abs() < 1e-7);
        assert_eq!(blamp(0.0).0, 0.0);
        assert!(blamp(1.0).1.abs() < 1e-7);
        // Halfway, the step is split evenly: +1/8 before, −1/8 after.
        assert_eq!(blep(0.5), (0.125, -0.125));
    }
}
