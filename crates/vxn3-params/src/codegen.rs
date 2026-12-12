//! From the declaration ([`crate::def`]) to code and documents: the
//! typed enums the engine matches on, the editor's `ParamSpec` table,
//! `PARAMETERS.md`, and the id ledger's check. Plain `std`, so build
//! scripts include this file as it is.
//!
//! Every control has a slot: the globals first, in [`GLOBAL`]'s order;
//! then each voice in [`VOICES`]' order, its controls in [`VOICE`]'s.
//! The engine keeps its values by slot. The parameters, what hosts see,
//! are the controls not set by a kit (ADR 0002 §3), indexed in the same
//! order with the kit's left out, and those only a few voices have
//! (`.only`, ADR 0004 §5) after every voice's, voice by voice. Ids, not
//! indices, are what hosts store, so the layout may change; ids may not.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;

use crate::def::{DEFAULT_KIT, GLOBAL, KITS, Kind, Param, VOICE, VOICES, Voice, YEARS};

/// One generated parameter: its id, ledger key, host name and kind (a
/// voice's defaults applied).
#[derive(Clone, Debug)]
pub struct Row {
    /// What hosts store.
    pub id: u32,
    /// `master`, or `voice.param` (`kick.body_tune`): what the ledger
    /// records with the id.
    pub key: String,
    /// What hosts show.
    pub name: String,
    /// Its values, its voice's default applied.
    pub kind: Kind,
    /// The declaration it came from.
    pub param: Param,
    /// Whether it exists, with an id: false for a voice's slot of a
    /// parameter only other voices have (`.only`).
    pub issued: bool,
}

/// `body_tune` → `BodyTune`.
#[must_use]
pub fn camel(key: &str) -> String {
    key.split('_')
        .map(|w| {
            let mut c = w.chars();
            c.next()
                .map(|f| f.to_ascii_uppercase().to_string() + c.as_str())
                .unwrap_or_default()
        })
        .collect()
}

/// `kind` with its default replaced by `value`, if `value` fits.
// Defaults are declared literals: exact comparison is meant.
#[allow(clippy::float_cmp)]
fn with_default(kind: Kind, value: f32) -> Result<Kind, String> {
    let in_range = |min: f32, max: f32| {
        if (min..=max).contains(&value) {
            Ok(())
        } else {
            Err(format!("{value} is outside {min}..={max}"))
        }
    };
    Ok(match kind {
        Kind::Linear { min, max, .. } => {
            in_range(min, max)?;
            Kind::Linear {
                min,
                max,
                default: value,
            }
        }
        Kind::Exp { min, mid, max, .. } => {
            in_range(min, max)?;
            Kind::Exp {
                min,
                mid,
                max,
                default: value,
            }
        }
        Kind::Stepped { labels, .. } => {
            #[allow(clippy::cast_precision_loss)]
            in_range(0.0, (labels.len() - 1) as f32)?;
            if value.fract() != 0.0 {
                return Err(format!("{value} isn't a whole position"));
            }
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            Kind::Stepped {
                labels,
                default: value as usize,
            }
        }
        Kind::Toggle { .. } => {
            if value != 0.0 && value != 1.0 {
                return Err(format!("{value} isn't 0 (off) or 1 (on)"));
            }
            Kind::Toggle {
                default: value == 1.0,
            }
        }
        Kind::Bipolar { max } => {
            if value != 0.0 {
                return Err(format!(
                    "a bipolar parameter's default is its centre, 0, not {value}"
                ));
            }
            Kind::Bipolar { max }
        }
    })
}

/// Whether `value` is one `kind` takes.
// Kit values are declared literals: exact comparison is meant.
#[allow(clippy::float_cmp)]
fn check_value(kind: Kind, value: f32) -> Result<(), String> {
    let (min, max) = match kind {
        Kind::Linear { min, max, .. } | Kind::Exp { min, max, .. } => (min, max),
        Kind::Bipolar { max } => (-max, max),
        #[allow(clippy::cast_precision_loss)]
        Kind::Stepped { labels, .. } => {
            if value.fract() != 0.0 {
                return Err(format!("{value} isn't a whole position"));
            }
            (0.0, (labels.len() - 1) as f32)
        }
        Kind::Toggle { .. } => {
            return if value == 0.0 || value == 1.0 {
                Ok(())
            } else {
                Err(format!("{value} isn't 0 (off) or 1 (on)"))
            };
        }
    };
    if (min..=max).contains(&value) {
        Ok(())
    } else {
        Err(format!("{value} is outside {min}..={max}"))
    }
}

/// `kind` with its default at `value`, unchecked: for showing a kit's
/// value as the kind shows its default.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn with_value(kind: Kind, value: f32) -> Kind {
    match kind {
        Kind::Linear { min, max, .. } => Kind::Linear {
            min,
            max,
            default: value,
        },
        Kind::Exp { min, mid, max, .. } => Kind::Exp {
            min,
            mid,
            max,
            default: value,
        },
        Kind::Stepped { labels, .. } => Kind::Stepped {
            labels,
            default: value as usize,
        },
        Kind::Toggle { .. } => Kind::Toggle {
            default: value >= 0.5,
        },
        Kind::Bipolar { max } => Kind::Linear {
            min: -max,
            max,
            default: value,
        },
    }
}

