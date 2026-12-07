//! The non-linear reverb program (ADR 0001 §6, ticket 0017): the
//! gated-reverb sound of the late-1970s digital units. The send runs
//! through a short chain of all-pass diffusers into one delay line, read
//! by a dense, jittered grid of taps spread over the hold and release,
//! their gains on a flat or rising envelope. Even taps feed the left,
//! odd the right. No feedback: what it returns ends with the last tap,
//! and the same input returns the same output, every time.

/// Taps at most, and at Density 0.
pub const MAX_TAPS: usize = 64;
const MIN_TAPS: usize = 12;

/// The longest span the taps cover: the longest hold and release.
pub const MAX_SPAN_MS: f32 = 2_500.0;

/// The diffusers' lengths, mutually prime in samples at the common
/// rates, and their gain at Density 0 and 1.
const DIFFUSERS_MS: [f32; 4] = [1.3, 2.9, 4.7, 7.1];
const DIFFUSION: (f32, f32) = (0.45, 0.7);

/// The rising envelope's first tap, against its last: −20 dB.
const RISE_FLOOR: f32 = 0.1;

/// The taps' jitter's seed: fixed, so the program is the same in every
/// instance and every run.
const SEED: u32 = 0x6A7E_D00D;

/// A Schroeder all-pass of a fixed length.
#[derive(Clone, Debug)]
struct Allpass {
    buf: Vec<f32>,
    at: usize,
}

impl Allpass {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn new(ms: f32, sample_rate: f32) -> Self {
        Self {
            buf: vec![0.0; ((ms * 0.001 * sample_rate).round() as usize).max(1)],
            at: 0,
        }
    }

    #[inline]
    fn tick(&mut self, x: f32, g: f32) -> f32 {
        let d = self.buf[self.at];
        let v = x + g * d;
        self.buf[self.at] = v;
        self.at += 1;
        if self.at == self.buf.len() {
            self.at = 0;
        }
        d - g * v
    }

    fn clear(&mut self) {
        self.buf.fill(0.0);
        self.at = 0;
    }
}

/// The program's shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    /// Every tap at one level.
    Flat,
    /// The taps rise 20 dB over the span: the "reverse" programme.
    Rising,
}

/// The non-linear program. Allocated once, at the longest span.
#[derive(Clone, Debug)]
pub struct NonLinear {
    diffusers: [Allpass; 4],
    diffusion: f32,
    /// The delay line: a power of two long, read through `mask`.
    line: Vec<f32>,
    mask: usize,
    at: usize,
    /// Each tap's place in its cell of the grid, `0..1`: fixed.
    jitter: [f32; MAX_TAPS],
    offsets: [usize; MAX_TAPS],
    gains: [f32; MAX_TAPS],
    count: usize,
}

