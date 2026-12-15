//! The declaration: every parameter once (ADR 0001 §10). Plain data, so
//! the build scripts that generate the typed enums and the editor's table
//! can include this file as it is.
//!
//! A voice parameter is declared once and exists for each of the fourteen
//! voices; its id is the voice's base plus its `offset`. One a few voices
//! have (`.only`) still has a slot on every voice, but is a parameter,
//! with an id, only on those. A global's id is its own. Ids are what hosts and presets store: never change one, and
//! never give a retired one to another parameter (`ids.ledger` checks).
//! Table order is free.

/// What values a parameter takes, and its default.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// `min..=max`, linear.
    Linear {
        /// The least value.
        min: f32,
        /// The greatest value.
        max: f32,
        /// The default.
        default: f32,
    },
    /// `-max..=max`, linear, centred on 0 (the default).
    Bipolar {
        /// The greatest value; the least is its negative.
        max: f32,
    },
    /// `min..=max`, exponential: half travel reads `mid`.
    Exp {
        /// The least value.
        min: f32,
        /// Half travel.
        mid: f32,
        /// The greatest value.
        max: f32,
        /// The default.
        default: f32,
    },
    /// One position per label.
    Stepped {
        /// The labels, in order.
        labels: &'static [&'static str],
        /// The default position.
        default: usize,
    },
    /// Off or on.
    Toggle {
        /// Whether it starts on.
        default: bool,
    },
}

/// One parameter.
#[derive(Clone, Copy, Debug)]
pub struct Param {
    /// Its Rust name, `snake_case`; the generated variant is its
    /// `UpperCamelCase`. The ledger records it with the id.
    pub key: &'static str,
    /// What hosts show; a voice's is prefixed with the voice's name.
    pub name: &'static str,
    /// A global's id, or a voice parameter's offset from its voice's base.
    pub id: u32,
    /// Its values.
    pub kind: Kind,
    /// Its unit, as shown.
    pub unit: &'static str,
    /// Decimal places shown.
    pub decimals: u8,
    /// Offered to hosts for automation (false: patch state).
    pub automatable: bool,
    /// Set by the voice's kit (ADR 0002 §3), not a parameter: no host
    /// sees it, and only [`KITS`] give it values other than its default.
    pub kit: bool,
    /// The voices that have it, by key (ADR 0004 §5); empty for every
    /// voice. A voice parameter's only.
    pub only: &'static [&'static str],
}

impl Param {
    const fn new(key: &'static str, name: &'static str, id: u32, kind: Kind) -> Self {
        Self {
            key,
            name,
            id,
            kind,
            unit: "",
            decimals: 2,
            automatable: true,
            kit: false,
            only: &[],
        }
    }
    const fn unit(mut self, unit: &'static str, decimals: u8) -> Self {
        self.unit = unit;
        self.decimals = decimals;
        self
    }
    const fn patch_state(mut self) -> Self {
        self.automatable = false;
        self
    }
    const fn kit(mut self) -> Self {
        self.kit = true;
        self
    }
    const fn only(mut self, voices: &'static [&'static str]) -> Self {
        self.only = voices;
        self
    }
}

const fn lin(min: f32, max: f32, default: f32) -> Kind {
    Kind::Linear { min, max, default }
}
const fn bip(max: f32) -> Kind {
    Kind::Bipolar { max }
}
const fn exp(min: f32, mid: f32, max: f32, default: f32) -> Kind {
    Kind::Exp {
        min,
        mid,
        max,
        default,
    }
}
const fn steps(labels: &'static [&'static str], default: usize) -> Kind {
    Kind::Stepped { labels, default }
}
const fn toggle(default: bool) -> Kind {
    Kind::Toggle { default }
}

/// Levels in dB.
const LEVEL: Kind = lin(-60.0, 6.0, 0.0);
/// Decays and times in ms.
const DECAY: Kind = exp(5.0, 250.0, 5000.0, 250.0);
/// Tune offsets in semitones.
const SEMIS: Kind = bip(24.0);

/// A DAC's bit depths (ADR 0001 §5): only depths audibly apart, and 6,
/// the TR-707's cymbals' and the TR-909's (0054). Position `i` is
/// [`DAC_BITS`]`[i]` bits.
const BITS: &[&str] = &["12", "8", "6", "4"];
/// Bits' positions as bit depths.
pub const DAC_BITS: [u32; 4] = [12, 8, 6, 4];
/// A voice's DAC clocks (ADR 0001 §5): real machines' rates, labelled by
/// rate alone. Position `i` runs at [`DAC_CLOCKS`]`[i]` Hz.
const CLOCKS: &[&str] = &[
    "25 kHz",
    "26.04 kHz",
    "28 kHz",
    "30 kHz",
    "35 kHz",
    "40 kHz",
    "44.1 kHz",
];
/// Clock's positions in Hz: the TR-707's, the SP-12 and SP-1200's,
/// the LM-1's, the TR-909's cymbals' (about: 0055), the `LinnDrum`'s,
/// the MPC60's, and the Roland R-8's and MPC3000's (0056).
pub const DAC_CLOCKS: [f32; 7] = [
    25_000.0, 26_040.0, 28_000.0, 30_000.0, 35_000.0, 40_000.0, 44_100.0,
];
/// Linear or µ-law quantising.
const LAW: &[&str] = &["Linear", "µ-law"];
/// Where a layer's envelope sits against its degradation.
const ENV_AT: &[&str] = &["Degrade, then envelope", "Envelope, then degrade"];
/// How Tune pitches a voice against its DAC.
const PITCH: &[&str] = &["Clock", "Resample"];
/// The kits (ADR 0002 §1), by year: [`KITS`]' order.
pub const YEARS: &[&str] = &["1980", "1982", "1983", "1984", "1987", "1988", "1990"];
/// The kit a voice and the machine start at: 1984.
pub const DEFAULT_KIT: usize = 3;
/// A reconstruction filter's poles.
const RECON: &[&str] = &["Off", "2-pole", "4-pole", "6-pole"];

