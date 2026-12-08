//! vxn-3's faceplate layout (ADR 0001 §9, ticket 0026), generated from
//! the parameters' declaration: the SVG, and what each control is bound
//! to. `build.rs` includes this file to render the faceplate and write
//! the bindings; `tests/faceplate.rs` includes it to check that the
//! committed `vxn3.svg` is its output (`VXN3_BLESS=1 cargo test -p vxn3`
//! rewrites it) and to render reviewing previews.
//!
//! One page group, `view`: page 0 the mixer, pages 1–14 the voices. The
//! reverb, return and bus sit fixed at the right; master in the header. Each control's kind follows its parameter's: knobs for ranges,
//! toggles for toggles, selectors for up to four positions, drop-downs
//! beyond.

// Layout: arithmetic on small counts and coordinates, and long listings.
#![allow(
    clippy::cast_precision_loss,
    clippy::too_many_arguments,
    clippy::too_many_lines
)]

use std::fmt::Write as _;
use vxn3_params::codegen::camel;
use vxn3_params::def::{self, Body, Kind, Voice};

const W: f32 = 1120.0;
const H: f32 = 640.0;
/// The page region.
const PX: f32 = 16.0;
const PY: f32 = 72.0;
const PW: f32 = 784.0;
const PH: f32 = 552.0;
/// The fixed column at the right.
const RX: f32 = 816.0;
const RW: f32 = 288.0;

const FONT: &str = "font-family=\"'Jost*'\" font-weight=\"500\"";
const INK: &str = "#e9e6df";
const LABEL: &str = "#a9a69e";
const PANEL: &str = "#26282d";
const EDGE: &str = "#3b3e45";
const WELL: &str = "#17181b";

const BODY: &str = "#e0a24a";
const NOISE: &str = "#7fb7c9";
const PCM: &str = "#c98fae";
const DAC: &str = "#9bc27a";
const CHAIN: &str = "#cfc9bd";
const VOICE: &str = "#e9e6df";
const REVERB: &str = "#8fa3d9";
const BUS: &str = "#d98f6a";

/// What a control is drawn as.
#[derive(Clone, Copy)]
enum Ctl {
    Knob,
    Toggle,
    Selector,
    Dropdown,
}

fn ctl_of(kind: Kind) -> Ctl {
    match kind {
        Kind::Toggle { .. } => Ctl::Toggle,
        Kind::Stepped { labels, .. } if labels.len() <= 4 => Ctl::Selector,
        Kind::Stepped { .. } => Ctl::Dropdown,
        _ => Ctl::Knob,
    }
}

fn voice_param(key: &str) -> &'static def::Param {
    def::VOICE
        .iter()
        .find(|p| p.key == key)
        .unwrap_or_else(|| panic!("no voice parameter `{key}` in vxn3-params' def.rs"))
}

fn global_param(key: &str) -> &'static def::Param {
    def::GLOBAL
        .iter()
        .find(|p| p.key == key)
        .unwrap_or_else(|| panic!("no global parameter `{key}` in vxn3-params' def.rs"))
}

/// A short legend for a stepped parameter's position.
fn abbrev(label: &str) -> String {
    match label {
        "Degrade, then envelope" => "POST".into(),
        "Envelope, then degrade" => "PRE".into(),
        "Band-pass" => "BP".into(),
        "High-pass" => "HP".into(),
        "Linear" => "LIN".into(),
        "µ-law" => "µ".into(),
        "Sine" => "SIN".into(),
        "Triangle" => "TRI".into(),
        "Non-linear" => "NL".into(),
        "Plate" => "PLT".into(),
        "Rising" => "RISE".into(),
        "None" => "–".into(),
        "2-pole" => "2".into(),
        "4-pole" => "4".into(),
        "6-pole" => "6".into(),
        "Clock" => "CLK".into(),
        "Resample" => "SMP".into(),
        other => other.to_uppercase(),
    }
}

/// The faceplate as it is drawn: art outside pages, art per page, and the
/// controls layer's markers outside and inside pages.
pub struct Plate {
    art: String,
    page_art: Vec<String>,
    controls: String,
    page_controls: Vec<String>,
    page: Option<usize>,
    /// Each control's name and its binding, a Rust expression.
    pub bindings: Vec<(String, String)>,
    /// Each meter control's name and its source, a Rust expression.
    pub meters: Vec<(String, String)>,
    /// Controls drawn by a widget of vxn-3's own: the name and the
    /// widget, a Rust expression in `control`, its id.
    pub widgets: Vec<(String, String)>,
}