/// A declared kind's own sense: ranges the right way round, an exp's
/// half-travel inside its range and above zero, defaults in range.
fn check_kind(p: &Param) -> Result<(), String> {
    match p.kind {
        Kind::Linear { min, max, default } if min < max && (min..=max).contains(&default) => Ok(()),
        Kind::Linear { min, max, default } => Err(format!(
            "its range {min}..={max} is empty or its default {default} is outside it"
        )),
        Kind::Exp {
            min,
            mid,
            max,
            default,
        } if 0.0 < min && min < mid && mid < max && (min..=max).contains(&default) => Ok(()),
        Kind::Exp { .. } => {
            Err("an exp range needs 0 < min < mid < max and its default inside it".to_owned())
        }
        Kind::Bipolar { max } if max > 0.0 => Ok(()),
        Kind::Bipolar { .. } => Err("a bipolar range needs a positive max".to_owned()),
        Kind::Stepped { labels, default } if default < labels.len() => Ok(()),
        Kind::Stepped { .. } => Err("its default position is past its labels".to_owned()),
        Kind::Toggle { .. } => Ok(()),
    }
}

/// One voice's rows, its defaults applied.
fn voice_rows(v: &Voice) -> Result<Vec<Row>, String> {
    for (key, _) in v.defaults {
        match VOICE.iter().find(|p| p.key == *key) {
            None => {
                return Err(format!(
                    "voice `{}` overrides the default of `{key}`, which no voice parameter is \
                     called; fix the key in its `defaults` (def.rs)",
                    v.key
                ));
            }
            Some(p) if !has(v, p) => {
                return Err(format!(
                    "voice `{}` overrides the default of `{key}`, which only {:?} have; drop it \
                     from its `defaults` or add the voice to the parameter's `.only` (def.rs)",
                    v.key, p.only
                ));
            }
            Some(_) => {}
        }
    }
    VOICE
        .iter()
        .map(|p| {
            let kind = match v.defaults.iter().find(|(k, _)| *k == p.key) {
                None => p.kind,
                Some((_, value)) => with_default(p.kind, *value).map_err(|e| {
                    format!(
                        "voice `{}`'s default for `{}`: {e}; fix it in its `defaults` (def.rs)",
                        v.key, p.key
                    )
                })?,
            };
            Ok(Row {
                id: v.base + p.id,
                key: format!("{}.{}", v.key, p.key),
                // A voice's Character is named for what it does there.
                name: if p.key == "character" {
                    format!("{} {}", v.name, v.character.name())
                } else {
                    format!("{} {}", v.name, p.name)
                },
                kind,
                param: *p,
                issued: has(v, p),
            })
        })
        .collect()
}

/// Whether voice `v` has voice parameter `p`.
fn has(v: &Voice, p: &Param) -> bool {
    p.only.is_empty() || p.only.contains(&v.key)
}

/// Every control's row, in slot order, after checking the declaration: keys
/// unique, voice offsets under 100, globals' ids under 1000, ids unique.
///
/// # Errors
///
/// What is wrong, naming the parameters and the fix.
pub fn rows() -> Result<Vec<Row>, String> {
    for (list, what) in [(GLOBAL, "global"), (VOICE, "voice parameter")] {
        let mut seen = HashMap::new();
        for p in list {
            if let Some(other) = seen.insert(p.key, p.name) {
                return Err(format!(
                    "two {what}s are called `{}` (\"{other}\" and \"{}\"); rename one (def.rs)",
                    p.key, p.name
                ));
            }
        }
    }
    if let Some(p) = VOICE.iter().find(|p| p.id >= 100) {
        return Err(format!(
            "voice parameter `{}` has offset {}; a voice has room for 100 (0–99)",
            p.key, p.id
        ));
    }
    if let Some(p) = GLOBAL.iter().find(|p| p.id == 0 || p.id >= 1000) {
        return Err(format!(
            "global `{}` has id {}; globals take 1–999, voices 1000 and up",
            p.key, p.id
        ));
    }
    for p in GLOBAL.iter().chain(VOICE) {
        check_kind(p).map_err(|e| format!("`{}`: {e}; fix it in def.rs", p.key))?;
    }
    if let Some(p) = GLOBAL.iter().find(|p| !p.only.is_empty()) {
        return Err(format!(
            "global `{}` is `.only` some voices; only a voice parameter can be (def.rs)",
            p.key
        ));
    }
    for p in VOICE.iter().filter(|p| !p.only.is_empty()) {
        if p.kit {
            return Err(format!(
                "`{}` is both a kit's and `.only` some voices; a kit sets every voice's (def.rs)",
                p.key
            ));
        }
        if let Some(k) = p.only.iter().find(|k| !VOICES.iter().any(|v| v.key == **k)) {
            return Err(format!(
                "`{}` is `.only` voice `{k}`, which no voice is called; fix the key (def.rs)",
                p.key
            ));
        }
    }
    let mut rows: Vec<Row> = GLOBAL
        .iter()
        .map(|p| Row {
            id: p.id,
            key: p.key.to_owned(),
            name: p.name.to_owned(),
            kind: p.kind,
            param: *p,
            issued: true,
        })
        .collect();
    for v in VOICES {
        rows.extend(voice_rows(v)?);
    }
    let mut by_id: HashMap<u32, &str> = HashMap::new();
    for r in rows.iter().filter(|r| r.issued) {
        if let Some(other) = by_id.insert(r.id, &r.key) {
            return Err(format!(
                "`{other}` and `{}` both have id {}; give one another id (def.rs)",
                r.key, r.id
            ));
        }
    }
    Ok(rows)
}