/// Every voice's parameters (ADR 0001 §3–§5, §8). Offsets are stable ids
/// within a voice: leave gaps, never renumber.
pub const VOICE: &[Param] = &[
    // the voice
    Param::new("level", "Level", 0, LEVEL).unit("dB", 1),
    Param::new("pan", "Pan", 1, bip(1.0)),
    Param::new("tune", "Tune", 2, SEMIS).unit("st", 2),
    Param::new("accent", "Sensitivity", 3, lin(0.0, 1.0, 0.5)),
    Param::new(
        "choke",
        "Choke Group",
        4,
        steps(&["None", "1", "2", "3"], 0),
    )
    .patch_state(),
    Param::new("note", "Note", 5, lin(0.0, 127.0, 60.0))
        .unit("", 0)
        .patch_state(),
    Param::new("send", "Reverb Send", 6, lin(0.0, 1.0, 0.0)),
    // body
    Param::new("body_level", "Body Level", 10, LEVEL)
        .unit("dB", 1)
        .kit(),
    // an offset from the voice's own pitch, which the engine knows
    Param::new("body_tune", "Body Tune", 11, SEMIS)
        .unit("st", 2)
        .kit(),
    Param::new("body_decay", "Body Decay", 12, DECAY)
        .unit("ms", 0)
        .kit(),
    Param::new("body_bend", "Body Pitch Env", 13, lin(0.0, 48.0, 0.0))
        .unit("st", 1)
        .kit(),
    Param::new(
        "body_bend_time",
        "Body Pitch Time",
        14,
        exp(1.0, 30.0, 500.0, 30.0),
    )
    .unit("ms", 0)
    .kit(),
    Param::new(
        "body_wave",
        "Body Wave",
        15,
        steps(&["Sine", "Triangle"], 0),
    )
    .kit(),
    Param::new("body_detune", "Body Detune", 16, lin(1.0, 3.0, 1.6))
        .unit("×", 2)
        .kit(),
    // noise
    Param::new("noise_level", "Noise Level", 20, LEVEL)
        .unit("dB", 1)
        .kit(),
    Param::new(
        "noise_tune",
        "Noise Tune",
        21,
        exp(200.0, 3000.0, 16000.0, 3000.0),
    )
    .unit("Hz", 0)
    .kit(),
    Param::new("noise_decay", "Noise Decay", 22, DECAY)
        .unit("ms", 0)
        .kit(),
    Param::new(
        "noise_filter",
        "Noise Filter",
        23,
        steps(&["Band-pass", "High-pass"], 0),
    )
    .kit(),
    Param::new("noise_resonance", "Noise Resonance", 24, lin(0.0, 1.0, 0.2)).kit(),
    Param::new("snappy", "Snappy", 25, lin(0.0, 1.0, 0.5)).kit(),
    Param::new(
        "noise_bursts",
        "Noise Bursts",
        26,
        steps(&["1", "2", "3", "4", "5", "6"], 0),
    )
    .kit(),
    Param::new(
        "noise_spacing",
        "Burst Spacing",
        27,
        exp(2.0, 10.0, 40.0, 10.0),
    )
    .unit("ms", 1)
    .kit(),
    // pcm
    Param::new("pcm_level", "PCM Level", 30, LEVEL)
        .unit("dB", 1)
        .kit(),
    Param::new("pcm_tune", "PCM Tune", 31, SEMIS)
        .unit("st", 2)
        .kit(),
    Param::new("pcm_decay", "PCM Decay", 32, DECAY)
        .unit("ms", 0)
        .kit(),
    Param::new(
        "pcm_hit",
        "PCM Hit",
        33,
        steps(
            &[
                "Kick", "Snare", "Rim", "Clap", "Tom", "Crash", "Ride", "Jingle", "Hat",
            ],
            1,
        ),
    )
    .kit(),
    // degradation, per layer: through the voice's DAC or past it
    Param::new("body_degrade", "Body DAC", 45, toggle(false)).kit(),
    Param::new("noise_degrade", "Noise DAC", 50, toggle(false)).kit(),
    Param::new("pcm_degrade", "PCM DAC", 55, toggle(true)).kit(),
    // the chain
    Param::new("drive", "Drive", 60, lin(0.0, 1.0, 0.0)),
    Param::new("tilt", "Tilt", 61, bip(12.0)).unit("dB", 1),
    Param::new("transient", "Transient", 62, bip(1.0)),
    // performance (ADR 0001 §8): from identical hits to a player's
    Param::new("variation", "Variation", 63, lin(0.0, 100.0, 0.0)).unit("%", 0),
    // how far velocity moves the PCM layer's velocity layer (ADR 0001 §8)
    Param::new("velocity_pcm", "Velocity to PCM", 64, lin(0.0, 100.0, 0.0))
        .unit("%", 0)
        .kit(),
    // the mixer (ADR 0001 §9): a voice is heard unless muted, or while
    // any voice is soloed, unless soloed itself
    Param::new("mute", "Mute", 65, toggle(false)),
    Param::new("solo", "Solo", 66, toggle(false)),
    // the voice's DAC (ADR 0001 §5, 0033): a machine's clock, its bits,
    // and whether Tune moves the clock or resamples before it
    Param::new("dac_clock", "Clock", 67, steps(CLOCKS, 0)).kit(),
    Param::new("dac_bits", "Bits", 68, steps(BITS, 1)).kit(),
    Param::new("pitch", "Pitch", 69, steps(PITCH, 0)).kit(),
    // the DAC's design, the voice's machine's (ADR 0002 §2; were the
    // machine's globals, ADR 0001 §5)
    Param::new("dac_law", "DAC Law", 70, steps(LAW, 1)).kit(),
    Param::new("dac_recon", "DAC Reconstruction", 71, steps(RECON, 2)).kit(),
    Param::new("dac_envelope", "DAC Envelope", 72, steps(ENV_AT, 0)).kit(),
    Param::new("dac_input", "DAC Input Filter", 73, lin(0.0, 1.0, 0.0)).kit(),
    // the reconstruction left at the base clock's cutoff, not tracking a
    // retuned clock: a pitched-down hit's images pass (0034, 0036)
    Param::new(
        "dac_recon_fixed",
        "DAC Fixed Reconstruction",
        74,
        toggle(false),
    )
    .kit(),
    // the voice's kit (ADR 0002 §2), and its layers' decays together, in
    // octaves of time
    Param::new("kit", "Kit", 75, steps(YEARS, DEFAULT_KIT)),
    Param::new("decay", "Decay", 76, bip(2.0)).unit("oct", 2),
    // the voice's own macro, its `Character` (ADR 0002 §4): 0 as the kit
    // voices it; hosts name it by what it does
    Param::new("character", "Character", 77, bip(1.0)),
    // the tape echo's send (ADR 0003), after the voice's level
    Param::new("echo_send", "Echo Send", 78, lin(0.0, 1.0, 0.0)),
    // played at a note's pitch (ADR 0004): any note on this channel sets
    // the body's pitch; a pitched hit glides from the one still sounding
    Param::new("pitch_channel", "Pitch Channel", 80, steps(CHANNELS, 0))
        .patch_state()
        .only(PITCHED),
    Param::new("glide", "Glide", 81, lin(0.0, 500.0, 0.0))
        .unit("ms", 0)
        .only(PITCHED),
    // routing (0072): off, the voice leaves the main mix and the bus and
    // plays on its own output alone; its sends still feed the effects
    Param::new("main", "To Main", 82, toggle(true)).patch_state(),
];