impl Plate {
    fn new(pages: usize) -> Self {
        Self {
            art: String::new(),
            page_art: vec![String::new(); pages],
            controls: String::new(),
            page_controls: vec![String::new(); pages],
            page: None,
            bindings: Vec::new(),
            meters: Vec::new(),
            widgets: Vec::new(),
        }
    }

    fn art(&mut self) -> &mut String {
        match self.page {
            Some(p) => &mut self.page_art[p],
            None => &mut self.art,
        }
    }

    fn bind(&mut self, name: &str, binding: String) {
        self.bindings.push((name.to_owned(), binding));
    }

    fn marker(&mut self, shape: &str) {
        let out = match self.page {
            Some(p) => &mut self.page_controls[p],
            None => &mut self.controls,
        };
        out.push_str("    ");
        out.push_str(shape);
        out.push('\n');
    }

    fn text(&mut self, x: f32, y: f32, size: f32, fill: &str, anchor: &str, spacing: f32, s: &str) {
        let _ = writeln!(
            self.art(),
            "  <text x=\"{x}\" y=\"{y}\" font-size=\"{size}\" fill=\"{fill}\" text-anchor=\"{anchor}\" letter-spacing=\"{spacing}\" {FONT}>{s}</text>"
        );
    }

    /// A section: a panel with its title and an accent rule.
    fn section(&mut self, x: f32, y: f32, w: f32, h: f32, title: &str, accent: &str) {
        let _ = writeln!(
            self.art(),
            "  <rect x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\" rx=\"5\" fill=\"{PANEL}\" stroke=\"{EDGE}\"/>\n  <rect x=\"{}\" y=\"{}\" width=\"18\" height=\"2\" fill=\"{accent}\"/>",
            x + 10.0,
            y + 19.0
        );
        self.text(x + 34.0, y + 21.0, 10.0, accent, "start", 2.0, title);
    }

    /// One control in a cell `w` wide whose top is `y`, centred on `cx`.
    fn control(&mut self, it: &Item, cx: f32, y: f32, knob: f32) {
        let (name, kind, label) = (it.name.as_str(), it.kind, it.label);
        match it.ctl {
            Ctl::Knob => {
                let r = knob / 2.0;
                let cy = y + r + 6.0;
                let _ = writeln!(
                    self.art(),
                    "  <circle cx=\"{cx}\" cy=\"{cy}\" r=\"{}\" fill=\"{WELL}\" stroke=\"{EDGE}\"/>",
                    r + 4.0
                );
                self.marker(&format!(
                    "<circle id=\"knob.{name}\" cx=\"{cx}\" cy=\"{cy}\" r=\"{r}\" fill=\"#ff00ff\"/>"
                ));
                self.bind(name, it.binding("ParamKnob"));
                self.text(cx, cy + r + 15.0, 8.0, LABEL, "middle", 1.0, label);
            }
            Ctl::Toggle => {
                let (w, h) = (26.0, 14.0);
                let ty = y + 16.0;
                self.well(cx - w / 2.0, ty, w, h);
                self.marker(&format!(
                    "<rect id=\"toggle.{name}\" x=\"{}\" y=\"{ty}\" width=\"{w}\" height=\"{h}\" fill=\"#ff00ff\"/>",
                    cx - w / 2.0
                ));
                self.bind(name, it.binding("ParamToggle"));
                self.text(cx, ty + h + 15.0, 8.0, LABEL, "middle", 1.0, label);
            }
            Ctl::Selector => {
                let Kind::Stepped { labels, .. } = kind else {
                    unreachable!()
                };
                let legends: Vec<String> = labels.iter().map(|l| abbrev(l)).collect();
                let longest = legends.iter().map(|l| l.chars().count()).max().unwrap_or(1);
                let step = (4.6 * longest as f32 + 4.0).max(11.0);
                let w = step * labels.len() as f32;
                let h = 12.0;
                let ty = y + 18.0;
                self.well(cx - w / 2.0, ty, w, h);
                for (i, l) in legends.iter().enumerate() {
                    let lx = cx - w / 2.0 + step / 2.0 + step * i as f32;
                    self.text(lx, ty - 4.0, 6.5, LABEL, "middle", 0.0, l);
                }
                self.marker(&format!(
                    "<rect id=\"selector.{name}\" x=\"{}\" y=\"{ty}\" width=\"{w}\" height=\"{h}\" fill=\"#ff00ff\"/>",
                    cx - w / 2.0
                ));
                self.bind(name, it.binding("ParamSelector"));
                self.text(cx, ty + h + 15.0, 8.0, LABEL, "middle", 1.0, label);
            }
            Ctl::Dropdown => {
                let (w, h) = (it.width, 16.0);
                let ty = y + 15.0;
                self.well(cx - w / 2.0, ty, w, h);
                self.marker(&format!(
                    "<rect id=\"dropdown.{name}\" x=\"{}\" y=\"{ty}\" width=\"{w}\" height=\"{h}\" fill=\"#ff00ff\"/>",
                    cx - w / 2.0
                ));
                self.bind(name, it.binding("ParamDropDown"));
                self.text(cx, ty + h + 15.0, 8.0, LABEL, "middle", 1.0, label);
            }
        }
    }

