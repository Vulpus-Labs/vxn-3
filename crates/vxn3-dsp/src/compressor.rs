//! A feed-forward compressor, written fresh for vxn-3's glue (ADR 0001
//! §7): a soft-knee static curve in dB (after Giannoulis, Massberg and
//! Reiss, "Digital Dynamic Range Compressor Design", JAES 2012), its
//! gain reduction smoothed in dB with separate attack and release, then
//! makeup. The caller gives the level (peak, linked across channels as
//! it likes) and applies the gain.

/// The knee's width, in dB.
const KNEE_DB: f32 = 6.0;

/// Levels below this are this: −120 dBFS.
const FLOOR: f32 = 1e-6;

/// The compressor.
#[derive(Clone, Copy, Debug)]
pub struct Compressor {
    threshold: f32,
    ratio: f32,
    makeup: f32,
    attack: f32,
    release: f32,
    /// The gain reduction now, in dB (0 or more).
    reduction: f32,
    sample_rate: f32,
}

impl Compressor {
    /// At rest: threshold `threshold` dB, `ratio`:1, attack and release
    /// in ms, makeup in dB.
    #[must_use]
    pub fn new(
        threshold: f32,
        ratio: f32,
        attack_ms: f32,
        release_ms: f32,
        makeup: f32,
        sample_rate: f32,
    ) -> Self {
        let mut c = Self {
            threshold,
            ratio: ratio.max(1.0),
            makeup,
            attack: 1.0,
            release: 1.0,
            reduction: 0.0,
            sample_rate,
        };
        c.set_attack(attack_ms);
        c.set_release(release_ms);
        c
    }

    /// The one-pole coefficient for a time constant of `ms`.
    fn coeff(&self, ms: f32) -> f32 {
        1.0 - (-1.0 / (ms.max(0.01) * 0.001 * self.sample_rate)).exp()
    }

    /// The threshold, in dB.
    pub fn set_threshold(&mut self, db: f32) {
        self.threshold = db;
    }

    /// The ratio, `n`:1 (1 or more).
    pub fn set_ratio(&mut self, ratio: f32) {
        self.ratio = ratio.max(1.0);
    }

    /// The attack's time constant, in ms.
    pub fn set_attack(&mut self, ms: f32) {
        self.attack = self.coeff(ms);
    }

    /// The release's time constant, in ms.
    pub fn set_release(&mut self, ms: f32) {
        self.release = self.coeff(ms);
    }

    /// The makeup gain, in dB.
    pub fn set_makeup(&mut self, db: f32) {
        self.makeup = db;
    }

    /// The static curve's gain reduction, in dB, at a level in dB.
    #[must_use]
    pub fn reduction_at(&self, level_db: f32) -> f32 {
        let over = level_db - self.threshold;
        let slope = 1.0 - 1.0 / self.ratio;
        if 2.0 * over < -KNEE_DB {
            0.0
        } else if 2.0 * over <= KNEE_DB {
            let k = over + 0.5 * KNEE_DB;
            slope * k * k / (2.0 * KNEE_DB)
        } else {
            slope * over
        }
    }

    /// The gain reduction now, in dB.
    #[must_use]
    pub fn reduction(&self) -> f32 {
        self.reduction
    }

    /// The gain, linear, for a sample whose level (a magnitude) is
    /// `level`.
    #[inline]
    pub fn tick(&mut self, level: f32) -> f32 {
        let db = 20.0 * level.max(FLOOR).log10();
        let target = self.reduction_at(db);
        let c = if target > self.reduction {
            self.attack
        } else {
            self.release
        };
        self.reduction += c * (target - self.reduction);
        10f32.powf((self.makeup - self.reduction) / 20.0)
    }

    /// Back to rest.
    pub fn reset(&mut self) {
        self.reduction = 0.0;
    }
}

#[cfg(test)]
#[allow(clippy::cast_precision_loss)]
mod tests {
    use super::*;

    const SR: f32 = 48_000.0;

    #[test]
    fn the_static_curve() {
        let c = Compressor::new(-12.0, 4.0, 10.0, 100.0, 0.0, SR);
        // Below the knee, nothing; well above, the ratio; at the
        // threshold, the knee's middle (a quarter of its full slope's
        // reduction over half the knee).
        assert!(c.reduction_at(-30.0).abs() < 1e-6);
        assert!((c.reduction_at(0.0) - 9.0).abs() < 1e-5);
        assert!((c.reduction_at(-12.0) - 0.75 * 0.75).abs() < 1e-5);
        // Continuous at the knee's edges.
        for edge in [-15.0, -9.0] {
            let (a, b) = (c.reduction_at(edge - 1e-4), c.reduction_at(edge + 1e-4));
            assert!((a - b).abs() < 1e-3, "{edge}");
        }
        assert!(Compressor::new(-12.0, 1.0, 10.0, 100.0, 0.0, SR).reduction_at(0.0) == 0.0);
    }

    /// Samples for the reduction to cover 63 % of a step.
    fn time_constant(c: &mut Compressor, level: f32, from: f32) -> usize {
        let target = c.reduction_at(20.0 * level.log10());
        let mut n = 0;
        loop {
            c.tick(level);
            n += 1;
            if (c.reduction() - from).abs() >= 0.632 * (target - from).abs() {
                return n;
            }
        }
    }

    #[test]
    fn attack_and_release_take_their_times() {
        let mut c = Compressor::new(-20.0, 4.0, 10.0, 200.0, 0.0, SR);
        let attack = time_constant(&mut c, 1.0, 0.0);
        for _ in 0..48_000 {
            c.tick(1.0);
        }
        let from = c.reduction();
        let release = time_constant(&mut c, 0.001, from);
        println!("attack {attack} samples, release {release}");
        // Within 0.1 %: the smoothing sums in f32 over thousands of steps.
        assert!(attack.abs_diff(480) <= 1 && release.abs_diff(9_600) <= 10);
    }

    #[test]
    fn makeup_and_its_gain() {
        let mut c = Compressor::new(-20.0, 2.0, 0.01, 0.01, 6.0, SR);
        // 0 dBFS, settled: 10 dB reduction, 6 dB makeup: −4 dB.
        let mut g = 0.0;
        for _ in 0..100 {
            g = c.tick(1.0);
        }
        assert!((20.0 * g.log10() + 4.0).abs() < 1e-3, "{g}");
    }
}