/// Each kit's value for every control, by slot: the voices' defaults,
/// the kit's values for every voice over them, a voice's own over those,
/// and the kit-wide globals'. Checked: the kits are [`YEARS`] in order,
/// each names only controls set by a kit, and each value fits.
///
/// # Errors
///
/// What is wrong, naming the kit, the control and the fix.
pub fn kit_values() -> Result<Vec<Vec<f32>>, String> {
    let rows = rows()?;
    let years: Vec<&str> = KITS.iter().map(|k| k.year).collect();
    if years != YEARS {
        return Err(format!(
            "the kits are {years:?} but YEARS is {YEARS:?}; keep KITS in YEARS' order (def.rs)"
        ));
    }
    if DEFAULT_KIT >= KITS.len() {
        return Err(format!(
            "DEFAULT_KIT {DEFAULT_KIT} is past the kits (def.rs)"
        ));
    }
    let base: Vec<f32> = rows.iter().map(|r| default_of(r.kind)).collect();
    let control = |list: &'static [Param], key: &str, kit: &str, what: &str| {
        let i = list.iter().position(|p| p.key == key).ok_or_else(|| {
            format!("kit {kit} sets `{key}`, which no {what} is called; fix the key (def.rs)")
        })?;
        if !list[i].kit {
            return Err(format!(
                "kit {kit} sets `{key}`, a parameter: a kit sets only controls marked `.kit()`; \
                 drop it from the kit or mark it (def.rs)"
            ));
        }
        Ok(i)
    };
    let mut out = Vec::new();
    for kit in KITS {
        let mut values = base.clone();
        for (key, value) in kit.globals {
            let i = control(GLOBAL, key, kit.year, "global")?;
            check_value(GLOBAL[i].kind, *value)
                .map_err(|e| format!("kit {}'s `{key}`: {e} (def.rs)", kit.year))?;
            values[i] = *value;
        }
        for (voice, _) in kit.voices {
            if !VOICES.iter().any(|v| v.key == *voice) {
                return Err(format!(
                    "kit {} voices `{voice}`, which no voice is called (def.rs)",
                    kit.year
                ));
            }
        }
        for (n, v) in VOICES.iter().enumerate() {
            let own = kit
                .voices
                .iter()
                .filter(|(key, _)| *key == v.key)
                .flat_map(|(_, list)| list.iter());
            for (key, value) in kit.all.iter().chain(own) {
                let i = control(VOICE, key, kit.year, "voice control")?;
                check_value(VOICE[i].kind, *value).map_err(|e| {
                    format!("kit {}'s `{key}` for {}: {e} (def.rs)", kit.year, v.key)
                })?;
                values[GLOBAL.len() + n * VOICE.len() + i] = *value;
            }
        }
        out.push(values);
    }
    Ok(out)
}

/// `Param` and its arithmetic, for [`typed`].
const PARAM_IMPL: &str = "/// A control, typed: what the engine matches on. Most are parameters;
/// a kit's are the engine's alone (ADR 0002 §3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Param {
    /// One of the machine's.
    Global(Global),
    /// One of a voice's.
    Voice(Voice, VoiceParam),
}

impl Param {
    /// The parameter at a host's `index`, if there is one: arithmetic,
    /// no lookup.
    #[must_use]
    pub fn from_index(index: ParamIndex) -> Option<Self> {
        let i = index.0 as usize;
        if i < HOST_VOICES_AT {
            return Some(Self::Global(HOST_GLOBALS[i]));
        }
        if i >= HOST_EXTRAS_AT {
            let (v, p) = *HOST_EXTRAS.get(i - HOST_EXTRAS_AT)?;
            return Some(Self::Voice(v, p));
        }
        let j = i - HOST_VOICES_AT;
        let (v, p) = (j / HOST_VOICE.len(), j % HOST_VOICE.len());
        Some(Self::Voice(*Voice::ALL.get(v)?, HOST_VOICE[p]))
    }

