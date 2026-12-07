//! A plate reverb: the figure-eight tank J. Dattorro described ("Effect
//! Design, Part 1", JAES 45(9), 1997), written fresh. The input through
//! a bandwidth low-pass and four diffusing all-passes into two cross-fed
//! branches, each a modulated all-pass, a delay, a damping low-pass, the
//! decay, a second all-pass and a second delay. Each side's output sums
//! seven taps inside the tank. Lengths are the paper's at 29 761 Hz,
//! scaled to the rate.

use crate::delay::{Allpass, Delay};

/// The rate the paper's lengths are at.
const REF_RATE: f32 = 29_761.0;

/// The input diffusers: lengths and gains.
const INPUT: [(usize, f32); 4] = [(142, 0.75), (107, 0.75), (379, 0.625), (277, 0.625)];

/// Each branch: the modulated all-pass, delay, all-pass and delay.
const BRANCHES: [[usize; 4]; 2] = [[672, 4453, 1800, 3720], [908, 4217, 2656, 3163]];

/// The tank's all-passes' gains: the first ("decay diffusion 1"), the
/// second ("decay diffusion 2").
const DIFFUSION: (f32, f32) = (-0.7, 0.5);

/// The modulation: its excursion in samples at the paper's rate, its
/// rate in Hz.
const EXCURSION: f32 = 16.0;
const LFO_HZ: f32 = 1.0;

/// The input's bandwidth and the tank's damping, as the paper's
/// one-pole coefficients.
const BANDWIDTH: f32 = 0.9995;
const DAMPING: f32 = 0.0005;

/// Each side's taps: (branch, node, position at the paper's rate, sign).
/// Nodes: 0 the first delay, 1 the second all-pass, 2 the second delay.
const TAPS: [[(usize, usize, usize, f32); 7]; 2] = [
    [
        (1, 0, 266, 1.0),
        (1, 0, 2974, 1.0),
        (1, 1, 1913, -1.0),
        (1, 2, 1996, 1.0),
        (0, 0, 1990, -1.0),
        (0, 1, 187, -1.0),
        (0, 2, 1066, -1.0),
    ],
    [
        (0, 0, 353, 1.0),
        (0, 0, 3627, 1.0),
        (0, 1, 1228, -1.0),
        (0, 2, 2673, 1.0),
        (1, 0, 2111, -1.0),
        (1, 1, 335, -1.0),
        (1, 2, 121, -1.0),
    ],
];

/// The output's scale, as the paper's.
const OUTPUT: f32 = 0.6;

#[derive(Clone, Debug)]
struct Branch {
    modulated: Allpass,
    /// The modulated all-pass's length at rest, in samples.
    centre: f32,
    first: Delay,
    damp: f32,
    allpass: Allpass,
    second: Delay,
}

/// The plate. Allocated once, at its rate.
#[derive(Clone, Debug)]
pub struct Plate {
    bandwidth: f32,
    input: [Allpass; 4],
    branches: [Branch; 2],
    /// Each branch's input from the other's end, last sample.
    feedback: [f32; 2],
    decay: f32,
    /// The modulation's quadrature oscillator and its step.
    lfo: (f32, f32),
    turn: (f32, f32),
    excursion: f32,
    /// The taps, in samples at this rate.
    taps: [[(usize, usize, usize, f32); 7]; 2],
}