/// The voices a note can pitch (ADR 0004).
const PITCHED: &[&str] = &["kick", "low_tom", "mid_tom", "high_tom"];
/// Pitch Channel's positions: Off, then MIDI channels 1–16 (position
/// `c + 1` is the 0-based channel `c`).
const CHANNELS: &[&str] = &[
    "Off", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16",
];

/// Divisions for a tempo-synced gate hold or echo: triplet, straight and
/// dotted (`DIVISION_BEATS`).
const DIVISIONS: &[&str] = &[
    "1/32", "1/16T", "1/16", "1/16D", "1/8T", "1/8", "1/8D", "1/4T", "1/4", "1/4D", "1/2T", "1/2",
    "1/2D", "1/1",
];

/// The globals: the output, the reverb, the bus and the macros (ADR 0001
/// §6–§8). Ids 1–999.
pub const GLOBAL: &[Param] = &[
    Param::new("master", "Master Level", 1, lin(-48.0, 6.0, 0.0)).unit("dB", 1),
    // reverb
    Param::new(
        "reverb_mode",
        "Reverb Mode",
        100,
        steps(&["Non-linear", "Plate"], 0),
    ),
    Param::new(
        "gate_hold",
        "Gate Hold",
        101,
        exp(20.0, 250.0, 2000.0, 250.0),
    )
    .unit("ms", 0),
    Param::new("gate_sync", "Gate Sync", 102, toggle(false)),
    Param::new("gate_division", "Gate Division", 103, steps(DIVISIONS, 5)),
    Param::new(
        "gate_release",
        "Gate Release",
        104,
        exp(1.0, 30.0, 500.0, 30.0),
    )
    .unit("ms", 0),
    Param::new("gate_comp", "Pre-gate Compression", 105, lin(0.0, 1.0, 0.3)).kit(),
    Param::new(
        "reverb_shape",
        "Reverb Envelope",
        106,
        steps(&["Flat", "Rising"], 0),
    )
    .kit(),
    Param::new("reverb_density", "Reverb Density", 107, lin(0.0, 1.0, 0.7)),
    Param::new("accent_hold", "Accent to Hold", 108, lin(0.0, 1.0, 0.3)).kit(),
    Param::new(
        "return_hp",
        "Return High-pass",
        110,
        exp(20.0, 200.0, 2000.0, 100.0),
    )
    .unit("Hz", 0),
    Param::new(
        "return_lp",
        "Return Low-pass",
        111,
        exp(1000.0, 6000.0, 20000.0, 9000.0),
    )
    .unit("Hz", 0)
    .kit(),
    Param::new("return_width", "Return Width", 112, lin(0.0, 2.0, 1.0)).kit(),
    Param::new("return_level", "Return Level", 113, LEVEL).unit("dB", 1),
    Param::new("return_degrade", "Return Degrade", 114, toggle(true)).kit(),
    Param::new(
        "return_clock",
        "Return Clock",
        115,
        exp(4000.0, 16000.0, 48000.0, 24000.0),
    )
    .unit("Hz", 0)
    .kit(),
    Param::new("return_law", "Return Law", 117, steps(LAW, 0)).kit(),
    Param::new("return_dac_bits", "Return Bits", 118, steps(BITS, 0)).kit(),
    // bus
    Param::new("clip_drive", "Clip Drive", 200, lin(0.0, 24.0, 0.0)).unit("dB", 1),
    Param::new(
        "glue_threshold",
        "Glue Threshold",
        201,
        lin(-40.0, 0.0, -12.0),
    )
    .unit("dB", 1),
    Param::new("glue_ratio", "Glue Ratio", 202, exp(1.0, 2.0, 10.0, 2.0))
        .unit(":1", 1)
        .kit(),
    Param::new("glue_attack", "Glue Attack", 203, exp(0.1, 3.0, 30.0, 10.0))
        .unit("ms", 1)
        .kit(),
    Param::new(
        "glue_release",
        "Glue Release",
        204,
        exp(50.0, 200.0, 1200.0, 200.0),
    )
    .unit("ms", 0)
    .kit(),
    Param::new("glue_makeup", "Glue Makeup", 205, lin(0.0, 18.0, 0.0)).unit("dB", 1),
    Param::new("bus_mix", "Bus Mix", 206, lin(0.0, 1.0, 1.0)).kit(),
    // the machine's kit (ADR 0002 §2): the kit-wide controls' values
    Param::new("kit", "Kit", 500, steps(YEARS, DEFAULT_KIT)),
    // the tape echo (ADR 0003)
    Param::new(
        "echo_time",
        "Echo Time",
        600,
        exp(20.0, 250.0, 1000.0, 375.0),
    )
    .unit("ms", 0),
    Param::new("echo_sync", "Echo Sync", 601, toggle(false)),
    Param::new("echo_division", "Echo Division", 602, steps(DIVISIONS, 6)),
    Param::new("echo_feedback", "Echo Feedback", 603, lin(0.0, 0.95, 0.4)),
    Param::new("echo_tone", "Echo Tone", 604, lin(0.0, 1.0, 0.5)),
    Param::new("echo_wobble", "Echo Wow", 605, lin(0.0, 1.0, 0.3)),
    Param::new("echo_drive", "Echo Drive", 606, lin(0.0, 24.0, 6.0)).unit("dB", 1),
    Param::new("echo_level", "Echo Level", 607, LEVEL).unit("dB", 1),
    // every layer and the return past their DACs, whatever the kit
    Param::new("modern", "Modern", 501, toggle(false)),
    // the kit-wide macro (ADR 0002 §4, 0038), among the macros' ids:
    // 300–302 were the snare's Weight, Crack and Size, now its
    // Character's, and 303 Era (all retired, kept in the ledger)
    Param::new("degrade", "Degrade", 304, lin(0.0, 1.0, 0.0)),
    // routing (0072): off, the reverb's and echo's returns leave the bus
    // and play on the FX output alone
    Param::new("fx_main", "FX to Main", 2, toggle(true)).patch_state(),
];