    /// A meter: its well, its marker, and its label under it.
    /// `source`: a `MeterSource`, as a Rust expression.
    fn meter(&mut self, name: &str, source: &str, x: f32, y: f32, w: f32, h: f32, label: &str) {
        self.well(x, y, w, h);
        self.marker(&format!(
            "<rect id=\"meter.{name}\" x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\" fill=\"#ff00ff\"/>"
        ));
        self.bind(name, "Box::new(Unbound)".to_owned());
        self.meters.push((name.to_owned(), source.to_owned()));
        if !label.is_empty() {
            self.text(x + w / 2.0, y + h + 13.0, 7.0, LABEL, "middle", 1.0, label);
        }
    }

    /// A push button centred on `cx`, its top at `y`, bound to `binding`.
    fn button(&mut self, name: &str, binding: String, cx: f32, y: f32, label: &str) {
        let (w, h) = (34.0, 14.0);
        self.well(cx - w / 2.0, y, w, h);
        self.marker(&format!(
            "<rect id=\"button.{name}\" x=\"{}\" y=\"{y}\" width=\"{w}\" height=\"{h}\" fill=\"#ff00ff\"/>",
            cx - w / 2.0
        ));
        self.bind(name, binding);
        self.text(cx, y + h + 13.0, 7.0, LABEL, "middle", 1.0, label);
    }

    fn well(&mut self, x: f32, y: f32, w: f32, h: f32) {
        let _ = writeln!(
            self.art(),
            "  <rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"3\" fill=\"{WELL}\" stroke=\"{EDGE}\"/>",
            x - 2.0,
            y - 2.0,
            w + 4.0,
            h + 4.0
        );
    }

    /// A grid of controls from `x`, `y`: `cols` across, cells `cw` × `ch`.
    fn grid(&mut self, items: &[Item], x: f32, y: f32, cols: usize, cw: f32, ch: f32, knob: f32) {
        for (i, it) in items.iter().enumerate() {
            let cx = x + cw * (i % cols) as f32 + cw / 2.0;
            let cy = y + ch * (i / cols) as f32;
            self.control(it, cx, cy, knob);
        }
    }

    /// The faceplate's SVG.
    pub fn svg(&self) -> String {
        let mut s = String::new();
        let _ = writeln!(
            s,
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{W}\" height=\"{H}\" viewBox=\"0 0 {W} {H}\">"
        );
        s.push_str(
            "  <!-- vxn-3's faceplate (ticket 0026), generated by crates/vxn3/layout.rs from\n       vxn3-params' declaration: edit the layout, then VXN3_BLESS=1 cargo test -p vxn3. -->\n",
        );
        s.push_str(&self.art);
        for (i, a) in self.page_art.iter().enumerate() {
            let _ = writeln!(s, "<g id=\"page.view.{i}\">\n{a}</g>");
        }
        s.push_str("<g id=\"controls\">\n");
        s.push_str(&self.controls);
        for (i, c) in self.page_controls.iter().enumerate() {
            let _ = writeln!(s, "  <g data-page=\"view.{i}\">\n{c}  </g>");
        }
        s.push_str("</g>\n</svg>\n");
        s
    }

    /// For review: the markers drawn in place, each page's with its art,
    /// so a page's PNG shows where every control sits.
    pub fn preview_svg(&self, page: usize) -> String {
        let show = |c: &str| {
            c.replace(
                "fill=\"#ff00ff\"",
                "fill=\"#8d8a83\" fill-opacity=\"0.45\" stroke=\"#c9c4b9\"",
            )
        };
        let mut s = String::new();
        let _ = writeln!(
            s,
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{W}\" height=\"{H}\" viewBox=\"0 0 {W} {H}\">"
        );
        s.push_str(&self.art);
        s.push_str(&show(&self.controls));
        s.push_str(&self.page_art[page]);
        s.push_str(&show(&self.page_controls[page]));
        s.push_str("<g id=\"controls\"><rect id=\"knob.none\" x=\"0\" y=\"0\" width=\"1\" height=\"1\"/></g>\n</svg>\n");
        s
    }
}

