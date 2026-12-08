//! The declaration: every parameter once (ADR 0001 §10). Plain data, so
//! the build scripts that generate the typed enums and the editor's table
//! can include this file as it is.
//!
//! A voice parameter is declared once and exists for each of the fourteen
//! voices; its id is the voice's base plus its `offset`. A global's id is
//! its own. Ids are what hosts and presets store: never change one, and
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

/// The labels of a degradation stage's bits, 4 to 16, then off (no
/// quantising). Position `i` below 13 is `4 + i` bits.
const BITS: &[&str] = &[
    "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "Off",
];
/// Linear or µ-law quantising.
const LAW: &[&str] = &["Linear", "µ-law"];
/// Where a layer's envelope sits against its degradation.
const ENV_AT: &[&str] = &["Degrade, then envelope", "Envelope, then degrade"];

/// Every voice's parameters (ADR 0001 §3–§5, §8). Offsets are stable ids
/// within a voice: leave gaps, never renumber.
pub const VOICE: &[Param] = &[
    // the voice
    Param::new("level", "Level", 0, LEVEL).unit("dB", 1),
    Param::new("pan", "Pan", 1, bip(1.0)),
    Param::new("tune", "Tune", 2, SEMIS).unit("st", 2),
    Param::new("accent", "Accent", 3, lin(0.0, 1.0, 0.5)),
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
    Param::new("body_level", "Body Level", 10, LEVEL).unit("dB", 1),
    // an offset from the voice's own pitch, which the engine knows
    Param::new("body_tune", "Body Tune", 11, SEMIS).unit("st", 2),
    Param::new("body_decay", "Body Decay", 12, DECAY).unit("ms", 0),
    Param::new("body_bend", "Body Pitch Env", 13, lin(0.0, 48.0, 0.0)).unit("st", 1),
    Param::new(
        "body_bend_time",
        "Body Pitch Time",
        14,
        exp(1.0, 30.0, 500.0, 30.0),
    )
    .unit("ms", 0),
    Param::new(
        "body_wave",
        "Body Wave",
        15,
        steps(&["Sine", "Triangle"], 0),
    ),
    Param::new("body_detune", "Body Detune", 16, lin(1.0, 3.0, 1.6)).unit("×", 2),
    // noise
    Param::new("noise_level", "Noise Level", 20, LEVEL).unit("dB", 1),
    Param::new(
        "noise_tune",
        "Noise Tune",
        21,
        exp(200.0, 3000.0, 16000.0, 3000.0),
    )
    .unit("Hz", 0),
    Param::new("noise_decay", "Noise Decay", 22, DECAY).unit("ms", 0),
    Param::new(
        "noise_filter",
        "Noise Filter",
        23,
        steps(&["Band-pass", "High-pass"], 0),
    ),
    Param::new("noise_resonance", "Noise Resonance", 24, lin(0.0, 1.0, 0.2)),
    Param::new("snappy", "Snappy", 25, lin(0.0, 1.0, 0.5)),
    Param::new(
        "noise_bursts",
        "Noise Bursts",
        26,
        steps(&["1", "2", "3", "4", "5", "6"], 0),
    ),
    Param::new(
        "noise_spacing",
        "Burst Spacing",
        27,
        exp(2.0, 10.0, 40.0, 10.0),
    )
    .unit("ms", 1),
    // pcm
    Param::new("pcm_level", "PCM Level", 30, LEVEL).unit("dB", 1),
    Param::new("pcm_tune", "PCM Tune", 31, SEMIS).unit("st", 2),
    Param::new("pcm_decay", "PCM Decay", 32, DECAY).unit("ms", 0),
    Param::new(
        "pcm_hit",
        "PCM Hit",
        33,
        steps(
            &[
                "Kick", "Snare", "Rim", "Clap", "Tom", "Crash", "Ride", "Jingle",
            ],
            1,
        ),
    ),
    // degradation: the voice's clock and reconstruction
    Param::new("clock", "Clock", 40, exp(2000.0, 12000.0, 48000.0, 48000.0)).unit("Hz", 0),
    Param::new("track", "Clock Track", 41, lin(0.0, 1.0, 1.0)),
    Param::new(
        "recon",
        "Reconstruction",
        42,
        steps(&["Off", "2-pole", "4-pole", "6-pole"], 2),
    ),
    Param::new(
        "recon_tracks",
        "Reconstruction Tracks Clock",
        43,
        toggle(true),
    ),
    Param::new(
        "recon_cutoff",
        "Reconstruction Cutoff",
        44,
        exp(1000.0, 8000.0, 20000.0, 12000.0),
    )
    .unit("Hz", 0),
    // degradation, per layer: body, noise, pcm
    Param::new("body_degrade", "Body Degrade", 45, toggle(false)),
    Param::new("body_bits", "Body Bits", 46, steps(BITS, 8)),
    Param::new("body_law", "Body Law", 47, steps(LAW, 0)),
    Param::new(
        "body_prefilter",
        "Body Input Filter",
        48,
        lin(0.0, 1.0, 0.0),
    ),
    Param::new("body_env_at", "Body Envelope", 49, steps(ENV_AT, 0)),
    Param::new("noise_degrade", "Noise Degrade", 50, toggle(false)),
    Param::new("noise_bits", "Noise Bits", 51, steps(BITS, 8)),
    Param::new("noise_law", "Noise Law", 52, steps(LAW, 0)),
    Param::new(
        "noise_prefilter",
        "Noise Input Filter",
        53,
        lin(0.0, 1.0, 0.0),
    ),
    Param::new("noise_env_at", "Noise Envelope", 54, steps(ENV_AT, 0)),
    Param::new("pcm_degrade", "PCM Degrade", 55, toggle(true)),
    Param::new("pcm_bits", "PCM Bits", 56, steps(BITS, 4)),
    Param::new("pcm_law", "PCM Law", 57, steps(LAW, 1)),
    Param::new("pcm_prefilter", "PCM Input Filter", 58, lin(0.0, 1.0, 0.0)),
    Param::new("pcm_env_at", "PCM Envelope", 59, steps(ENV_AT, 0)),
    // the chain
    Param::new("drive", "Drive", 60, lin(0.0, 1.0, 0.0)),
    Param::new("tilt", "Tilt", 61, bip(12.0)).unit("dB", 1),
    Param::new("transient", "Transient", 62, bip(1.0)),
    // performance (ADR 0001 §8): from identical hits to a player's
    Param::new("variation", "Variation", 63, lin(0.0, 100.0, 0.0)).unit("%", 0),
    // how far velocity moves the PCM layer's velocity layer (ADR 0001 §8)
    Param::new("velocity_pcm", "Velocity to PCM", 64, lin(0.0, 100.0, 0.0)).unit("%", 0),
    // the mixer (ADR 0001 §9): a voice is heard unless muted, or while
    // any voice is soloed, unless soloed itself
    Param::new("mute", "Mute", 65, toggle(false)),
    Param::new("solo", "Solo", 66, toggle(false)),
];

