//! Reading a stored sound at a rate: a Kaiser-windowed sinc, read from a
//! polyphase table up to [`FAST_RATE`] and stretched above it so it
//! low-passes below the output's Nyquist.

/// Zero crossings each side of the kernel at rate 1 or below.
const HALF: usize = 12;

/// Table entries per zero crossing; read with linear interpolation.
const PHASES: usize = 512;

/// The Kaiser window's β: sidelobes near −90 dB.
const BETA: f64 = 9.0;

/// The highest rate a [`Resampler`] reads at: two octaves up.
pub const MAX_RATE: f32 = 4.0;

/// The highest rate read with the unstretched kernel. A source
/// band-limited below 0.375 of its rate, read at up to 5/3, puts nothing
/// above 0.625 of the output's rate, so nothing it aliases falls below
/// 0.375 of it; above 5/3 the kernel stretches by the rate.
pub const FAST_RATE: f32 = 5.0 / 3.0;

/// Taps of the unstretched kernel.
const FAST_TAPS: usize = 2 * HALF;

/// A windowed-sinc reader for stored sounds (ADR 0001 §3, ticket 0010).
///
/// The kernel's transition runs from 0.375 to 0.625 of the source's
/// sample rate, scaled by `1 / rate` above [`FAST_RATE`]. A source
/// band-limited below 0.375 of its rate therefore reads with no images,
/// and anything it aliases lands above 0.375 of the output's rate
/// (18 kHz at 48 kHz). Up to `FAST_RATE` the weights come from a
/// polyphase table, interpolated between phases: about two and a
/// half times cheaper than computing each tap.
///
/// A source must carry [`PAD`](Self::PAD) zeros before its first sample
/// and after its last, so a read near either end needs no bounds checks.
#[derive(Clone, Debug)]
pub struct Resampler {
    /// `h(j / PHASES)` for `j` in `0..=HALF·PHASES + 1`: one side of the
    /// symmetric kernel, zero at its end.
    table: Box<[f32]>,
    /// The unstretched kernel's taps at phase `p / PHASES`, for `p` in
    /// `0..=PHASES`: offsets `1 - HALF ..= HALF` from the read's index.
    rows: Box<[[f32; FAST_TAPS]]>,
}

impl Default for Resampler {
    fn default() -> Self {
        Self::new()
    }
}

impl Resampler {
    /// Zeros a source needs either side of its sound.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub const PAD: usize = HALF * MAX_RATE as usize + 2;

    /// The kernel's table. Allocates: build it off the audio thread.
    #[must_use]
    #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
    pub fn new() -> Self {
        let i0b = crate::bessel_i0(BETA);
        let table = (0..=HALF * PHASES + 1)
            .map(|j| {
                if j % PHASES == 0 && j != 0 {
                    // The sinc's zeros, exactly: at rate 1 an integer
                    // position reads its sample untouched.
                    return 0.0;
                }
                let x = j as f64 / PHASES as f64;
                let ratio = x / HALF as f64;
                if ratio >= 1.0 {
                    return 0.0;
                }
                let arg = std::f64::consts::PI * x;
                let sinc = if j == 0 { 1.0 } else { arg.sin() / arg };
                (sinc * crate::bessel_i0(BETA * (1.0 - ratio * ratio).sqrt()) / i0b) as f32
            })
            .collect();
        let mut r = Self {
            table,
            rows: Box::new([]),
        };
        r.rows = (0..=PHASES)
            .map(|p| {
                let frac = p as f32 / PHASES as f32;
                let mut row = [0.0; FAST_TAPS];
                for (j, w) in row.iter_mut().enumerate() {
                    let k = j as f32 + 1.0 - HALF as f32;
                    *w = r.kernel(k - frac);
                }
                row
            })
            .collect();
        r
    }