impl NonLinear {
    /// At rest, at `sample_rate`; taps laid by [`retap`](Self::retap).
    #[must_use]
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss
    )]
    pub fn new(sample_rate: f32) -> Self {
        let longest = (MAX_SPAN_MS * 0.001 * sample_rate).ceil() as usize + 1;
        let len = longest.next_power_of_two();
        let mut state = SEED;
        let jitter = [0.0; MAX_TAPS].map(|_: f32| {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            (state >> 8) as f32 / (1u32 << 24) as f32
        });
        Self {
            diffusers: DIFFUSERS_MS.map(|ms| Allpass::new(ms, sample_rate)),
            diffusion: DIFFUSION.0,
            line: vec![0.0; len],
            mask: len - 1,
            at: 0,
            jitter,
            offsets: [1; MAX_TAPS],
            gains: [0.0; MAX_TAPS],
            count: 0,
        }
    }

    /// The taps over `span` samples (clamped to the line), at `density`
    /// (`0..=1`) in `shape`. Each channel's taps' gains square-sum to 1,
    /// so an impulse returns its energy whatever the settings.
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss
    )]
    pub fn retap(&mut self, span: usize, density: f32, shape: Shape) {
        let density = density.clamp(0.0, 1.0);
        let span = span.clamp(2, self.mask);
        // An even count: as many taps a side.
        let count =
            MIN_TAPS + ((density * (MAX_TAPS - MIN_TAPS) as f32 / 2.0).round() as usize) * 2;
        self.count = count;
        self.diffusion = DIFFUSION.0 + (DIFFUSION.1 - DIFFUSION.0) * density;
        let mut sums = [0.0f32; 2];
        for k in 0..count {
            let place = (k as f32 + self.jitter[k]) / count as f32;
            self.offsets[k] = ((place * span as f32) as usize).clamp(1, span);
            let g = match shape {
                Shape::Flat => 1.0,
                Shape::Rising => RISE_FLOOR + (1.0 - RISE_FLOOR) * place,
            };
            self.gains[k] = g;
            sums[k % 2] += g * g;
        }
        let norms = sums.map(|s| 1.0 / s.sqrt());
        for k in 0..count {
            self.gains[k] *= norms[k % 2];
        }
    }

    /// One sample in; the left and right out.
    #[inline]
    pub fn tick(&mut self, input: f32) -> (f32, f32) {
        let mut diffused = input;
        for d in &mut self.diffusers {
            diffused = d.tick(diffused, self.diffusion);
        }
        self.line[self.at] = diffused;
        let (mut left, mut right) = (0.0, 0.0);
        let (line, mask, at) = (&self.line, self.mask, self.at);
        for pair in 0..self.count / 2 {
            let (a, b) = (2 * pair, 2 * pair + 1);
            left += line[at.wrapping_sub(self.offsets[a]) & mask] * self.gains[a];
            right += line[at.wrapping_sub(self.offsets[b]) & mask] * self.gains[b];
        }
        self.at = (self.at + 1) & mask;
        (left, right)
    }

    /// Silence.
    pub fn clear(&mut self) {
        for d in &mut self.diffusers {
            d.clear();
        }
        self.line.fill(0.0);
        self.at = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f32 = 48_000.0;

    /// An impulse's response over `span`, in eight windows' dB, each
    /// against the loudest.
    #[allow(clippy::cast_precision_loss)]
    fn envelope(shape: Shape, density: f32, span: usize) -> Vec<f32> {
        let mut p = NonLinear::new(SR);
        p.retap(span, density, shape);
        let out: Vec<f32> = (0..span)
            .map(|i| {
                let (l, r) = p.tick(if i == 0 { 1.0 } else { 0.0 });
                l * l + r * r
            })
            .collect();
        let windows: Vec<f32> = out
            .chunks(span / 8)
            .take(8)
            .map(|c| c.iter().sum::<f32>() / c.len() as f32)
            .collect();
        let top = windows.iter().copied().fold(0.0, f32::max);
        windows.iter().map(|w| 10.0 * (w / top).log10()).collect()
    }

    fn show(v: &[f32]) -> String {
        v.iter().fold(String::new(), |s, d| s + &format!("{d:6.1}"))
    }

    #[test]
    fn flat_is_flat_over_the_span() {
        // 250 ms hold and 30 ms release.
        for density in [0.0, 0.7, 1.0] {
            let e = envelope(Shape::Flat, density, 13_440);
            println!("flat, density {density}: {}", show(&e));
            // Twelve taps fall one or two to a window; more, evenly.
            let floor = if density == 0.0 { -6.0 } else { -3.0 };
            assert!(e.iter().all(|&d| d > floor), "{e:?}");
        }
    }

    #[test]
    fn rising_rises_over_the_span() {
        for density in [0.0, 0.7, 1.0] {
            let e = envelope(Shape::Rising, density, 13_440);
            println!("rising, density {density}: {}", show(&e));
            assert!(e.windows(2).all(|w| w[1] > w[0] - 1.0), "{e:?}");
            assert!(e[0] < -10.0 && e[7] > -1.0, "{e:?}");
        }
    }

    #[test]
    fn an_impulse_returns_its_energy() {
        // The all-passes keep the energy, ringing on past the last tap
        // (at Density 1 about 150 ms to −60 dB; the gate cuts it).
        let span = 4_800;
        for density in [0.0, 1.0] {
            let mut p = NonLinear::new(SR);
            p.retap(span, density, Shape::Flat);
            let mut energy = [0.0f64; 2];
            for i in 0..span + 48_000 {
                let (l, r) = p.tick(if i == 0 { 1.0 } else { 0.0 });
                energy[0] += f64::from(l * l);
                energy[1] += f64::from(r * r);
            }
            println!("density {density}: energy {energy:?}");
            assert!(energy.iter().all(|e| (e - 1.0).abs() < 0.001), "{energy:?}");
        }
    }

    #[test]
    #[allow(clippy::cast_precision_loss)]
    fn it_is_deterministic() {
        let run = || {
            let mut p = NonLinear::new(SR);
            p.retap(9_000, 0.5, Shape::Rising);
            (0..12_000)
                .map(|i| {
                    let (l, r) = p.tick(((i * 7919) % 97) as f32 / 97.0 - 0.5);
                    (l.to_bits(), r.to_bits())
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(run(), run());
    }
}

#[cfg(test)]
mod cost {
    use super::*;

    #[test]
    #[ignore = "a measurement: run in release"]
    fn clearing_at_the_gates_close() {
        for sr in [48_000.0, 96_000.0] {
            let mut p = NonLinear::new(sr);
            let t = std::time::Instant::now();
            for _ in 0..1_000 {
                p.clear();
                std::hint::black_box(&p.line);
            }
            println!(
                "{sr} Hz: {} samples cleared in {:.1} µs",
                p.line.len(),
                t.elapsed().as_secs_f64() * 1e3
            );
        }
    }
}