    /// Its index among the parameters; `None` for a kit's control, and
    /// for a voice's slot of a parameter only other voices have.
    #[must_use]
    pub const fn index(self) -> Option<ParamIndex> {
        match self {
            Self::Global(g) => match GLOBAL_HOST[g.position()] {
                Some(i) => Some(ParamIndex(i as u32)),
                None => None,
            },
            Self::Voice(v, p) => match VOICE_HOST[p.position()] {
                #[allow(clippy::cast_possible_truncation)]
                Some(i) => Some(ParamIndex(
                    (HOST_VOICES_AT + v.position() * HOST_VOICE.len() + i as usize) as u32,
                )),
                None => match EXTRA_HOST[v.position()][p.position()] {
                    #[allow(clippy::cast_possible_truncation)]
                    Some(i) => Some(ParamIndex((HOST_EXTRAS_AT + i as usize) as u32)),
                    None => None,
                },
            },
        }
    }

    /// Its slot among the controls: where the engine keeps its value.
    #[must_use]
    pub const fn slot(self) -> usize {
        match self {
            Self::Global(g) => g.position(),
            Self::Voice(v, p) => VOICES_AT + v.position() * VoiceParam::ALL.len() + p.position(),
        }
    }

    /// Whether a kit sets it.
    #[must_use]
    pub const fn is_kit(self) -> bool {
        match self {
            Self::Global(g) => g.is_kit(),
            Self::Voice(_, p) => p.is_kit(),
        }
    }
}

impl Voice {
    /// Whether it has `param`: every voice has every voice parameter
    /// but those only a few have (ADR 0004 §5).
    #[must_use]
    pub const fn has(self, param: VoiceParam) -> bool {
        !param.is_only() || EXTRA_HOST[self.position()][param.position()].is_some()
    }
}
";

/// Which controls are kits', and the arithmetic from parameters to
/// controls: for [`typed`].
fn host_tables(count: usize) -> String {
    let mut s = String::new();
    let host_globals: Vec<&str> = GLOBAL.iter().filter(|p| !p.kit).map(|p| p.key).collect();
    let host_voice: Vec<&str> = VOICE
        .iter()
        .filter(|p| !p.kit && p.only.is_empty())
        .map(|p| p.key)
        .collect();
    let extras = extras();
    let kit_of = |list: &[Param], name: &str| {
        let mut s = format!(
            "impl {name} {{\n    /// Whether a kit sets it (ADR 0002 §3): then it's no parameter.\n    #[must_use]\n    pub const fn is_kit(self) -> bool {{\n        matches!(self, "
        );
        let kits: Vec<String> = list
            .iter()
            .filter(|p| p.kit)
            .map(|p| format!("Self::{}", camel(p.key)))
            .collect();
        if kits.is_empty() {
            s.push_str("_ if false");
        } else {
            s.push_str(&kits.join(" | "));
        }
        s.push_str(")\n    }\n}\n\n");
        s
    };
    s.push_str(&kit_of(VOICE, "VoiceParam"));
    s.push_str(&kit_of(GLOBAL, "Global"));
    let host_pos = |list: &[Param]| {
        let mut n = 0u16;
        list.iter()
            .map(|p| {
                if p.kit || !p.only.is_empty() {
                    "None".to_owned()
                } else {
                    n += 1;
                    format!("Some({})", n - 1)
                }
            })
            .collect::<Vec<_>>()
            .join(", ")
    };
    let _ = writeln!(
        s,
        "/// How many controls in all: the engine's slots.\npub const COUNT: usize = {};\n\
         /// How many parameters: what hosts see.\npub const HOST_COUNT: usize = {};\n\
         /// Where the voices' controls start, by slot.\nconst VOICES_AT: usize = {};\n\
         /// Where the voices' parameters start, by index.\nconst HOST_VOICES_AT: usize = {};\n\
         /// Each global's place among the parameters, if it is one.\n\
         const GLOBAL_HOST: [Option<u16>; {}] = [{}];\n\
         /// Each voice control's place among a voice's parameters, if it is one.\n\
         const VOICE_HOST: [Option<u16>; {}] = [{}];\n\
         /// The globals that are parameters, in index order.\n\
         const HOST_GLOBALS: [Global; {}] = [{}];\n\
         /// The voice controls that are parameters, in index order.\n\
         const HOST_VOICE: [VoiceParam; {}] = [{}];\n",
        count,
        host_globals.len() + VOICES.len() * host_voice.len() + extras.len(),
        GLOBAL.len(),
        host_globals.len(),
        GLOBAL.len(),
        host_pos(GLOBAL),
        VOICE.len(),
        host_pos(VOICE),
        host_globals.len(),
        host_globals
            .iter()
            .map(|k| format!("Global::{}", camel(k)))
            .collect::<Vec<_>>()
            .join(", "),
        host_voice.len(),
        host_voice
            .iter()
            .map(|k| format!("VoiceParam::{}", camel(k)))
            .collect::<Vec<_>>()
            .join(", "),
    );
    s.push_str(&extra_tables(
        &extras,
        host_globals.len() + VOICES.len() * host_voice.len(),
    ));
    s
}