/// Divisions for a tempo-synced gate hold.
const DIVISIONS: &[&str] = &["1/32", "1/16", "1/8T", "1/8", "1/4T", "1/4", "1/2", "1/1"];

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
    Param::new("gate_division", "Gate Division", 103, steps(DIVISIONS, 3)),
    Param::new(
        "gate_release",
        "Gate Release",
        104,
        exp(1.0, 30.0, 500.0, 30.0),
    )
    .unit("ms", 0),
    Param::new("gate_comp", "Pre-gate Compression", 105, lin(0.0, 1.0, 0.3)),
    Param::new(
        "reverb_shape",
        "Reverb Envelope",
        106,
        steps(&["Flat", "Rising"], 0),
    ),
    Param::new("reverb_density", "Reverb Density", 107, lin(0.0, 1.0, 0.7)),
    Param::new("accent_hold", "Accent to Hold", 108, lin(0.0, 1.0, 0.3)),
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
    .unit("Hz", 0),
    Param::new("return_width", "Return Width", 112, lin(0.0, 2.0, 1.0)),
    Param::new("return_level", "Return Level", 113, LEVEL).unit("dB", 1),
    Param::new("return_degrade", "Return Degrade", 114, toggle(true)),
    Param::new(
        "return_clock",
        "Return Clock",
        115,
        exp(4000.0, 16000.0, 48000.0, 24000.0),
    )
    .unit("Hz", 0),
    Param::new("return_bits", "Return Bits", 116, steps(BITS, 8)),
    Param::new("return_law", "Return Law", 117, steps(LAW, 0)),
    // bus
    Param::new("clip_drive", "Clip Drive", 200, lin(0.0, 24.0, 0.0)).unit("dB", 1),
    Param::new(
        "glue_threshold",
        "Glue Threshold",
        201,
        lin(-40.0, 0.0, -12.0),
    )
    .unit("dB", 1),
    Param::new("glue_ratio", "Glue Ratio", 202, exp(1.0, 2.0, 10.0, 2.0)).unit(":1", 1),
    Param::new("glue_attack", "Glue Attack", 203, exp(0.1, 3.0, 30.0, 10.0)).unit("ms", 1),
    Param::new(
        "glue_release",
        "Glue Release",
        204,
        exp(50.0, 200.0, 1200.0, 200.0),
    )
    .unit("ms", 0),
    Param::new("glue_makeup", "Glue Makeup", 205, lin(0.0, 18.0, 0.0)).unit("dB", 1),
    Param::new("bus_mix", "Bus Mix", 206, lin(0.0, 1.0, 1.0)),
    // macros
    Param::new("weight", "Snare Weight", 300, bip(1.0)),
    Param::new("crack", "Snare Crack", 301, bip(1.0)),
    Param::new("size", "Snare Size", 302, bip(1.0)),
    Param::new("era", "Era", 303, lin(0.0, 1.0, 0.0)),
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
    },
];
