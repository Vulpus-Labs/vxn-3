//! From the declaration ([`crate::def`]) to code and documents: the
//! typed enums the engine matches on, the editor's `ParamSpec` table,
//! `PARAMETERS.md`, and the id ledger's check. Plain `std`, so build
//! scripts include this file as it is.
//!
//! Index layout: the globals first, in [`GLOBAL`]'s order; then each voice
//! in [`VOICES`]' order, its parameters in [`VOICE`]'s. Ids, not indices,
//! are what hosts store, so the layout may change; ids may not.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;

use crate::def::{GLOBAL, Kind, Param, VOICE, VOICES, Voice};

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
        if !VOICE.iter().any(|p| p.key == *key) {
            return Err(format!(
                "voice `{}` overrides the default of `{key}`, which no voice parameter is called; \
                 fix the key in its `defaults` (def.rs)",
                v.key
            ));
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
                name: format!("{} {}", v.name, p.name),
                kind,
                param: *p,
            })
        })
        .collect()
}

/// Every row, in index order, after checking the declaration: keys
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
    let mut rows: Vec<Row> = GLOBAL
        .iter()
        .map(|p| Row {
            id: p.id,
            key: p.key.to_owned(),
            name: p.name.to_owned(),
            kind: p.kind,
            param: *p,
        })
        .collect();
    for v in VOICES {
        rows.extend(voice_rows(v)?);
    }
    let mut by_id: HashMap<u32, &str> = HashMap::new();
    for r in &rows {
        if let Some(other) = by_id.insert(r.id, &r.key) {
            return Err(format!(
                "`{other}` and `{}` both have id {}; give one another id (def.rs)",
                r.key, r.id
            ));
        }
    }
    Ok(rows)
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
    let _ = writeln!(
        s,
        "/// How many parameters in all.\npub const COUNT: usize = {};\n\
         /// Where the voices' parameters start.\nconst VOICES_AT: usize = {};\n",
        rows.len(),
        GLOBAL.len()
    );
    s.push_str(
        "/// A parameter, typed: what the engine matches on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Param {
    /// One of the machine's.
    Global(Global),
    /// One of a voice's.
    Voice(Voice, VoiceParam),
}

impl Param {
    /// The parameter at `index`, if there is one: arithmetic, no table.
    #[must_use]
    pub fn from_index(index: ParamIndex) -> Option<Self> {
        let i = index.0 as usize;
        if i < VOICES_AT {
            return Some(Self::Global(Global::ALL[i]));
        }
        let j = i - VOICES_AT;
        let (v, p) = (j / VoiceParam::ALL.len(), j % VoiceParam::ALL.len());
        Some(Self::Voice(*Voice::ALL.get(v)?, VoiceParam::ALL[p]))
    }

    /// Its index in the table.
    #[must_use]
    #[allow(clippy::cast_possible_truncation)]
    pub const fn index(self) -> ParamIndex {
        ParamIndex(match self {
            Self::Global(g) => g.position(),
            Self::Voice(v, p) => VOICES_AT + v.position() * VoiceParam::ALL.len() + p.position(),
        } as u32)
    }
}
",
    );
    let _ = writeln!(
        s,
        "\n/// Every parameter's default, by index: what the engine starts from.\n\
         #[allow(clippy::unreadable_literal)]\n\
         pub const DEFAULTS: [f32; COUNT] = [{}];",
        rows.iter()
            .map(|r| lit(default_of(r.kind)))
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
        rows.len()
    );
    for r in &rows {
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
    for r in rows.iter().take(GLOBAL.len()) {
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
    for p in VOICE {
        let (range, default) = describe(p.kind, p.unit);
        let auto = if p.automatable { "" } else { " (patch state)" };
        let _ = writeln!(s, "| {} | {}{auto} | {range} | {default} |", p.id, p.name);
    }
    s.push_str(
        "\n## Voices' own defaults\n\nWhere a voice's default differs from the table above.\n\n",
    );
    for v in VOICES {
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
        let _ = writeln!(s, "- **{}**: {}.", v.name, line.join(", "));
    }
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
    for r in rows()? {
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