/// A voice's body model (ADR 0001 §3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Body {
    /// A swept sine or triangle.
    Kick,
    /// One or two bridged-T resonators.
    BridgedT,
    /// Square oscillators into a band-pass.
    Metal,
    /// None: noise and PCM only.
    None,
}

/// One voice.
#[derive(Clone, Copy, Debug)]
pub struct Voice {
    /// Its Rust name, `snake_case`.
    pub key: &'static str,
    /// What hosts show, prefixing its parameters' names.
    pub name: &'static str,
    /// Its parameters' ids start here: never change it.
    pub base: u32,
    /// Its body model.
    pub body: Body,
    /// Defaults that differ from [`VOICE`]'s, by key.
    pub defaults: &'static [(&'static str, f32)],
    /// What its Character control does.
    pub character: Character,
}

/// A layer of a voice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    /// The synthesised body.
    Body,
    /// The noise.
    Noise,
    /// The ROM hit.
    Pcm,
}

impl Layer {
    /// Its position in a voice's layers: body, noise, PCM.
    #[must_use]
    pub const fn position(self) -> usize {
        match self {
            Self::Body => 0,
            Self::Noise => 1,
            Self::Pcm => 2,
        }
    }
}

/// A voice's own macro (ADR 0002 §4): one bipolar control, at 0 the kit
/// as voiced, chosen per voice for what the voice has to move (0035's
/// sweep; the user, 2026-12-08).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Character {
    /// The first layer against the rest (the second, named for it, and
    /// the third with it): below 0 the rest turns down, to silence at
    /// -1; above 0 the first, to silence at +1. The ends are as loud
    /// as each other: the engine raises the quieter by a tilt measured
    /// per kit.
    Balance(Layer, Layer),
    /// The snare's: a Body/Noise [`Balance`](Self::Balance), each end
    /// shaped as well (0024's Weight and Crack, folded in by 0038).
    /// Toward −1, Weight: the body lower by up to [`WEIGHT_SEMIS`] and
    /// a low shelf up by up to [`WEIGHT_SHELF_DB`]; toward +1, Crack:
    /// Transient up by up to [`CRACK_TRANSIENT`].
    WeightCrack,
    /// The body's pitch envelope deeper or shallower, by up to
    /// [`SWEEP_SEMIS`], and below a fall of 0 a rise, to
    /// [`SWEEP_FLOOR`]: a voice the kit gives no fall still moves.
    Sweep,
    /// Snappy moved by up to [`SNAP_REACH`] either way.
    Snap,
    /// A metal body's band-pass moved by up to [`BAND_OCTAVES`].
    Band,
}

/// Sweep's reach, in semitones of pitch envelope.
pub const SWEEP_SEMIS: f32 = 24.0;
/// The least pitch envelope Sweep reaches: a rise, in semitones.
pub const SWEEP_FLOOR: f32 = -12.0;
/// Snap's reach, in Snappy.
pub const SNAP_REACH: f32 = 0.25;
/// Band's reach, in octaves.
pub const BAND_OCTAVES: f32 = 1.5;
/// Weight's body tune at −1, semitones.
pub const WEIGHT_SEMIS: f32 = -2.0;
/// Weight's low shelf at −1, dB.
pub const WEIGHT_SHELF_DB: f32 = 6.0;
/// Crack's Transient at +1.
pub const CRACK_TRANSIENT: f32 = 0.5;

/// Degrade (ADR 0002 §4, 0038), the kit-wide macro, at 1: each layer's
/// own machine worked past its spec. A layer through the DAC loses this
/// many bits of resolution, a fraction at a time.
pub const DEGRADE_BITS: f32 = 4.0;
/// And its clock runs slower, by this many octaves: less bandwidth, and
/// images lower, the hit's pitch kept.
pub const DEGRADE_OCTAVES: f32 = 1.0;
/// A layer past the DAC, analogue: the voice's body this far off pitch,
/// in cents (flat on some voices, sharp on others: [`degrade_sign`]) ...
pub const DEGRADE_CENTS: f32 = 30.0;
/// ... wandering by up to this many cents more, toward a new point every
/// [`DEGRADE_WANDER_MS`] ...
pub const DEGRADE_WANDER_CENTS: f32 = 10.0;
/// ... (in ms) ...
pub const DEGRADE_WANDER_MS: f32 = 1500.0;
/// ... and hiss riding each analogue layer's envelope, this far under it
/// in dB.
pub const DEGRADE_HISS_DB: f32 = -24.0;

/// Whether a degraded voice runs sharp (1) or flat (−1): by its place,
/// alternately, so neighbours part.
#[must_use]
pub const fn degrade_sign(position: usize) -> f32 {
    if position.is_multiple_of(2) {
        1.0
    } else {
        -1.0
    }
}

impl Character {
    /// What hosts call it, after the voice's name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Balance(Layer::Body, Layer::Noise) => "Body/Noise",
            Self::Balance(Layer::Body, Layer::Pcm) => "Body/PCM",
            Self::Balance(_, _) => "Balance",
            Self::WeightCrack => "Weight/Crack",
            Self::Sweep => "Sweep",
            Self::Snap => "Snap",
            Self::Band => "Band",
        }
    }

    /// The faceplate's label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Balance(Layer::Body, Layer::Noise) => "BODY·NOISE",
            Self::Balance(Layer::Body, Layer::Pcm) => "BODY·PCM",
            Self::Balance(_, _) => "BALANCE",
            Self::WeightCrack => "WEIGHT·CRACK",
            Self::Sweep => "SWEEP",
            Self::Snap => "SNAP",
            Self::Band => "BAND",
        }
    }

    /// The layers it balances, first against second (and the third
    /// with the second), if it balances any.
    #[must_use]
    pub const fn balance(self) -> Option<(Layer, Layer)> {
        match self {
            Self::Balance(first, second) => Some((first, second)),
            Self::WeightCrack => Some((Layer::Body, Layer::Noise)),
            Self::Sweep | Self::Snap | Self::Band => None,
        }
    }
}

