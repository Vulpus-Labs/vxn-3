//! vxn-3's factory bank (ticket 0064), as drafts: each a category, a
//! name, a line saying what it is, the machine's kit (every voice's
//! too, unless the draft sets a voice's own), and what it moves from
//! there. `tests/presets.rs` includes this file, writes each draft as a
//! whole preset under `presets/factory/` (`VXN3_BLESS=1 cargo test -p
//! vxn3 --test presets`) and checks the files are the drafts'.
//!
//! A sound is changed here, then blessed: the files are generated.

use vxn3_params::{Global, Param, Voice, VoiceParam};

/// One factory preset, as what it changes.
pub struct Draft {
    /// Its category: its folder, and the browser's heading.
    pub category: &'static str,
    /// Its name: its file's, unique in the bank.
    pub name: &'static str,
    /// One line on what it is, for the browser's tooltip.
    pub comment: &'static str,
    /// The machine's kit, by position in `def::YEARS`: every voice's
    /// too, unless `set` gives a voice its own.
    pub kit: f32,
    /// The rest, each a parameter's plain value, set after the kit.
    pub set: &'static [(Param, f32)],
}

// The kits by year, as Kit's positions.
const K1980: f32 = 0.0;
const K1982: f32 = 1.0;
const K1983: f32 = 2.0;
const K1984: f32 = 3.0;
const K1987: f32 = 4.0;
const K1988: f32 = 5.0;
const K1990: f32 = 6.0;

// Gate and Echo Division's positions.
const D16T: f32 = 1.0;
const D16: f32 = 2.0;
const D8D: f32 = 6.0;
const D4: f32 = 8.0;
const D4D: f32 = 9.0;

/// A voice's parameter.
const fn v(voice: Voice, param: VoiceParam, value: f32) -> (Param, f32) {
    (Param::Voice(voice, param), value)
}

/// A global.
const fn g(global: Global, value: f32) -> (Param, f32) {
    (Param::Global(global), value)
}

use Global as G;
use Voice::{
    Clap, Claves, ClosedHat, Cowbell, Crash, HighTom, Kick, LowTom, MidTom, OpenHat, Ride, Rim,
    Snare, Tambourine,
};
use VoiceParam as P;