impl Plate {
    /// Silent, at `sample_rate`, its decay `decay` (`0..1`: the share of
    /// the tank's signal kept each time round).
    #[must_use]
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss
    )]
    pub fn new(decay: f32, sample_rate: f32) -> Self {
        let scale = sample_rate / REF_RATE;
        let at = |n: usize| ((n as f32 * scale).round() as usize).max(1);
        let excursion = EXCURSION * scale;
        let branches = BRANCHES.map(|[m, d1, a, d2]| {
            let centre = at(m) as f32;
            Branch {
                // Room for the swing and the read between samples.
                modulated: Allpass::new((centre + excursion).ceil() as usize + 2),
                centre,
                first: Delay::new(at(d1)),
                damp: 0.0,
                allpass: Allpass::new(at(a)),
                second: Delay::new(at(d2)),
            }
        });
        let w = core::f32::consts::TAU * LFO_HZ / sample_rate;
        let mut taps = TAPS;
        for side in &mut taps {
            for t in side.iter_mut() {
                t.2 = at(t.2);
            }
        }
        Self {
            bandwidth: 0.0,
            input: INPUT.map(|(n, _)| Allpass::new(at(n))),
            branches,
            feedback: [0.0; 2],
            decay: decay.clamp(0.0, 0.99),
            lfo: (1.0, 0.0),
            turn: (w.cos(), w.sin()),
            excursion,
            taps,
        }
    }

    /// The decay's new value, at once.
    pub fn set_decay(&mut self, decay: f32) {
        self.decay = decay.clamp(0.0, 0.99);
    }

    /// One sample in; the left and right out.
    #[inline]
    pub fn tick(&mut self, input: f32) -> (f32, f32) {
        self.bandwidth += BANDWIDTH * (input - self.bandwidth);
        let mut diffused = self.bandwidth;
        for (a, &(_, g)) in self.input.iter_mut().zip(&INPUT) {
            diffused = a.tick(diffused, g);
        }
        // The modulation: one branch on the sine, the other the cosine.
        let (c, s) = self.lfo;
        let (tc, ts) = self.turn;
        let next = (c * tc - s * ts, s * tc + c * ts);
        // Kept on the unit circle.
        let k = 1.5 - 0.5 * (next.0 * next.0 + next.1 * next.1);
        self.lfo = (next.0 * k, next.1 * k);
        let swing = [s, c];
        let mut ends = [0.0; 2];
        for (i, b) in self.branches.iter_mut().enumerate() {
            let mut u = diffused + self.feedback[i];
            u = b
                .modulated
                .tick_at(u, DIFFUSION.0, b.centre + self.excursion * swing[i]);
            u = b.first.tick(u);
            b.damp += (1.0 - DAMPING) * (u - b.damp);
            u = b.allpass.tick(b.damp * self.decay, DIFFUSION.1);
            ends[i] = b.second.tick(u) * self.decay;
        }
        // Each branch feeds the other.
        self.feedback = [ends[1], ends[0]];
        let side = |taps: &[(usize, usize, usize, f32); 7]| {
            taps.iter()
                .map(|&(branch, node, n, sign)| {
                    let b = &self.branches[branch];
                    sign * match node {
                        0 => b.first.read(n),
                        1 => b.allpass.read(n),
                        _ => b.second.read(n),
                    }
                })
                .sum::<f32>()
                * OUTPUT
        };
        (side(&self.taps[0]), side(&self.taps[1]))
    }

    /// Silence, the modulation back at its start.
    pub fn clear(&mut self) {
        self.bandwidth = 0.0;
        for a in &mut self.input {
            a.clear();
        }
        for b in &mut self.branches {
            b.modulated.clear();
            b.first.clear();
            b.damp = 0.0;
            b.allpass.clear();
            b.second.clear();
        }
        self.feedback = [0.0; 2];
        self.lfo = (1.0, 0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f32 = 48_000.0;

    /// An impulse's response, each side's energy in 100 ms windows.
    #[allow(clippy::cast_precision_loss)]
    fn windows(decay: f32) -> Vec<[f32; 2]> {
        let mut p = Plate::new(decay, SR);
        let out: Vec<(f32, f32)> = (0..96_000)
            .map(|i| p.tick(if i == 0 { 1.0 } else { 0.0 }))
            .collect();
        out.chunks(4_800)
            .map(|c| {
                [
                    c.iter().map(|s| s.0 * s.0).sum::<f32>(),
                    c.iter().map(|s| s.1 * s.1).sum::<f32>(),
                ]
            })
            .collect()
    }

    #[test]
    fn it_decays_by_its_decay_and_both_sides_sound() {
        for decay in [0.5, 0.78, 0.9] {
            let w = windows(decay);
            let db: Vec<f32> = w.iter().map(|e| 10.0 * (e[0] + e[1]).log10()).collect();
            // From the second window, a steady fall.
            let slope = (db[11] - db[1]) / 10.0;
            println!("decay {decay}: {slope:.1} dB per 100 ms; {:.1?}", &db[..6]);
            assert!(slope < -0.5, "{slope}");
            assert!(w[1][0] > 1e-4 && w[1][1] > 1e-4);
        }
        // Longer decay, slower fall.
        let fall = |d| {
            let w = windows(d);
            10.0 * ((w[11][0] + w[11][1]) / (w[1][0] + w[1][1])).log10()
        };
        assert!(fall(0.9) > fall(0.5) + 10.0);
    }

    #[test]
    fn the_sides_differ() {
        let mut p = Plate::new(0.78, SR);
        let (mut same, mut total) = (0.0f32, 0.0f32);
        for i in 0..48_000 {
            let (l, r) = p.tick(if i == 0 { 1.0 } else { 0.0 });
            same += l * r;
            total += 0.5 * (l * l + r * r);
        }
        let correlation = same / total;
        println!("correlation {correlation:.3}");
        assert!(correlation.abs() < 0.3);
    }

    #[test]
    fn clear_makes_it_new() {
        let run = |p: &mut Plate| {
            (0..9_600)
                .map(|i| p.tick(if i == 0 { 1.0 } else { 0.0 }).0.to_bits())
                .collect::<Vec<_>>()
        };
        let mut p = Plate::new(0.78, SR);
        let first = run(&mut p);
        p.clear();
        assert_eq!(run(&mut p), first);
    }
}