    /// The kernel at `x` zero crossings from its centre; zero at `HALF`
    /// and beyond.
    #[inline]
    #[allow(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )]
    fn kernel(&self, x: f32) -> f32 {
        let pos = x.abs() * PHASES as f32;
        let j = (pos as usize).min(self.table.len() - 2);
        let (lo, hi) = (self.table[j], self.table[j + 1]);
        lo + (hi - lo) * (pos - j as f32)
    }

    /// The taps for a read at `index + frac` at `rate`: the first
    /// source index and the weights, written to `weights`; returns how
    /// many.
    #[inline]
    #[allow(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )]
    fn taps(
        &self,
        index: usize,
        frac: f32,
        rate: f32,
        weights: &mut [f32; MAX_TAPS],
    ) -> (usize, usize) {
        if rate <= FAST_RATE {
            let pos = frac * PHASES as f32;
            let p = (pos as usize).min(PHASES - 1);
            let t = pos - p as f32;
            let (a, b) = (&self.rows[p], &self.rows[p + 1]);
            for ((w, &x), &y) in weights[..FAST_TAPS].iter_mut().zip(a).zip(b) {
                *w = x + (y - x) * t;
            }
            return (index + 1 - HALF, FAST_TAPS);
        }
        let stretch = rate.min(MAX_RATE);
        let reach = HALF as f32 * stretch;
        // Offsets from `index`: from -(reach - frac) to reach + frac,
        // exclusive.
        let first = 1 - (reach - frac).ceil() as isize;
        let last = (reach + frac).floor() as isize;
        let inv = 1.0 / stretch;
        // Past the kernel's ends the table reads zero: no branch.
        let n = (last - first + 1).unsigned_abs();
        let x0 = (first as f32 - frac) * inv;
        for (j, w) in weights[..n].iter_mut().enumerate() {
            *w = self.kernel(x0 + j as f32 * inv) * inv;
        }
        // `first` is below 0 (the reach is HALF or more), and a source
        // carries PAD zeros before its sound.
        (index - first.unsigned_abs(), n)
    }

    /// `source` read at `index + frac` (`frac` in `0..1`) for an output
    /// at `rate` source samples per output sample.
    #[inline]
    #[must_use]
    pub fn read(&self, source: &[f32], index: usize, frac: f32, rate: f32) -> f32 {
        let mut w = [0.0; MAX_TAPS];
        let (start, n) = self.taps(index, frac, rate, &mut w);
        dot(&w[..n], &source[start..start + n])
    }

    /// Two sources read at the same place and mixed, `mix` of `upper`: two
    /// velocity layers crossfading, for the cost of one set of weights.
    #[inline]
    #[must_use]
    #[allow(clippy::too_many_arguments)]
    pub fn read_mixed(
        &self,
        lower: &[f32],
        upper: &[f32],
        mix: f32,
        index: usize,
        frac: f32,
        rate: f32,
    ) -> f32 {
        let mut w = [0.0; MAX_TAPS];
        let (start, n) = self.taps(index, frac, rate, &mut w);
        let (lo, hi) = (
            dot(&w[..n], &lower[start..start + n]),
            dot(&w[..n], &upper[start..start + n]),
        );
        lo + (hi - lo) * mix
    }
}

/// The most taps a read takes.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
const MAX_TAPS: usize = 2 * HALF * MAX_RATE as usize + 2;

/// `w · x`, in eight running sums the compiler can vectorise.
#[inline]
fn dot(w: &[f32], x: &[f32]) -> f32 {
    let mut acc = [0.0f32; 8];
    let (wc, xc) = (w.chunks_exact(8), x.chunks_exact(8));
    let tail: f32 = wc
        .remainder()
        .iter()
        .zip(xc.remainder())
        .map(|(a, b)| a * b)
        .sum();
    for (a, b) in wc.zip(xc) {
        for k in 0..8 {
            acc[k] += a[k] * b[k];
        }
    }
    let lanes = (acc[0] + acc[4]) + (acc[1] + acc[5]) + ((acc[2] + acc[6]) + (acc[3] + acc[7]));
    lanes + tail
}