/// The fourteen voices: the 707's and `LinnDrum`'s repertoire (ADR 0001
/// §2). Bases leave room for 100 parameters each.
pub const VOICES: &[Voice] = &[
    Voice {
        key: "kick",
        name: "Kick",
        base: 1000,
        body: Body::Kick,
        defaults: &[
            ("note", 36.0),
            ("body_decay", 400.0),
            ("body_bend", 24.0),
            ("noise_level", -24.0),
            ("noise_decay", 10.0),
            ("pcm_level", -60.0),
            ("pcm_hit", 0.0),
        ],
        character: Character::Sweep,
    },
    Voice {
        key: "snare",
        name: "Snare",
        base: 1100,
        body: Body::BridgedT,
        defaults: &[
            ("note", 38.0),
            ("body_decay", 120.0),
            ("noise_decay", 180.0),
            ("pcm_level", -18.0),
            ("send", 0.3),
        ],
        character: Character::WeightCrack,
    },
    Voice {
        key: "rim",
        name: "Rim",
        base: 1200,
        body: Body::BridgedT,
        defaults: &[
            ("note", 37.0),
            ("body_decay", 25.0),
            ("body_detune", 1.0),
            ("noise_level", -30.0),
            ("noise_decay", 8.0),
            ("pcm_level", -18.0),
            ("pcm_hit", 2.0),
        ],
        character: Character::Sweep,
    },
    Voice {
        key: "clap",
        name: "Clap",
        base: 1300,
        body: Body::None,
        defaults: &[
            ("note", 39.0),
            ("body_level", -60.0),
            ("noise_decay", 200.0),
            ("noise_bursts", 3.0),
            ("pcm_level", -18.0),
            ("pcm_hit", 3.0),
            ("send", 0.2),
        ],
        character: Character::Snap,
    },
    Voice {
        key: "low_tom",
        name: "Low Tom",
        base: 1400,
        body: Body::BridgedT,
        defaults: &[
            ("note", 41.0),
            ("body_decay", 400.0),
            ("noise_level", -30.0),
            ("pcm_level", -60.0),
            ("pcm_hit", 4.0),
        ],
        character: Character::Sweep,
    },
    Voice {
        key: "mid_tom",
        name: "Mid Tom",
        base: 1500,
        body: Body::BridgedT,
        defaults: &[
            ("note", 45.0),
            ("body_decay", 350.0),
            ("noise_level", -30.0),
            ("pcm_level", -60.0),
            ("pcm_hit", 4.0),
        ],
        character: Character::Sweep,
    },
    Voice {
        key: "high_tom",
        name: "High Tom",
        base: 1600,
        body: Body::BridgedT,
        defaults: &[
            ("note", 48.0),
            ("body_decay", 300.0),
            ("noise_level", -30.0),
            ("pcm_level", -60.0),
            ("pcm_hit", 4.0),
        ],
        character: Character::Sweep,
    },
    Voice {
        key: "closed_hat",
        name: "Closed Hat",
        base: 1700,
        body: Body::Metal,
        defaults: &[
            ("note", 42.0),
            ("choke", 1.0),
            ("body_decay", 50.0),
            ("noise_filter", 1.0),
            ("noise_tune", 7000.0),
            ("noise_decay", 50.0),
            ("pcm_level", -60.0),
        ],
        character: Character::Balance(Layer::Body, Layer::Noise),
    },
    Voice {
        key: "open_hat",
        name: "Open Hat",
        base: 1800,
        body: Body::Metal,
        defaults: &[
            ("note", 46.0),
            ("choke", 1.0),
            ("body_decay", 450.0),
            ("noise_filter", 1.0),
            ("noise_tune", 7000.0),
            ("noise_decay", 450.0),
            ("pcm_level", -60.0),
        ],
        character: Character::Balance(Layer::Body, Layer::Noise),
    },
    Voice {
        key: "crash",
        name: "Crash",
        base: 1900,
        body: Body::Metal,
        defaults: &[
            ("note", 49.0),
            ("body_level", -12.0),
            ("body_decay", 1500.0),
            ("noise_filter", 1.0),
            ("noise_tune", 5000.0),
            ("noise_decay", 1500.0),
            ("pcm_hit", 5.0),
            ("pcm_decay", 2000.0),
        ],
        character: Character::Balance(Layer::Body, Layer::Noise),
    },
    Voice {
        key: "ride",
        name: "Ride",
        base: 2000,
        body: Body::Metal,
        defaults: &[
            ("note", 51.0),
            ("body_level", -12.0),
            ("body_decay", 1200.0),
            ("noise_filter", 1.0),
            ("noise_tune", 8000.0),
            ("noise_level", -18.0),
            ("pcm_hit", 6.0),
            ("pcm_decay", 1500.0),
        ],
        character: Character::Balance(Layer::Body, Layer::Pcm),
    },
    Voice {
        key: "cowbell",
        name: "Cowbell",
        base: 2100,
        body: Body::Metal,
        defaults: &[
            ("note", 56.0),
            ("body_decay", 250.0),
            ("noise_level", -60.0),
            ("pcm_level", -60.0),
        ],
        character: Character::Band,
    },
    Voice {
        key: "claves",
        name: "Claves",
        base: 2200,
        body: Body::BridgedT,
        defaults: &[
            ("note", 75.0),
            ("body_decay", 40.0),
            ("body_detune", 1.0),
            ("noise_level", -60.0),
            ("pcm_level", -60.0),
        ],
        character: Character::Sweep,
    },
    Voice {
        key: "tambourine",
        name: "Tambourine",
        base: 2300,
        body: Body::None,
        defaults: &[
            ("note", 54.0),
            ("body_level", -60.0),
            ("noise_filter", 1.0),
            ("noise_tune", 6000.0),
            ("noise_bursts", 2.0),
            ("noise_decay", 250.0),
            ("pcm_hit", 7.0),
        ],
        character: Character::Snap,
    },
];

/// A kit (ADR 0002 §1): a machine's voicing, labelled by its year. It
/// sets only controls marked `kit`; the rest are parameters.
#[derive(Clone, Copy, Debug)]
pub struct Kit {
    /// Its label: [`YEARS`] in order.
    pub year: &'static str,
    /// Every voice's, over the voices' own defaults.
    pub all: &'static [(&'static str, f32)],
    /// A voice's own, by voice key, over `all`.
    pub voices: &'static [(&'static str, &'static [(&'static str, f32)])],
    /// The kit-wide globals', set by the machine's Kit.
    pub globals: &'static [(&'static str, f32)],
}

/// Every layer through the DAC.
const ALL_THROUGH: [(&str, f32); 3] = [
    ("body_degrade", 1.0),
    ("noise_degrade", 1.0),
    ("pcm_degrade", 1.0),
];