/// A control to lay out.
struct Item {
    name: String,
    kind: Kind,
    ctl: Ctl,
    label: &'static str,
    /// Its parameter's index, as a Rust expression.
    param: String,
    /// A drop-down's width.
    width: f32,
    /// A binding other than its kind's, as a Rust expression.
    custom: Option<String>,
}

impl Item {
    /// Its binding: `ty::new(param)`, unless it has its own.
    fn binding(&self, ty: &str) -> String {
        self.custom
            .clone()
            .unwrap_or_else(|| format!("Box::new({ty}::new({}))", self.param))
    }

    /// Drawn as a drop-down whatever its kind (where a selector won't fit).
    fn dropdown(mut self) -> Self {
        self.ctl = Ctl::Dropdown;
        self
    }

    /// A drop-down this wide, for longer labels.
    fn wide(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
}

/// A voice parameter's index, as a Rust expression.
fn voice_index(voice: &Voice, key: &str) -> String {
    voice_param(key);
    format!(
        "Param::Voice(Voice::{}, VoiceParam::{}).index()",
        camel(voice.key),
        camel(key)
    )
}

/// A global's index, as a Rust expression.
fn global_index(key: &str) -> String {
    global_param(key);
    format!("Param::Global(Global::{}).index()", camel(key))
}

fn v(voice: &Voice, prefix: &str, key: &str, label: &'static str) -> Item {
    let kind = voice_param(key).kind;
    Item {
        name: format!("{prefix}{}_{key}", voice.key),
        kind,
        ctl: ctl_of(kind),
        label,
        param: voice_index(voice, key),
        width: 44.0,
        custom: None,
    }
}

fn g(key: &str, label: &'static str) -> Item {
    let kind = global_param(key).kind;
    Item {
        name: key.to_owned(),
        kind,
        ctl: ctl_of(kind),
        label,
        param: global_index(key),
        width: 44.0,
        custom: None,
    }
}

/// Mixer strips' and tabs' names for each voice.
fn short(voice: &Voice) -> (&'static str, &'static str) {
    match voice.key {
        "kick" => ("KICK", "BD"),
        "snare" => ("SNARE", "SD"),
        "rim" => ("RIM", "RS"),
        "clap" => ("CLAP", "CP"),
        "low_tom" => ("LO TOM", "LT"),
        "mid_tom" => ("MID TOM", "MT"),
        "high_tom" => ("HI TOM", "HT"),
        "closed_hat" => ("CL HAT", "CH"),
        "open_hat" => ("OP HAT", "OH"),
        "crash" => ("CRASH", "CY"),
        "ride" => ("RIDE", "RD"),
        "cowbell" => ("C.BELL", "CB"),
        "claves" => ("CLAVES", "CL"),
        "tambourine" => ("TAMB", "TB"),
        other => {
            panic!("voice `{other}` has no short name: add it to short() in crates/vxn3/layout.rs")
        }
    }
}

fn header(p: &mut Plate) {
    let _ = writeln!(
        p.art(),
        "  <defs>\n    <linearGradient id=\"plate\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\">\n      <stop offset=\"0\" stop-color=\"#34363c\"/>\n      <stop offset=\"1\" stop-color=\"#1f2024\"/>\n    </linearGradient>\n  </defs>\n  <rect width=\"{W}\" height=\"{H}\" fill=\"#111214\"/>\n  <rect x=\"4\" y=\"4\" width=\"{}\" height=\"{}\" rx=\"7\" fill=\"url(#plate)\" stroke=\"#4a4c53\"/>",
        W - 8.0,
        H - 8.0
    );
    p.text(24.0, 40.0, 24.0, INK, "start", 6.0, "VXN-3");
    p.text(24.0, 56.0, 8.0, LABEL, "start", 2.5, "DRUM MACHINE");

    // The view's tabs: the mixer, then each voice (the pads).
    // The tab widget is opaque, so each legend sits above its button.
    let (tab_y, tab_h) = (32.0, 20.0);
    let mut x = 172.0;
    let tab = |p: &mut Plate, n: usize, x: f32, w: f32, legend: &str, binding: String| {
        p.well(x, tab_y, w, tab_h);
        p.text(x + w / 2.0, tab_y - 8.0, 9.0, INK, "middle", 1.0, legend);
        p.marker(&format!(
            "<rect id=\"tab.view.{n}\" x=\"{x}\" y=\"{tab_y}\" width=\"{w}\" height=\"{tab_h}\" fill=\"#ff00ff\"/>"
        ));
        p.bind(&format!("view_{n}"), binding);
    };
    tab(
        p,
        0,
        x,
        62.0,
        "MIXER",
        "Box::new(TabButton::new())".to_owned(),
    );
    x += 62.0 + 14.0;
    for (i, voice) in def::VOICES.iter().enumerate() {
        // A voice's tab is its audition pad.
        let voice_name = camel(voice.key);
        let pad = format!("Box::new(Pad::new(Voice::{voice_name}))");
        tab(p, i + 1, x, 34.0, short(voice).1, pad);
        // Its lamp flashes on each hit.
        p.widgets.push((
            format!("view_{}", i + 1),
            format!("Box::new(PadLamp::new(Voice::{voice_name}))"),
        ));
        x += 38.0;
    }

    // Presets, between the tabs and master: the name (‹ › step, a click
    // browses), then save, save as and init.
    let (px, pw) = (x + 18.0, 176.0);
    p.well(px, 12.0, pw, 18.0);
    p.marker(&format!(
        "<rect id=\"preset.program\" x=\"{px}\" y=\"12\" width=\"{pw}\" height=\"18\" fill=\"#ff00ff\"/>"
    ));
    p.bind("program", "Box::new(PresetButton::new())".to_owned());
    let actions = [
        ("save", "SAVE", "PresetCommand::save()"),
        ("save_as", "SAVE AS", "PresetCommand::save_as()"),
        ("init", "INIT", "PresetCommand::init()"),
    ];
    let aw = (pw - 8.0 * (actions.len() - 1) as f32) / actions.len() as f32;
    for (n, (name, legend, binding)) in actions.into_iter().enumerate() {
        let ax = px + n as f32 * (aw + 8.0);
        p.well(ax, 38.0, aw, 14.0);
        p.text(ax + aw / 2.0, 48.0, 7.0, LABEL, "middle", 1.0, legend);
        p.marker(&format!(
            "<rect id=\"action.{name}\" x=\"{ax}\" y=\"38\" width=\"{aw}\" height=\"14\" fill=\"#ff00ff\"/>"
        ));
        p.bind(name, format!("Box::new({binding})"));
    }

    // Master, at the header's right.
    p.grid(
        &[g("master", "MASTER")],
        RX + RW - 60.0,
        8.0,
        1,
        60.0,
        60.0,
        28.0,
    );
}

/// The fixed column: reverb, return, bus.
fn column(p: &mut Plate) {
    let (cw, ch, k) = (RW / 5.0, 74.0, 32.0);
    let mut y = PY;
    p.section(RX, y, RW, 30.0 + 2.0 * ch, "GATED REVERB", REVERB);
    p.grid(
        &[
            g("reverb_mode", "MODE"),
            Item {
                custom: Some(format!(
                    "Box::new(SyncedKnob::new({}, {}, {}, &DIVISION_LENGTHS))",
                    global_index("gate_hold"),
                    global_index("gate_division"),
                    global_index("gate_sync")
                )),
                ..g("gate_hold", "HOLD")
            },
            g("gate_sync", "SYNC"),
            g("gate_release", "RELEASE"),
            g("gate_comp", "PRE-COMP"),
            g("reverb_shape", "SHAPE"),
            g("reverb_density", "DENSITY"),
            g("accent_hold", "ACC HOLD"),
        ],
        RX,
        y + 28.0,
        5,
        cw,
        ch,
        k,
    );
    y += 30.0 + 2.0 * ch + 8.0;
    p.section(RX, y, RW, 30.0 + 2.0 * ch, "RETURN", REVERB);
    p.grid(
        &[
            g("return_hp", "HP"),
            g("return_lp", "LP"),
            g("return_width", "WIDTH"),
            g("return_level", "LEVEL"),
            g("return_degrade", "DAC"),
            g("return_clock", "CLOCK"),
            g("return_dac_bits", "BITS"),
            g("return_law", "LAW"),
        ],
        RX,
        y + 28.0,
        5,
        cw,
        ch,
        k,
    );
    p.meter(
        "return_out",
        "MeterSource::Engine(meters::RETURN)",
        RX + 4.5 * cw - 6.0,
        y + 28.0 + ch + 6.0,
        12.0,
        50.0,
        "OUT",
    );
    y += 30.0 + 2.0 * ch + 8.0;
    p.section(RX, y, RW, PY + PH - y, "BUS", BUS);
    p.grid(
        &[
            g("clip_drive", "CLIP"),
            g("glue_threshold", "THRESH"),
            g("glue_ratio", "RATIO"),
            g("glue_attack", "ATTACK"),
            g("glue_release", "RELEASE"),
            g("glue_makeup", "MAKEUP"),
            g("bus_mix", "MIX"),
        ],
        RX,
        y + 28.0,
        4,
        50.0,
        ch,
        k,
    );
    // In, gain reduction (clip and glue), out.
    let (my, mh) = (y + 34.0, PY + PH - y - 58.0);
    let mx = RX + 208.0;
    p.meter(
        "bus_in",
        "MeterSource::Engine(meters::BUS_IN)",
        mx,
        my,
        12.0,
        mh,
        "IN",
    );
    p.meter(
        "bus_gr",
        "MeterSource::Engine(meters::GAIN_REDUCTION)",
        mx + 26.0,
        my,
        12.0,
        mh,
        "GR",
    );
    p.widgets.push((
        "bus_gr".to_owned(),
        "Box::new(GainReduction::new(control))".to_owned(),
    ));
    p.meter(
        "bus_out",
        "MeterSource::Output",
        mx + 52.0,
        my,
        12.0,
        mh,
        "OUT",
    );
}

fn page_ground(p: &mut Plate) {
    let _ = writeln!(
        p.art(),
        "  <rect x=\"{PX}\" y=\"{PY}\" width=\"{PW}\" height=\"{PH}\" rx=\"5\" fill=\"#1c1d21\" stroke=\"{EDGE}\"/>"
    );
}

/// Page 0: a strip per voice.
fn mixer(p: &mut Plate) {
    p.page = Some(0);
    page_ground(p);
    let sw = PW / def::VOICES.len() as f32;
    for (i, voice) in def::VOICES.iter().enumerate() {
        let x = PX + sw * i as f32;
        let cx = x + sw / 2.0;
        if i > 0 {
            let _ = writeln!(
                p.art(),
                "  <rect x=\"{x}\" y=\"{}\" width=\"1\" height=\"{}\" fill=\"{EDGE}\"/>",
                PY + 8.0,
                PH - 16.0
            );
        }
        p.text(cx, PY + 22.0, 8.5, INK, "middle", 1.0, short(voice).0);
        let items = [
            v(voice, "mix_", "tune", "TUNE"),
            v(voice, "mix_", "accent", "ACCENT"),
            v(voice, "mix_", "variation", "VARY"),
            v(voice, "mix_", "send", "SEND"),
            v(voice, "mix_", "pan", "PAN"),
            v(voice, "mix_", "choke", "CHOKE").dropdown().wide(50.0),
        ];
        p.grid(&items, x, PY + 30.0, 1, sw, 52.0, 28.0);
        // Mute and solo, side by side over the fader: lit buttons.
        let (bw, bh, by) = (18.0, 12.0, PY + 30.0 + 6.0 * 52.0 + 6.0);
        for (n, (key, legend)) in [("mute", "M"), ("solo", "S")].into_iter().enumerate() {
            let bx = cx - bw - 3.0 + n as f32 * (bw + 6.0);
            p.well(bx, by, bw, bh);
            p.marker(&format!(
                "<rect id=\"button.mix_{}_{key}\" x=\"{bx}\" y=\"{by}\" width=\"{bw}\" height=\"{bh}\" fill=\"#ff00ff\"/>",
                voice.key
            ));
            p.bind(
                &format!("mix_{}_{key}", voice.key),
                format!("Box::new(ParamToggle::new({}))", voice_index(voice, key)),
            );
            p.text(
                bx + bw / 2.0,
                by + bh + 11.0,
                7.0,
                LABEL,
                "middle",
                1.0,
                legend,
            );
        }
        // The level fader.
        let (fw, fh) = (20.0, 140.0);
        let fy = PY + PH - fh - 30.0;
        let fx = cx - 18.0;
        p.well(fx, fy, fw, fh);
        p.marker(&format!(
            "<rect id=\"fader.mix_{}_level\" x=\"{fx}\" y=\"{fy}\" width=\"{fw}\" height=\"{fh}\" fill=\"#ff00ff\"/>",
            voice.key
        ));
        p.bind(
            &format!("mix_{}_level", voice.key),
            format!("Box::new(ParamFader::new({}))", voice_index(voice, "level")),
        );
        p.meter(
            &format!("mix_{}_out", voice.key),
            &voice_meter(voice),
            cx + 8.0,
            fy,
            10.0,
            fh,
            "",
        );
        p.text(cx, fy + fh + 17.0, 8.0, LABEL, "middle", 1.0, "LEVEL");
    }
    p.page = None;
}

/// Pages 1–14: a voice each.
fn voice_page(p: &mut Plate, n: usize, voice: &Voice) {
    p.page = Some(n);
    page_ground(p);
    let (k, ch) = (34.0, 70.0);
    let lw = (PW - 16.0) / 3.0;
    let top = PY;
    let lh = 184.0;
    let bursts = voice.body == Body::None;

    // The three layers' synthesis; whether each goes through the DAC is
    // the DAC section's.
    let layer = |p: &mut Plate, x: f32, title: &str, accent: &str, synth: &[Item]| {
        p.section(x, top, lw, lh, title, accent);
        p.grid(synth, x, top + 26.0, 4, lw / 4.0, ch, k);
    };

    let body: Vec<Item> = match voice.body {
        Body::Kick => vec![
            v(voice, "", "body_level", "LEVEL"),
            v(voice, "", "body_tune", "TUNE"),
            v(voice, "", "body_decay", "DECAY"),
            v(voice, "", "body_wave", "WAVE"),
            v(voice, "", "body_bend", "BEND"),
            v(voice, "", "body_bend_time", "BEND TIME"),
        ],
        Body::BridgedT => vec![
            v(voice, "", "body_level", "LEVEL"),
            v(voice, "", "body_tune", "TUNE"),
            v(voice, "", "body_decay", "DECAY"),
            v(voice, "", "body_detune", "DETUNE"),
            v(voice, "", "body_bend", "BEND"),
            v(voice, "", "body_bend_time", "BEND TIME"),
        ],
        Body::Metal => vec![
            v(voice, "", "body_level", "LEVEL"),
            v(voice, "", "body_tune", "TUNE"),
            v(voice, "", "body_decay", "DECAY"),
            v(voice, "", "body_detune", "SPREAD"),
        ],
        Body::None => vec![],
    };
    let title = match voice.body {
        Body::Kick => "BODY · SWEEP",
        Body::BridgedT => "BODY · BRIDGED-T",
        Body::Metal => "BODY · METAL",
        Body::None => "BODY",
    };
    if body.is_empty() {
        p.section(PX, top, lw, lh, title, BODY);
        p.text(
            PX + lw / 2.0,
            top + lh / 2.0,
            9.0,
            LABEL,
            "middle",
            1.5,
            "NOISE AND PCM ONLY",
        );
    } else {
        layer(p, PX, title, BODY, &body);
    }

    let mut noise = vec![
        v(voice, "", "noise_level", "LEVEL"),
        v(voice, "", "noise_tune", "FREQ"),
        v(voice, "", "noise_decay", "DECAY"),
        v(voice, "", "noise_filter", "FILTER"),
        v(voice, "", "noise_resonance", "RES"),
        v(voice, "", "snappy", "SNAPPY"),
    ];
    if bursts {
        noise.push(v(voice, "", "noise_bursts", "BURSTS"));
        noise.push(v(voice, "", "noise_spacing", "SPACING"));
    }
    layer(p, PX + lw + 8.0, "NOISE", NOISE, &noise);

    let pcm = [
        v(voice, "", "pcm_level", "LEVEL"),
        v(voice, "", "pcm_tune", "TUNE"),
        v(voice, "", "pcm_decay", "DECAY"),
        v(voice, "", "pcm_hit", "HIT").wide(58.0),
        v(voice, "", "velocity_pcm", "VEL > PCM"),
    ];
    layer(p, PX + 2.0 * (lw + 8.0), "PCM", PCM, &pcm);

    // The voice's DAC, chain and own controls along the bottom.
    let by = top + lh + 8.0;
    let bh = PY + PH - by;
    let dw = 236.0;
    p.section(PX, by, dw, bh, "DAC", DAC);
    // The voice's: its machine's clock, bits and pitching, and which
    // layers go through.
    let mut own = vec![
        v(voice, "", "dac_clock", "CLOCK").wide(62.0),
        v(voice, "", "dac_bits", "BITS"),
        v(voice, "", "pitch", "PITCH"),
    ];
    if !body.is_empty() {
        own.push(v(voice, "", "body_degrade", "BODY"));
    }
    own.push(v(voice, "", "noise_degrade", "NOISE"));
    own.push(v(voice, "", "pcm_degrade", "PCM"));
    p.grid(&own, PX, by + 26.0, 3, dw / 3.0, ch, k);
    // The machine's, shared by every voice: on each voice's page, so
    // each control named for the page.
    let shared = |key: &str, label: &'static str| Item {
        name: format!("{}_{key}", voice.key),
        ..g(key, label)
    };
    let my = by + 26.0 + 2.0 * ch + 4.0;
    let _ = writeln!(
        p.art(),
        "  <rect x=\"{}\" y=\"{my}\" width=\"{}\" height=\"{}\" rx=\"4\" fill=\"#202226\" stroke=\"{EDGE}\"/>",
        PX + 6.0,
        dw - 12.0,
        2.0 * ch + 18.0
    );
    p.text(PX + 14.0, my + 13.0, 7.5, DAC, "start", 1.5, "EVERY VOICE");
    p.grid(
        &[
            shared("dac_law", "LAW"),
            shared("dac_recon", "RECON"),
            shared("dac_envelope", "ENV"),
            shared("dac_input", "INPUT"),
        ],
        PX + 6.0,
        my + 16.0,
        2,
        (dw - 12.0) / 2.0,
        ch,
        k,
    );
    let cxw = 200.0;
    let cx0 = PX + dw + 8.0;
    p.section(cx0, by, cxw, bh, "CHAIN", CHAIN);
    p.grid(
        &[
            v(voice, "", "drive", "DRIVE"),
            v(voice, "", "tilt", "TILT"),
            v(voice, "", "transient", "TRANSIENT"),
        ],
        cx0,
        by + 26.0,
        3,
        cxw / 3.0,
        ch,
        k,
    );
    if voice.key == "snare" {
        p.text(
            cx0 + 10.0,
            by + 26.0 + ch + 6.0,
            7.5,
            CHAIN,
            "start",
            1.5,
            "MACROS",
        );
        p.grid(
            &[
                g("weight", "WEIGHT"),
                g("crack", "CRACK"),
                g("size", "SIZE"),
            ],
            cx0,
            by + 26.0 + ch + 6.0,
            3,
            cxw / 3.0,
            ch,
            k,
        );
    }
    let vx = cx0 + cxw + 8.0;
    let vw = PX + PW - vx;
    p.section(vx, by, vw, bh, &def_name(voice), VOICE);
    p.grid(
        &[
            v(voice, "", "level", "LEVEL"),
            v(voice, "", "pan", "PAN"),
            v(voice, "", "tune", "TUNE"),
            v(voice, "", "send", "SEND"),
            v(voice, "", "accent", "ACCENT"),
            v(voice, "", "variation", "VARY"),
            v(voice, "", "choke", "CHOKE"),
            v(voice, "", "note", "NOTE"),
        ],
        vx,
        by + 26.0,
        4,
        (vw - 30.0) / 4.0,
        ch,
        k,
    );
    // Learn, under the note: the next note-on sets it (0025).
    let cw = (vw - 30.0) / 4.0;
    p.button(
        &format!("{}_learn", voice.key),
        format!(
            "Box::new(LearnButton::new({}, LAST_NOTE_VALUE))",
            voice_index(voice, "note")
        ),
        vx + 3.5 * cw,
        by + 26.0 + 2.0 * ch,
        "LEARN",
    );
    p.meter(
        &format!("{}_out", voice.key),
        &voice_meter(voice),
        vx + vw - 24.0,
        by + 140.0,
        12.0,
        bh - 162.0,
        "OUT",
    );
    p.page = None;
}

fn def_name(voice: &Voice) -> String {
    voice.name.to_uppercase()
}

/// A voice's meter source, as a Rust expression.
fn voice_meter(voice: &Voice) -> String {
    format!(
        "MeterSource::Engine(meters::voice(Voice::{}))",
        camel(voice.key)
    )
}

/// The whole faceplate: its art, controls, bindings and meters.
pub fn plate() -> Plate {
    let mut p = Plate::new(def::VOICES.len() + 1);
    header(&mut p);
    column(&mut p);
    mixer(&mut p);
    for (i, voice) in def::VOICES.iter().enumerate() {
        voice_page(&mut p, i + 1, voice);
    }
    p
}

/// Pages in the view group: the mixer, then each voice.
pub const PAGES: usize = 1 + def::VOICES.len();