/// The bank, in the browser's order within each category.
pub const DRAFTS: &[Draft] = &[
    Draft {
        category: "Init",
        name: "Init",
        comment: "The 1984 kit as voiced, every control at its default",
        kit: K1984,
        set: &[],
    },
    // Electro: the analogue machine and the hybrid, cowbell and claves
    // up, the clap in the room.
    Draft {
        category: "Electro",
        name: "Breaker",
        comment: "1980's analogue kit: a long swept kick, the clap and cowbell up, an echo on the clap",
        kit: K1980,
        set: &[
            v(Kick, P::Decay, 0.8),
            v(Kick, P::Character, 0.4),
            v(Kick, P::Drive, 0.25),
            v(Clap, P::Send, 0.35),
            v(Clap, P::EchoSend, 0.25),
            v(Cowbell, P::Level, 2.0),
            v(Cowbell, P::Pan, 0.3),
            v(Claves, P::Pan, -0.4),
            v(ClosedHat, P::Variation, 30.0),
            g(G::EchoSync, 1.0),
            g(G::EchoDivision, D8D),
            g(G::EchoFeedback, 0.35),
            g(G::ClipDrive, 4.0),
            g(G::Master, -5.5),
        ],
    },
    Draft {
        category: "Electro",
        name: "Robot Rock",
        comment: "1983's hybrid: driven kick, cracking snare, 6-bit hats, glued",
        kit: K1983,
        set: &[
            v(Kick, P::Drive, 0.45),
            v(Kick, P::Transient, 0.3),
            v(Snare, P::Character, 0.5),
            v(Snare, P::Transient, 0.4),
            v(Snare, P::Send, 0.25),
            v(ClosedHat, P::Tilt, 2.0),
            g(G::GlueThreshold, -20.0),
            g(G::GlueMakeup, 4.0),
            g(G::ClipDrive, 6.0),
            g(G::Master, -5.0),
        ],
    },
    Draft {
        category: "Electro",
        name: "Freestyle",
        comment: "1984's ROM kit with a 1980 kick and toms, a gated snare and syncopated cowbell",
        kit: K1984,
        set: &[
            v(Kick, P::Kit, K1980),
            v(Kick, P::Decay, 0.5),
            v(LowTom, P::Kit, K1980),
            v(MidTom, P::Kit, K1980),
            v(HighTom, P::Kit, K1980),
            v(Snare, P::Send, 0.55),
            v(Cowbell, P::Kit, K1980),
            v(Cowbell, P::Level, 1.0),
            g(G::GateHold, 180.0),
            g(G::ReverbDensity, 0.8),
            g(G::Master, -2.0),
        ],
    },
    Draft {
        category: "Electro",
        name: "Miami Bass",
        comment: "A 1980 kick tuned down and held long, the 1982 ROM's snare and claps",
        kit: K1982,
        set: &[
            v(Kick, P::Kit, K1980),
            v(Kick, P::Tune, -3.0),
            v(Kick, P::Decay, 1.5),
            v(Kick, P::Level, 1.0),
            v(Clap, P::Send, 0.3),
            v(HighTom, P::Tune, 3.0),
            v(Cowbell, P::Kit, K1980),
            g(G::Degrade, 0.2),
            g(G::ClipDrive, 3.0),
            g(G::Master, -5.5),
        ],
    },
    Draft {
        category: "Electro",
        name: "Bleep",
        comment: "1980's rim, claves and cowbell up front, the rim echoing in sixteenths",
        kit: K1980,
        set: &[
            v(Kick, P::Decay, -0.6),
            v(Rim, P::Level, 2.0),
            v(Rim, P::EchoSend, 0.4),
            v(Claves, P::Level, 1.0),
            v(Claves, P::Tune, 5.0),
            v(Cowbell, P::Tune, -2.0),
            v(ClosedHat, P::Decay, -0.5),
            g(G::EchoSync, 1.0),
            g(G::EchoDivision, D16),
            g(G::EchoFeedback, 0.5),
            g(G::EchoTone, 0.7),
            g(G::Master, -1.5),
        ],
    },
    Draft {
        category: "Electro",
        name: "1969",
        comment: "1980's analogue kit as an early rhythm box: a short boxy kick, a hissing snare and hat, a short, sparse plate",
        kit: K1980,
        set: &[
            v(Kick, P::Decay, -1.0),
            v(Kick, P::Tune, 3.0),
            v(Kick, P::Character, -0.5),
            v(Kick, P::Tilt, -3.0),
            v(Snare, P::Character, 0.6),
            v(Snare, P::Tune, 2.0),
            v(Snare, P::Decay, -0.3),
            v(Snare, P::Send, 0.26),
            v(Rim, P::Tune, 2.0),
            v(Rim, P::Send, 0.25),
            v(ClosedHat, P::Character, 0.7),
            v(ClosedHat, P::Decay, -0.5),
            v(OpenHat, P::Character, 0.7),
            v(OpenHat, P::Decay, -1.0),
            v(ClosedHat, P::Send, 0.42),
            v(OpenHat, P::Send, 0.67),
            g(G::ReverbMode, 1.0),
            g(G::GateHold, 390.0),
            g(G::ReverbDensity, 0.0),
            g(G::ReturnHp, 62.0),
            g(G::ReturnLevel, -2.5),
        ],
    },
    // House: the hybrid's drums, a sampler's claps and hats, the bus
    // working.
    Draft {
        category: "House",
        name: "Warehouse",
        comment: "1983's driven kick and open hat, the clap in a short room, the bus clipping",
        kit: K1983,
        set: &[
            v(Kick, P::Drive, 0.35),
            v(Kick, P::Decay, 0.3),
            v(OpenHat, P::Decay, 0.4),
            v(OpenHat, P::Level, -2.0),
            v(Clap, P::Send, 0.25),
            v(Clap, P::Character, 0.3),
            v(Ride, P::Level, -4.0),
            g(G::ClipDrive, 5.0),
            g(G::GlueThreshold, -16.0),
            g(G::GlueMakeup, 2.0),
            g(G::Master, -4.0),
        ],
    },
    Draft {
        category: "House",
        name: "Deep Garage",
        comment: "1987's sampler, softly degraded: a lower kick, the hats darker and swung by Variation",
        kit: K1987,
        set: &[
            v(Kick, P::Tune, -2.0),
            v(Kick, P::Decay, 0.4),
            v(ClosedHat, P::Tilt, -3.0),
            v(ClosedHat, P::Variation, 40.0),
            v(OpenHat, P::Tilt, -3.0),
            v(Rim, P::Send, 0.3),
            v(Rim, P::EchoSend, 0.2),
            g(G::Degrade, 0.3),
            g(G::EchoSync, 1.0),
            g(G::EchoDivision, D8D),
            g(G::EchoWobble, 0.5),
        ],
    },
    Draft {
        category: "House",
        name: "Jack",
        comment: "A 1983 kick under 1987's clap, hats and tambourine, each hit a little different",
        kit: K1987,
        set: &[
            v(Kick, P::Kit, K1983),
            v(Kick, P::Drive, 0.3),
            v(Clap, P::Variation, 40.0),
            v(ClosedHat, P::Variation, 50.0),
            v(Tambourine, P::Variation, 60.0),
            v(Tambourine, P::Pan, 0.35),
            v(Clap, P::Send, 0.2),
            g(G::ClipDrive, 4.0),
            g(G::Master, -3.5),
        ],
    },
    Draft {
        category: "House",
        name: "Acid Room",
        comment: "1983's kick, 1980's hats, the plate: room for an acid line",
        kit: K1983,
        set: &[
            v(ClosedHat, P::Kit, K1980),
            v(OpenHat, P::Kit, K1980),
            v(Clap, P::Kit, K1980),
            v(Clap, P::Send, 0.35),
            v(Snare, P::Send, 0.3),
            g(G::ReverbMode, 1.0),
            g(G::ReverbDensity, 0.6),
            g(G::GateHold, 350.0),
            g(G::ClipDrive, 3.0),
            g(G::Master, -2.5),
        ],
    },
    Draft {
        category: "House",
        name: "Peak Time",
        comment: "1988's 12-bit kit pushed through the glue and the clipper, the crash in the room",
        kit: K1988,
        set: &[
            v(Kick, P::Drive, 0.4),
            v(Kick, P::Transient, 0.4),
            v(Crash, P::Send, 0.3),
            v(Clap, P::Send, 0.25),
            g(G::GlueThreshold, -22.0),
            g(G::GlueMakeup, 5.0),
            g(G::ClipDrive, 8.0),
            g(G::Master, -6.0),
        ],
    },
    // Hip-hop: the 12-bit samplers, Degrade, a tuned-down analogue
    // kick.
    Draft {
        category: "Hip-hop",
        name: "Boom Bap",
        comment: "1987's sampler degraded: a short heavy kick, the snare toward Weight, glued",
        kit: K1987,
        set: &[
            v(Kick, P::Decay, -0.4),
            v(Kick, P::Drive, 0.3),
            v(Snare, P::Character, -0.35),
            v(Snare, P::Send, 0.15),
            v(ClosedHat, P::Level, -3.0),
            v(ClosedHat, P::Variation, 40.0),
            g(G::Degrade, 0.45),
            g(G::GlueThreshold, -18.0),
            g(G::GlueMakeup, 3.0),
            g(G::Master, -1.5),
        ],
    },
    Draft {
        category: "Hip-hop",
        name: "Dusty",
        comment: "1988's kit worn down: Degrade most of the way, dark hats, a wobbling echo on the snare",
        kit: K1988,
        set: &[
            v(ClosedHat, P::Tilt, -5.0),
            v(OpenHat, P::Tilt, -5.0),
            v(Ride, P::Tilt, -4.0),
            v(Snare, P::EchoSend, 0.25),
            v(Snare, P::Send, 0.1),
            g(G::Degrade, 0.7),
            g(G::EchoSync, 1.0),
            g(G::EchoDivision, D4D),
            g(G::EchoWobble, 0.7),
            g(G::EchoTone, 0.3),
            g(G::Master, 1.0),
        ],
    },
    Draft {
        category: "Hip-hop",
        name: "Boom Kick",
        comment: "1980's kick tuned down and held two octaves long, under 1987's snare and hats",
        kit: K1987,
        set: &[
            v(Kick, P::Kit, K1980),
            v(Kick, P::Tune, -5.0),
            v(Kick, P::Decay, 2.0),
            v(Kick, P::Character, -0.3),
            v(Kick, P::Drive, 0.2),
            v(Clap, P::Kit, K1980),
            v(Snare, P::Character, 0.3),
            g(G::Degrade, 0.2),
            g(G::Master, -5.0),
        ],
    },
    Draft {
        category: "Hip-hop",
        name: "Lo-Fi Loop",
        comment: "The 1982 ROM's 8 bits, degraded further, a quarter-note echo on the snare",
        kit: K1982,
        set: &[
            v(Snare, P::EchoSend, 0.3),
            v(Kick, P::Tilt, -3.0),
            v(ClosedHat, P::Tilt, -4.0),
            v(ClosedHat, P::Variation, 30.0),
            g(G::Degrade, 0.55),
            g(G::EchoSync, 1.0),
            g(G::EchoDivision, D4),
            g(G::EchoFeedback, 0.3),
            g(G::EchoTone, 0.25),
            g(G::Master, 2.5),
        ],
    },
    Draft {
        category: "Hip-hop",
        name: "Trap Room",
        comment: "A long 1980 kick, rolling 1990 hats that never hit the same twice, the clap in the room",
        kit: K1990,
        set: &[
            v(Kick, P::Kit, K1980),
            v(Kick, P::Decay, 1.8),
            v(Kick, P::Tune, -2.0),
            v(ClosedHat, P::Variation, 60.0),
            v(ClosedHat, P::Decay, -0.6),
            v(Clap, P::Send, 0.35),
            v(Snare, P::Send, 0.2),
            v(Rim, P::Pan, -0.4),
            g(G::GateHold, 400.0),
            g(G::ReverbMode, 1.0),
            g(G::Master, -3.5),
        ],
    },
    // Pop: 1984's gated room, the 16-bit kit, the plate.
    Draft {
        category: "Pop",
        name: "Gated Room",
        comment: "1984's kit with the snare and toms deep in the gated room",
        kit: K1984,
        set: &[
            v(Snare, P::Send, 0.7),
            v(LowTom, P::Send, 0.5),
            v(MidTom, P::Send, 0.5),
            v(HighTom, P::Send, 0.5),
            v(Snare, P::Character, -0.2),
            g(G::GateHold, 220.0),
            g(G::ReverbDensity, 0.85),
            g(G::ReturnLevel, 1.0),
        ],
    },
    Draft {
        category: "Pop",
        name: "Arena",
        comment: "1984 on the plate: a big snare, toms panned across, the crash in the room",
        kit: K1984,
        set: &[
            v(Snare, P::Send, 0.5),
            v(Snare, P::Decay, 0.3),
            v(LowTom, P::Pan, 0.5),
            v(MidTom, P::Pan, 0.0),
            v(HighTom, P::Pan, -0.5),
            v(LowTom, P::Send, 0.35),
            v(MidTom, P::Send, 0.35),
            v(HighTom, P::Send, 0.35),
            v(Crash, P::Send, 0.3),
            g(G::ReverbMode, 1.0),
            g(G::GateHold, 500.0),
            g(G::ReverbDensity, 0.75),
        ],
    },
    Draft {
        category: "Pop",
        name: "Sheen",
        comment: "1990's 16-bit kit, clean and glued: the closest vxn-3 comes to a modern kit",
        kit: K1990,
        set: &[
            v(Kick, P::Transient, 0.3),
            v(Snare, P::Transient, 0.3),
            v(Snare, P::Send, 0.25),
            v(ClosedHat, P::Tilt, 2.0),
            v(Tambourine, P::Pan, 0.4),
            g(G::GlueThreshold, -18.0),
            g(G::GlueMakeup, 3.0),
            g(G::Master, -1.5),
        ],
    },
    Draft {
        category: "Pop",
        name: "Synthpop",
        comment: "The 1982 ROM's claps and snare, 1980's toms echoing in dotted eighths",
        kit: K1982,
        set: &[
            v(Clap, P::Send, 0.4),
            v(Snare, P::Send, 0.35),
            v(LowTom, P::Kit, K1980),
            v(MidTom, P::Kit, K1980),
            v(HighTom, P::Kit, K1980),
            v(LowTom, P::EchoSend, 0.3),
            v(MidTom, P::EchoSend, 0.3),
            v(HighTom, P::EchoSend, 0.3),
            g(G::EchoSync, 1.0),
            g(G::EchoDivision, D8D),
            g(G::EchoFeedback, 0.45),
            g(G::Master, 2.5),
        ],
    },
    Draft {
        category: "Pop",
        name: "Ballad",
        comment: "1990's kit softened: a long plate, a lighter kick, the ride forward",
        kit: K1990,
        set: &[
            v(Kick, P::Level, -2.0),
            v(Snare, P::Send, 0.45),
            v(Snare, P::Character, -0.25),
            v(Ride, P::Level, 2.0),
            v(Ride, P::Send, 0.2),
            v(ClosedHat, P::Level, -3.0),
            g(G::ReverbMode, 1.0),
            g(G::GateHold, 700.0),
            g(G::GateRelease, 200.0),
            g(G::ReverbDensity, 0.6),
            g(G::Master, 2.5),
        ],
    },
    // Experimental: every control past where a kit would set it.
    Draft {
        category: "Experimental",
        name: "Broken Converter",
        comment: "1983's hybrid with Degrade at full and the clipper hard: cymbals in 2-bit pieces",
        kit: K1983,
        set: &[
            v(Kick, P::Drive, 0.6),
            v(Snare, P::Drive, 0.5),
            g(G::Degrade, 1.0),
            g(G::ClipDrive, 12.0),
            g(G::Master, -7.0),
        ],
    },
    Draft {
        category: "Experimental",
        name: "Pitched Metal",
        comment: "1980's metal voices tuned down and banded wide, ringing into a long echo",
        kit: K1980,
        set: &[
            v(Cowbell, P::Tune, -7.0),
            v(Cowbell, P::Character, -1.0),
            v(ClosedHat, P::Tune, -5.0),
            v(OpenHat, P::Tune, -5.0),
            v(OpenHat, P::Character, -0.6),
            v(Ride, P::Tune, -3.0),
            v(Cowbell, P::EchoSend, 0.4),
            v(OpenHat, P::EchoSend, 0.3),
            g(G::EchoFeedback, 0.75),
            g(G::EchoTime, 300.0),
            g(G::EchoTone, 0.6),
            g(G::Master, -2.0),
        ],
    },
    Draft {
        category: "Experimental",
        name: "Dub Echo",
        comment: "The snare and rim into the tape echo, feeding back and wobbling",
        kit: K1987,
        set: &[
            v(Snare, P::EchoSend, 0.5),
            v(Rim, P::EchoSend, 0.6),
            v(Clap, P::EchoSend, 0.4),
            v(Snare, P::Send, 0.0),
            g(G::EchoSync, 1.0),
            g(G::EchoDivision, D4D),
            g(G::EchoFeedback, 0.8),
            g(G::EchoWobble, 0.8),
            g(G::EchoDrive, 12.0),
            g(G::EchoTone, 0.35),
        ],
    },
    Draft {
        category: "Experimental",
        name: "Underwater",
        comment: "Every voice dark and long, a dense plate, the return's lows let in",
        kit: K1984,
        set: &[
            v(Kick, P::Tilt, -8.0),
            v(Snare, P::Tilt, -10.0),
            v(Snare, P::Decay, 1.0),
            v(ClosedHat, P::Tilt, -10.0),
            v(OpenHat, P::Tilt, -10.0),
            v(Clap, P::Tilt, -8.0),
            v(Snare, P::Send, 0.5),
            v(Clap, P::Send, 0.5),
            g(G::ReverbMode, 1.0),
            g(G::ReverbDensity, 1.0),
            g(G::GateHold, 900.0),
            g(G::ReturnHp, 40.0),
            g(G::Master, -2.0),
        ],
    },
    Draft {
        category: "Experimental",
        name: "Clockwork",
        comment: "1990's claves, rim and cowbell tuned up, never the same twice, echoing in triplets",
        kit: K1990,
        set: &[
            v(Claves, P::Tune, 12.0),
            v(Claves, P::Variation, 70.0),
            v(Rim, P::Tune, 7.0),
            v(Rim, P::Variation, 70.0),
            v(Cowbell, P::Tune, 5.0),
            v(Cowbell, P::Variation, 50.0),
            v(Claves, P::EchoSend, 0.35),
            v(Rim, P::EchoSend, 0.35),
            g(G::EchoSync, 1.0),
            g(G::EchoDivision, D16T),
            g(G::EchoFeedback, 0.55),
            g(G::Master, 2.0),
        ],
    },
];