/// Each parameter only a few voices have, as (voice, parameter) keys in
/// index order: voice by voice.
fn extras() -> Vec<(&'static str, &'static str)> {
    VOICES
        .iter()
        .flat_map(|v| {
            VOICE
                .iter()
                .filter(move |p| !p.only.is_empty() && has(v, p))
                .map(move |p| (v.key, p.key))
        })
        .collect()
}

/// The parameters only a few voices have (ADR 0004 §5), indexed from
/// `at`: for [`host_tables`].
fn extra_tables(extras: &[(&str, &str)], at: usize) -> String {
    let only: Vec<String> = VOICE
        .iter()
        .filter(|p| !p.only.is_empty())
        .map(|p| format!("Self::{}", camel(p.key)))
        .collect();
    let rows: Vec<String> = VOICES
        .iter()
        .map(|v| {
            let row: Vec<String> = VOICE
                .iter()
                .map(|p| {
                    extras
                        .iter()
                        .position(|e| *e == (v.key, p.key))
                        .map_or_else(|| "None".to_owned(), |i| format!("Some({i})"))
                })
                .collect();
            format!("[{}]", row.join(", "))
        })
        .collect();
    format!(
        "impl VoiceParam {{\n    /// Whether only a few voices have it (ADR 0004 §5).\n    #[must_use]\n    \
         pub const fn is_only(self) -> bool {{\n        matches!(self, {})\n    }}\n}}\n\n\
         /// Where the parameters only a few voices have start, by index.\n\
         const HOST_EXTRAS_AT: usize = {at};\n\
         /// Those parameters, in index order.\n\
         const HOST_EXTRAS: [(Voice, VoiceParam); {}] = [{}];\n\
         /// Each voice's place among them for each voice control, if it has one.\n\
         const EXTRA_HOST: [[Option<u16>; {}]; {}] = [{}];\n",
        if only.is_empty() {
            "_ if false".to_owned()
        } else {
            only.join(" | ")
        },
        extras.len(),
        extras
            .iter()
            .map(|(v, p)| format!("(Voice::{}, VoiceParam::{})", camel(v), camel(p)))
            .collect::<Vec<_>>()
            .join(", "),
        VOICE.len(),
        VOICES.len(),
        rows.join(", "),
    )
}