/// The kits (ADR 0002 §1): each year's converter, and its drums voiced
/// apart (0040, a first draft for the user's ears). 1984 is the voices'
/// own defaults. Clock positions: 25, 26.04, 28, 30, 35, 40, 44.1 kHz;
/// Bits: 12, 8, 6, 4.
pub const KITS: &[Kit] = &[
    // Analogue: synthesised layers only, no DAC.
    Kit {
        year: "1980",
        all: &[
            ("pcm_level", -60.0),
            ("body_degrade", 0.0),
            ("noise_degrade", 0.0),
            ("pcm_degrade", 0.0),
        ],
        voices: &[
            (
                "kick",
                &[
                    ("body_decay", 700.0),
                    ("body_bend", 30.0),
                    ("noise_level", -36.0),
                ],
            ),
            (
                "snare",
                &[
                    ("body_tune", -2.0),
                    ("body_decay", 150.0),
                    ("noise_level", 0.0),
                    ("noise_decay", 220.0),
                    ("snappy", 0.65),
                ],
            ),
            ("rim", &[("body_decay", 18.0), ("noise_level", -24.0)]),
            ("clap", &[("noise_bursts", 4.0), ("noise_decay", 260.0)]),
            (
                "low_tom",
                &[
                    ("body_bend", 8.0),
                    ("body_decay", 500.0),
                    ("noise_level", -24.0),
                ],
            ),
            (
                "mid_tom",
                &[
                    ("body_bend", 8.0),
                    ("body_decay", 450.0),
                    ("noise_level", -24.0),
                ],
            ),
            (
                "high_tom",
                &[
                    ("body_bend", 8.0),
                    ("body_decay", 400.0),
                    ("noise_level", -24.0),
                ],
            ),
            ("closed_hat", &[("body_decay", 40.0), ("noise_decay", 40.0)]),
            ("open_hat", &[("body_decay", 600.0), ("noise_decay", 600.0)]),
            (
                "crash",
                &[
                    ("body_level", 0.0),
                    ("noise_tune", 7000.0),
                    ("body_decay", 2500.0),
                    ("noise_decay", 2500.0),
                ],
            ),
            (
                "ride",
                &[
                    ("body_level", -6.0),
                    ("noise_level", -10.0),
                    ("body_decay", 1500.0),
                ],
            ),
            ("cowbell", &[("body_decay", 300.0)]),
            ("claves", &[("body_decay", 30.0)]),
            (
                "tambourine",
                &[("noise_bursts", 3.0), ("noise_decay", 300.0)],
            ),
        ],
        globals: &[("return_degrade", 0.0)],
    },
    // An early ROM machine: 8-bit µ-law at 25 kHz, Tune moving the
    // clock, a reconstruction filter that stays put.
    Kit {
        year: "1982",
        all: &[
            ("velocity_pcm", 100.0),
            ALL_THROUGH[0],
            ALL_THROUGH[1],
            ALL_THROUGH[2],
            ("dac_clock", 0.0),
            ("dac_bits", 1.0),
            ("dac_law", 1.0),
            ("pitch", 0.0),
            ("dac_recon_fixed", 1.0),
        ],
        voices: &[
            (
                "kick",
                &[
                    ("pcm_level", 0.0),
                    ("body_level", -12.0),
                    ("body_decay", 250.0),
                    ("noise_level", -40.0),
                ],
            ),
            (
                "snare",
                &[
                    ("pcm_level", 0.0),
                    ("body_level", -12.0),
                    ("noise_level", -12.0),
                    ("pcm_decay", 150.0),
                ],
            ),
            ("rim", &[("pcm_level", 0.0), ("body_level", -12.0)]),
            ("clap", &[("pcm_level", 0.0), ("noise_level", -12.0)]),
            (
                "low_tom",
                &[
                    ("pcm_level", 0.0),
                    ("body_level", -12.0),
                    ("body_decay", 300.0),
                ],
            ),
            (
                "mid_tom",
                &[
                    ("pcm_level", 0.0),
                    ("body_level", -12.0),
                    ("body_decay", 280.0),
                ],
            ),
            (
                "high_tom",
                &[
                    ("pcm_level", 0.0),
                    ("body_level", -12.0),
                    ("body_decay", 260.0),
                ],
            ),
            // The ROM's hat (0059), short: the closed cut at 45 ms.
            (
                "closed_hat",
                &[
                    ("pcm_level", 3.0),
                    ("pcm_hit", 8.0),
                    ("pcm_decay", 45.0),
                    ("body_level", -24.0),
                    ("noise_level", -60.0),
                ],
            ),
            (
                "open_hat",
                &[
                    ("pcm_level", 5.0),
                    ("pcm_hit", 8.0),
                    ("pcm_decay", 700.0),
                    ("body_level", -24.0),
                    ("noise_level", -60.0),
                ],
            ),
            (
                "crash",
                &[
                    ("pcm_decay", 900.0),
                    ("body_level", -20.0),
                    ("noise_level", -12.0),
                ],
            ),
            (
                "ride",
                &[
                    ("pcm_decay", 900.0),
                    ("body_level", -20.0),
                    ("noise_level", -30.0),
                ],
            ),
            (
                "tambourine",
                &[("pcm_decay", 200.0), ("noise_level", -12.0)],
            ),
            ("cowbell", &[("body_decay", 150.0)]),
            ("claves", &[("body_decay", 25.0)]),
        ],
        globals: &[("return_dac_bits", 1.0)],
    },
    // A hybrid (0055): analogue drums, and hats and cymbals held in a
    // 6-bit ROM at about 30 kHz, linear, Tune moving the clock. As the
    // TR-909, the DAC's output is faded by an analogue VCA (degrade,
    // then envelope: 0057) and low-passed by a fixed filter after it.
    Kit {
        year: "1983",
        all: &[
            ("pcm_level", -60.0),
            ("body_degrade", 0.0),
            ("noise_degrade", 0.0),
            ("pcm_degrade", 0.0),
            ("dac_clock", 3.0),
            ("dac_bits", 2.0),
            ("dac_law", 0.0),
            ("pitch", 0.0),
            ("dac_recon", 1.0),
            ("dac_recon_fixed", 1.0),
        ],
        voices: &[
            (
                "kick",
                &[
                    ("body_decay", 450.0),
                    ("body_bend", 20.0),
                    ("noise_level", -18.0),
                    ("noise_decay", 6.0),
                ],
            ),
            (
                "snare",
                &[
                    ("body_tune", 2.0),
                    ("body_decay", 130.0),
                    ("noise_level", -3.0),
                    ("noise_decay", 200.0),
                    ("snappy", 0.6),
                ],
            ),
            // A sharp rim shot, clicking.
            (
                "rim",
                &[
                    ("body_tune", 3.0),
                    ("body_decay", 12.0),
                    ("noise_level", -18.0),
                ],
            ),
            ("clap", &[("noise_bursts", 4.0), ("noise_decay", 220.0)]),
            (
                "low_tom",
                &[
                    ("body_bend", 6.0),
                    ("body_decay", 380.0),
                    ("noise_level", -30.0),
                ],
            ),
            (
                "mid_tom",
                &[
                    ("body_bend", 6.0),
                    ("body_decay", 340.0),
                    ("noise_level", -30.0),
                ],
            ),
            (
                "high_tom",
                &[
                    ("body_bend", 6.0),
                    ("body_decay", 300.0),
                    ("noise_level", -30.0),
                ],
            ),
            // The hats: the ROM's, its own ring stored at 6 bits, cut
            // short by PCM Decay as the 909's VCA cut its one hat (0058).
            // The metal body is under them at -24 dB, for Character to
            // turn to (0059).
            (
                "closed_hat",
                &[
                    ("pcm_degrade", 1.0),
                    ("pcm_level", 0.0),
                    ("pcm_hit", 8.0),
                    ("pcm_decay", 60.0),
                    ("body_level", -24.0),
                    ("noise_level", -60.0),
                ],
            ),
            (
                "open_hat",
                &[
                    ("pcm_degrade", 1.0),
                    ("pcm_level", 0.0),
                    ("pcm_hit", 8.0),
                    ("pcm_decay", 1500.0),
                    ("body_level", -24.0),
                    ("noise_level", -60.0),
                ],
            ),
            (
                "crash",
                &[
                    ALL_THROUGH[0],
                    ALL_THROUGH[1],
                    ALL_THROUGH[2],
                    ("pcm_level", 0.0),
                    ("pcm_decay", 1800.0),
                    ("body_level", -24.0),
                    ("noise_level", -18.0),
                ],
            ),
            (
                "ride",
                &[
                    ALL_THROUGH[0],
                    ALL_THROUGH[1],
                    ALL_THROUGH[2],
                    ("pcm_level", 0.0),
                    ("pcm_decay", 1800.0),
                    ("body_level", -20.0),
                    ("noise_level", -30.0),
                ],
            ),
            // The machine had none: a short, higher cowbell and claves.
            ("cowbell", &[("body_tune", 1.0), ("body_decay", 200.0)]),
            ("claves", &[("body_tune", 2.0), ("body_decay", 40.0)]),
        ],
        globals: &[],
    },
    // A ROM machine at 35 kHz, 8-bit µ-law, and the gated room.
    Kit {
        year: "1984",
        all: &[
            ALL_THROUGH[0],
            ALL_THROUGH[1],
            ALL_THROUGH[2],
            ("dac_clock", 4.0),
            ("dac_bits", 1.0),
            ("dac_law", 1.0),
            ("pitch", 0.0),
        ],
        // The voices' defaults but the hats: the ROM's (0059), as the
        // `LinnDrum`'s were recordings.
        voices: &[
            (
                "closed_hat",
                &[
                    ("pcm_level", 3.0),
                    ("pcm_hit", 8.0),
                    ("pcm_decay", 100.0),
                    ("body_level", -24.0),
                    ("noise_level", -60.0),
                ],
            ),
            (
                "open_hat",
                &[
                    ("pcm_level", 5.0),
                    ("pcm_hit", 8.0),
                    ("pcm_decay", 1200.0),
                    ("body_level", -24.0),
                    ("noise_level", -60.0),
                ],
            ),
        ],
        globals: &[("gate_comp", 0.5)],
    },
    // A 12-bit sampler at 26.04 kHz, read as a sampler at Resample.
    Kit {
        year: "1987",
        all: &[
            ("velocity_pcm", 100.0),
            ALL_THROUGH[0],
            ALL_THROUGH[1],
            ALL_THROUGH[2],
            ("dac_clock", 1.0),
            ("dac_bits", 0.0),
            ("dac_law", 0.0),
            ("pitch", 1.0),
            ("dac_recon", 1.0),
        ],
        voices: &[
            (
                "kick",
                &[
                    ("pcm_level", -3.0),
                    ("body_level", -3.0),
                    ("body_decay", 550.0),
                    ("body_bend", 18.0),
                ],
            ),
            (
                "snare",
                &[
                    ("pcm_level", -3.0),
                    ("body_tune", -3.0),
                    ("noise_decay", 260.0),
                    ("pcm_decay", 400.0),
                ],
            ),
            ("rim", &[("pcm_level", -6.0)]),
            (
                "clap",
                &[
                    ("pcm_level", -3.0),
                    ("noise_bursts", 4.0),
                    ("noise_decay", 300.0),
                ],
            ),
            (
                "low_tom",
                &[
                    ("pcm_level", -3.0),
                    ("body_bend", 6.0),
                    ("body_decay", 550.0),
                ],
            ),
            (
                "mid_tom",
                &[
                    ("pcm_level", -3.0),
                    ("body_bend", 6.0),
                    ("body_decay", 500.0),
                ],
            ),
            (
                "high_tom",
                &[
                    ("pcm_level", -3.0),
                    ("body_bend", 6.0),
                    ("body_decay", 450.0),
                ],
            ),
            (
                "closed_hat",
                &[
                    ("body_level", -6.0),
                    ("noise_tune", 6000.0),
                    ("body_decay", 70.0),
                    ("noise_decay", 70.0),
                ],
            ),
            (
                "open_hat",
                &[
                    ("body_level", -12.0),
                    ("noise_tune", 5000.0),
                    ("body_decay", 800.0),
                    ("noise_decay", 800.0),
                ],
            ),
            (
                "crash",
                &[
                    ("pcm_decay", 2500.0),
                    ("pcm_tune", -2.0),
                    ("body_level", -18.0),
                    ("noise_level", -12.0),
                ],
            ),
            (
                "ride",
                &[
                    ("pcm_decay", 2500.0),
                    ("pcm_tune", -3.0),
                    ("body_level", -18.0),
                    ("noise_level", -12.0),
                ],
            ),
            ("cowbell", &[("body_tune", -2.0), ("body_decay", 350.0)]),
            ("claves", &[("body_tune", -2.0), ("body_decay", 50.0)]),
            ("tambourine", &[("pcm_decay", 400.0), ("noise_level", -9.0)]),
        ],
        globals: &[],
    },
    // A 12-bit sampler at 40 kHz.
    Kit {
        year: "1988",
        all: &[
            ("velocity_pcm", 60.0),
            ALL_THROUGH[0],
            ALL_THROUGH[1],
            ALL_THROUGH[2],
            ("dac_clock", 5.0),
            ("dac_bits", 0.0),
            ("dac_law", 0.0),
            ("pitch", 1.0),
            ("dac_recon", 3.0),
        ],
        voices: &[
            (
                "kick",
                &[
                    ("pcm_level", -9.0),
                    ("body_level", -2.0),
                    ("body_decay", 300.0),
                    ("body_tune", 2.0),
                    ("noise_level", -12.0),
                ],
            ),
            (
                "snare",
                &[
                    ("pcm_level", -6.0),
                    ("body_tune", 3.0),
                    ("snappy", 0.6),
                    ("noise_tune", 8000.0),
                    ("noise_decay", 150.0),
                ],
            ),
            ("rim", &[("pcm_level", -9.0), ("body_tune", 2.0)]),
            (
                "clap",
                &[
                    ("pcm_level", -12.0),
                    ("noise_bursts", 2.0),
                    ("noise_decay", 150.0),
                ],
            ),
            (
                "low_tom",
                &[
                    ("pcm_level", -9.0),
                    ("body_tune", 2.0),
                    ("body_decay", 300.0),
                ],
            ),
            (
                "mid_tom",
                &[
                    ("pcm_level", -9.0),
                    ("body_tune", 2.0),
                    ("body_decay", 280.0),
                ],
            ),
            (
                "high_tom",
                &[
                    ("pcm_level", -9.0),
                    ("body_tune", 2.0),
                    ("body_decay", 260.0),
                ],
            ),
            (
                "closed_hat",
                &[
                    ("noise_tune", 9000.0),
                    ("body_level", -12.0),
                    ("body_decay", 70.0),
                    ("noise_decay", 70.0),
                ],
            ),
            (
                "open_hat",
                &[
                    ("noise_tune", 9000.0),
                    ("body_level", -12.0),
                    ("body_decay", 700.0),
                    ("noise_decay", 700.0),
                ],
            ),
            (
                "crash",
                &[
                    ("pcm_decay", 3000.0),
                    ("pcm_tune", 2.0),
                    ("body_level", -18.0),
                    ("noise_tune", 7500.0),
                    ("noise_decay", 2500.0),
                ],
            ),
            (
                "ride",
                &[
                    ("pcm_decay", 2500.0),
                    ("pcm_tune", 2.0),
                    ("body_level", -18.0),
                    ("noise_level", -12.0),
                    ("noise_tune", 10000.0),
                ],
            ),
            ("cowbell", &[("body_tune", 2.0), ("body_decay", 180.0)]),
            ("claves", &[("body_tune", 2.0), ("body_decay", 25.0)]),
            (
                "tambourine",
                &[("noise_tune", 9000.0), ("noise_level", -6.0)],
            ),
        ],
        globals: &[],
    },
    // A 16-bit ROM machine at 44.1 kHz (0056): the Roland R-8's and
    // MPC3000's rate; 12 bits stand for 16, as finer is no more heard.
    // Its sound is its voicing: short, bright ROM hits forward.
    Kit {
        year: "1990",
        all: &[
            ("velocity_pcm", 100.0),
            ALL_THROUGH[0],
            ALL_THROUGH[1],
            ALL_THROUGH[2],
            ("dac_clock", 6.0),
            ("dac_bits", 0.0),
            ("dac_law", 0.0),
            ("pitch", 1.0),
            ("dac_recon", 2.0),
        ],
        voices: &[
            (
                "kick",
                &[
                    ("pcm_level", 0.0),
                    ("pcm_decay", 300.0),
                    ("body_level", -9.0),
                    ("body_decay", 280.0),
                    ("body_bend", 16.0),
                    ("noise_level", -15.0),
                ],
            ),
            (
                "snare",
                &[
                    ("pcm_level", 0.0),
                    ("pcm_decay", 250.0),
                    ("body_level", -9.0),
                    ("body_tune", 1.0),
                    ("noise_level", -6.0),
                    ("noise_tune", 9000.0),
                    ("noise_decay", 140.0),
                    ("snappy", 0.55),
                ],
            ),
            ("rim", &[("pcm_level", 0.0), ("body_level", -12.0)]),
            (
                "clap",
                &[
                    ("pcm_level", 0.0),
                    ("noise_level", -9.0),
                    ("noise_bursts", 3.0),
                    ("noise_decay", 180.0),
                ],
            ),
            (
                "low_tom",
                &[
                    ("pcm_level", 0.0),
                    ("body_level", -9.0),
                    ("body_bend", 4.0),
                    ("body_decay", 320.0),
                ],
            ),
            (
                "mid_tom",
                &[
                    ("pcm_level", 0.0),
                    ("body_level", -9.0),
                    ("body_bend", 4.0),
                    ("body_decay", 300.0),
                ],
            ),
            (
                "high_tom",
                &[
                    ("pcm_level", 0.0),
                    ("body_level", -9.0),
                    ("body_bend", 4.0),
                    ("body_decay", 280.0),
                ],
            ),
            (
                "closed_hat",
                &[
                    ("body_level", -12.0),
                    ("noise_tune", 9000.0),
                    ("body_decay", 45.0),
                    ("noise_decay", 45.0),
                ],
            ),
            (
                "open_hat",
                &[
                    ("body_level", -12.0),
                    ("noise_tune", 8000.0),
                    ("body_decay", 400.0),
                    ("noise_decay", 400.0),
                ],
            ),
            (
                "crash",
                &[
                    ("pcm_decay", 1800.0),
                    ("pcm_tune", 1.0),
                    ("body_level", -24.0),
                    ("noise_level", -15.0),
                ],
            ),
            (
                "ride",
                &[
                    ("pcm_decay", 1800.0),
                    ("body_level", -24.0),
                    ("noise_level", -18.0),
                ],
            ),
            ("cowbell", &[("body_decay", 180.0)]),
            ("claves", &[("body_decay", 30.0)]),
            (
                "tambourine",
                &[("pcm_decay", 300.0), ("noise_level", -12.0)],
            ),
        ],
        globals: &[("return_degrade", 0.0)],
    },
];