/// The typed side, for `vxn3-params`' lib: `Voice`, `VoiceParam`,
/// `Global` and `Param`, with indices both ways.
///
/// # Errors
///
/// As [`rows`].
pub fn typed() -> Result<String, String> {
    let rows = rows()?;
    let mut s =
        String::from("// Generated by vxn3-params' build script from def.rs: don't edit.\n\n");
    let enumerate = |s: &mut String, name: &str, doc: &str, items: &[(&str, &str)]| {
        let _ = writeln!(
            s,
            "/// {doc}\n#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\n#[repr(u16)]\npub enum {name} {{"
        );
        for (key, what) in items {
            let _ = writeln!(s, "    /// {what}\n    {},", camel(key));
        }
        let _ = writeln!(s, "}}\n");
        let _ = writeln!(
            s,
            "impl {name} {{\n    /// Every one, in order.\n    pub const ALL: [Self; {}] = [{}];\n\n    /// Its position in [`Self::ALL`].\n    #[must_use]\n    pub const fn position(self) -> usize {{\n        self as usize\n    }}\n}}\n",
            items.len(),
            items
                .iter()
                .map(|(k, _)| format!("Self::{}", camel(k)))
                .collect::<Vec<_>>()
                .join(", ")
        );
    };
    let voices: Vec<(&str, &str)> = VOICES.iter().map(|v| (v.key, v.name)).collect();
    let voice_params: Vec<(&str, &str)> = VOICE.iter().map(|p| (p.key, p.name)).collect();
    let globals: Vec<(&str, &str)> = GLOBAL.iter().map(|p| (p.key, p.name)).collect();
    enumerate(&mut s, "Voice", "A drum voice (ADR 0001 §2).", &voices);
    enumerate(
        &mut s,
        "VoiceParam",
        "A parameter every voice has.",
        &voice_params,
    );
    enumerate(
        &mut s,
        "Global",
        "A parameter of the whole machine.",
        &globals,
    );
    s.push_str(&host_tables(rows.len()));
    s.push_str(PARAM_IMPL);
    let kits = kit_values()?;
    let array = |values: &[f32]| {
        values
            .iter()
            .map(|&x| lit(x))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let _ = writeln!(
        s,
        "\n/// Every control's starting value, by slot: the default kit's.\n\
         #[allow(clippy::unreadable_literal)]\n\
         pub const DEFAULTS: [f32; COUNT] = [{}];\n\n\
         /// Each kit's value for every control, by slot, in [`def::YEARS`]' order\n\
         /// (ADR 0002 §1); a parameter's is its default. A static: it's\n\
         /// large, and read only at run time.\n\
         #[allow(clippy::unreadable_literal)]\n\
         pub static KIT_VALUES: [[f32; COUNT]; {}] = [{}];",
        array(&kits[DEFAULT_KIT]),
        kits.len(),
        kits.iter()
            .map(|k| format!("[{}]", array(k)))
            .collect::<Vec<_>>()
            .join(", ")
    );
    Ok(s)
}

/// A kind's default as the plain value hosts and the engine see: a
/// stepped parameter's position, a toggle's 0 or 1.
#[must_use]
#[allow(clippy::cast_precision_loss)]
pub fn default_of(kind: Kind) -> f32 {
    match kind {
        Kind::Linear { default, .. } | Kind::Exp { default, .. } => default,
        Kind::Bipolar { .. } => 0.0,
        Kind::Stepped { default, .. } => default as f32,
        Kind::Toggle { default } => f32::from(u8::from(default)),
    }
}

/// An `f32` as a Rust literal.
fn lit(x: f32) -> String {
    let s = format!("{x:?}");
    if s.contains('.') || s.contains('e') {
        s
    } else {
        format!("{s}.0")
    }
}

/// One row as a `ParamSpec` expression.
fn spec(r: &Row) -> String {
    let name = format!("{:?}", r.name);
    let mut e = match r.kind {
        Kind::Linear { min, max, default } => {
            format!(
                "ParamSpec::new({name}, {}, {}, {})",
                lit(min),
                lit(max),
                lit(default)
            )
        }
        Kind::Bipolar { max } => {
            format!(
                "ParamSpec::new({name}, {}, {}, 0.0).bipolar()",
                lit(-max),
                lit(max)
            )
        }
        Kind::Exp {
            min,
            mid,
            max,
            default,
        } => format!(
            "ParamSpec::new({name}, {}, {}, {}).taper(Taper::Exp {{ mid: {} }})",
            lit(min),
            lit(max),
            lit(default),
            lit(mid)
        ),
        Kind::Stepped { labels, default } => {
            format!("ParamSpec::stepped({name}, &{labels:?}, {default})")
        }
        Kind::Toggle { default } => format!("ParamSpec::toggle({name}, {default})"),
    };
    let _ = write!(e, ".id({})", r.id);
    if !r.param.unit.is_empty() {
        let _ = write!(e, ".unit({:?})", r.param.unit);
    }
    if matches!(
        r.kind,
        Kind::Linear { .. } | Kind::Bipolar { .. } | Kind::Exp { .. }
    ) {
        let _ = write!(e, ".decimals({})", r.param.decimals);
    }
    if !r.param.automatable {
        e.push_str(".patch_state()");
    }
    e
}

/// The editor's side, for `vxn3`: `PARAMS`, in index order.
///
/// # Errors
///
/// As [`rows`].
pub fn table() -> Result<String, String> {
    let rows = rows()?;
    let mut s = String::from(
        "// Generated by vxn3's build script from vxn3-params' def.rs: don't edit.\n\n",
    );
    let _ = writeln!(
        s,
        "/// The parameter table: index `i` is `ParamIndex(i)`, as\n/// [`vxn3_params::Param::index`] gives it.\npub static PARAMS: [ParamSpec; {}] = [",
        rows.iter().filter(|r| !r.param.kit && r.issued).count()
    );
    // Every voice's, then those a few voices have, voice by voice.
    let every = rows
        .iter()
        .filter(|r| !r.param.kit && r.param.only.is_empty());
    let few = rows.iter().filter(|r| !r.param.only.is_empty() && r.issued);
    for r in every.chain(few) {
        let _ = writeln!(s, "    {},", spec(r));
    }
    s.push_str("];\n");
    Ok(s)
}

/// A value as `PARAMETERS.md` shows it.
fn shown(x: f32, unit: &str) -> String {
    let n = if x.fract() == 0.0 {
        format!("{x:.0}")
    } else {
        format!("{x}")
    };
    if unit.is_empty() {
        n
    } else if unit.starts_with([':', '×']) {
        format!("{n}{unit}")
    } else {
        format!("{n} {unit}")
    }
}

/// A kind's range and default, for `PARAMETERS.md`.
fn describe(kind: Kind, unit: &str) -> (String, String) {
    match kind {
        Kind::Linear { min, max, default } => (
            format!("{} .. {}", shown(min, unit), shown(max, unit)),
            shown(default, unit),
        ),
        Kind::Bipolar { max } => (
            format!("{} .. {}, bipolar", shown(-max, unit), shown(max, unit)),
            shown(0.0, unit),
        ),
        Kind::Exp {
            min,
            mid,
            max,
            default,
        } => (
            format!(
                "{} .. {}, exp (mid {})",
                shown(min, unit),
                shown(max, unit),
                shown(mid, unit)
            ),
            shown(default, unit),
        ),
        Kind::Stepped { labels, default } => (labels.join(" / "), labels[default].to_owned()),
        Kind::Toggle { default } => (
            "Off / On".to_owned(),
            if default { "On" } else { "Off" }.to_owned(),
        ),
    }
}

/// `PARAMETERS.md`: the globals, then the voice parameters with every
/// voice's defaults.
///
/// # Errors
///
/// As [`rows`].
pub fn markdown() -> Result<String, String> {
    let rows = rows()?;
    let mut s = String::from(
        "# vxn-3's parameters\n\nGenerated from `crates/vxn3-params/src/def.rs` by its tests \
         (`VXN3_BLESS=1 cargo test -p vxn3-params` rewrites it). Ids are what hosts and \
         presets store, and never change.\n\n## Globals\n\n| id | name | range | default |\n|---:|---|---|---|\n",
    );
    for r in rows.iter().take(GLOBAL.len()).filter(|r| !r.param.kit) {
        let (range, default) = describe(r.kind, r.param.unit);
        let auto = if r.param.automatable {
            ""
        } else {
            " (patch state)"
        };
        let _ = writeln!(s, "| {} | {}{auto} | {range} | {default} |", r.id, r.name);
    }
    s.push_str(
        "\n## Every voice's\n\nA voice's parameter's id is the voice's base plus the offset; its \
         name is the voice's name and the parameter's (\"Snare Body Tune\").\n\n| voice | base |\n|---|---:|\n",
    );
    for v in VOICES {
        let _ = writeln!(s, "| {} | {} |", v.name, v.base);
    }
    s.push_str("\n| offset | name | range | default |\n|---:|---|---|---|\n");
    for p in VOICE.iter().filter(|p| !p.kit && p.only.is_empty()) {
        let (range, default) = describe(p.kind, p.unit);
        let auto = if p.automatable { "" } else { " (patch state)" };
        let _ = writeln!(s, "| {} | {}{auto} | {range} | {default} |", p.id, p.name);
    }
    s.push_str(
        "\n## A few voices'\n\nAs above, on the voices named only.\n\n\
         | offset | name | voices | range | default |\n|---:|---|---|---|---|\n",
    );
    for p in VOICE.iter().filter(|p| !p.only.is_empty()) {
        let (range, default) = describe(p.kind, p.unit);
        let auto = if p.automatable { "" } else { " (patch state)" };
        let names: Vec<&str> = VOICES
            .iter()
            .filter(|v| has(v, p))
            .map(|v| v.name)
            .collect();
        let _ = writeln!(
            s,
            "| {} | {}{auto} | {} | {range} | {default} |",
            p.id,
            p.name,
            names.join(", ")
        );
    }
    s.push_str(
        "\n## Set by the kits\n\nNot parameters (ADR 0002 §3): a voice's Kit sets its own, the \
         machine's Kit the globals. Their ids are reserved, never reissued.\n\n\
         | id or offset | name | range | default |\n|---:|---|---|---|\n",
    );
    for p in GLOBAL.iter().chain(VOICE).filter(|p| p.kit) {
        let (range, default) = describe(p.kind, p.unit);
        let _ = writeln!(s, "| {} | {} | {range} | {default} |", p.id, p.name);
    }
    s.push_str("\n## The kits\n\nWhat each sets, over the voices' own defaults below.\n\n");
    for kit in KITS {
        let _ = writeln!(s, "- **{}**: {}.", kit.year, kit_settings(kit).join(", "));
    }
    s.push_str(
        "\n## Voices' own defaults\n\nWhere a voice's default differs from the table above.\n\n",
    );
    for v in VOICES {
        let _ = writeln!(s, "- **{}**: {}.", v.name, own_defaults(v)?.join(", "));
    }
    Ok(s)
}

/// What a kit sets, each as "Name value", a voice's own prefixed with
/// the voice's key.
fn kit_settings(kit: &crate::def::Kit) -> Vec<String> {
    let show = |list: &[Param], key: &str, value: f32| {
        list.iter().find(|p| p.key == key).map_or_else(
            || format!("{key} {value}"),
            |p| {
                let (_, shown) = describe(with_value(p.kind, value), p.unit);
                format!("{} {shown}", p.name)
            },
        )
    };
    let mut line: Vec<String> = kit.all.iter().map(|(k, x)| show(VOICE, k, *x)).collect();
    for (voice, list) in kit.voices {
        for (k, x) in *list {
            line.push(format!("{voice}: {}", show(VOICE, k, *x)));
        }
    }
    line.extend(kit.globals.iter().map(|(k, x)| show(GLOBAL, k, *x)));
    line
}

/// A voice's defaults that differ from [`VOICE`]'s, each as "Name value".
fn own_defaults(v: &Voice) -> Result<Vec<String>, String> {
    let rows = voice_rows(v)?;
    let mut line = Vec::new();
    for (key, _) in v.defaults {
        let r = rows
            .iter()
            .find(|r| r.param.key == *key)
            .ok_or_else(|| format!("{}: no parameter `{key}`", v.key))?;
        let (_, default) = describe(r.kind, r.param.unit);
        line.push(format!("{} {default}", r.param.name));
    }
    Ok(line)
}

/// A Typst string literal.
fn typst_str(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

/// A Typst array of strings.
fn typst_strs(items: &[String]) -> String {
    let quoted: Vec<String> = items.iter().map(|x| typst_str(x)).collect();
    format!("({},)", quoted.join(", ")).replace("(,)", "()")
}

/// The manual's reference (`manual/generated/parameters.typ`): the
/// tables of `PARAMETERS.md` as Typst data, which the manual lays out.
/// Every host parameter is in `globals`, `every` or `few`.
///
/// # Errors
///
/// As [`rows`].
pub fn typst() -> Result<String, String> {
    let rows = rows()?;
    let mut s = String::from(
        "// Generated from crates/vxn3-params/src/def.rs by vxn3-params' tests\n\
         // (`VXN3_BLESS=1 cargo test -p vxn3-params` rewrites it): don't edit.\n\n",
    );
    let param = |s: &mut String, id: u32, p: &Param, kind: Kind, extra: &str| {
        let (range, default) = describe(kind, p.unit);
        let _ = writeln!(
            s,
            "  (id: {id}, name: {}, {extra}range: {}, default: {}, automatable: {}),",
            typst_str(p.name),
            typst_str(&range),
            typst_str(&default),
            p.automatable
        );
    };
    s.push_str("#let globals = (\n");
    for r in rows.iter().take(GLOBAL.len()).filter(|r| !r.param.kit) {
        param(&mut s, r.id, &r.param, r.kind, "");
    }
    s.push_str(")\n\n#let voices = (\n");
    for v in VOICES {
        let _ = writeln!(s, "  (name: {}, base: {}),", typst_str(v.name), v.base);
    }
    s.push_str(")\n\n#let every = (\n");
    for p in VOICE.iter().filter(|p| !p.kit && p.only.is_empty()) {
        param(&mut s, p.id, p, p.kind, "");
    }
    s.push_str(")\n\n#let few = (\n");
    for p in VOICE.iter().filter(|p| !p.only.is_empty()) {
        let names: Vec<&str> = VOICES
            .iter()
            .filter(|v| has(v, p))
            .map(|v| v.name)
            .collect();
        let extra = format!("voices: {}, ", typst_str(&names.join(", ")));
        param(&mut s, p.id, p, p.kind, &extra);
    }
    s.push_str(")\n\n#let kits = (\n");
    for kit in KITS {
        let dict = |list: &[Param], set: &[(&str, f32)]| {
            let pairs: Vec<String> = set
                .iter()
                .filter_map(|(k, x)| {
                    let p = list.iter().find(|p| p.key == *k)?;
                    let (_, shown) = describe(with_value(p.kind, *x), p.unit);
                    Some(format!("{}: {}", typst_str(p.name), typst_str(&shown)))
                })
                .collect();
            if pairs.is_empty() {
                "(:)".to_owned()
            } else {
                format!("({})", pairs.join(", "))
            }
        };
        // Every kit control's value on every voice: the kit's, or the
        // control's default.
        let resolved: Vec<(&str, f32)> = VOICE
            .iter()
            .filter(|p| p.kit)
            .map(|p| {
                let x = kit
                    .all
                    .iter()
                    .find(|(k, _)| *k == p.key)
                    .map_or(default_of(p.kind), |(_, x)| *x);
                (p.key, x)
            })
            .collect();
        let _ = writeln!(
            s,
            "  (year: {}, every: {}, machine: {}),",
            typst_str(kit.year),
            dict(VOICE, &resolved),
            dict(GLOBAL, kit.globals)
        );
    }
    s.push_str(")\n\n#let own-defaults = (\n");
    for v in VOICES {
        let _ = writeln!(
            s,
            "  (voice: {}, sets: {}),",
            typst_str(v.name),
            typst_strs(&own_defaults(v)?)
        );
    }
    s.push_str(")\n");
    Ok(s)
}

/// Checks the ledger (`id key` per line, every id ever issued) against
/// the table, and returns the ledger with any new ids appended.
///
/// # Errors
///
/// An id the ledger gives to another key: ids are never reused, even
/// after their parameter is deleted.
pub fn ledger(text: &str) -> Result<String, String> {
    let mut known: BTreeMap<u32, String> = BTreeMap::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (id, key) = line
            .split_once(' ')
            .and_then(|(i, k)| Some((i.parse::<u32>().ok()?, k.trim().to_owned())))
            .ok_or_else(|| format!("ids.ledger line {}: `{line}` isn't `id key`", n + 1))?;
        known.insert(id, key);
    }
    let mut errors = Vec::new();
    for r in rows()?.into_iter().filter(|r| r.issued) {
        match known.get(&r.id) {
            Some(k) if *k != r.key => errors.push(format!(
                "id {} was issued to `{k}` and is now `{}`'s. Hosts and presets saved with it \
                 would open the wrong parameter: ids are never reused. Give `{}` a new id; to \
                 rename `{k}` itself, rename its key in ids.ledger too",
                r.id, r.key, r.key
            )),
            Some(_) => {}
            None => {
                known.insert(r.id, r.key);
            }
        }
    }
    if !errors.is_empty() {
        return Err(errors.join("\n"));
    }
    let mut out = String::from(
        "# Every parameter id ever issued, with its key. Never delete or change a line:\n\
         # a retired id stays here so it is never given to another parameter.\n",
    );
    for (id, key) in known {
        let _ = writeln!(out, "{id} {key}");
    }
    Ok(out)
}
