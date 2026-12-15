//! vxn-3's faceplate layout (ADR 0001 §9, ticket 0026), generated from
//! the parameters' declaration: the SVG, and what each control is bound
//! to. `build.rs` includes this file to render the faceplate and write
//! the bindings; `tests/faceplate.rs` includes it to check that the
//! committed `vxn3.svg` is its output (`VXN3_BLESS=1 cargo test -p vxn3`
//! rewrites it) and to render reviewing previews.
//!
//! The mixer fills the left, a strip per voice; kit, master and the pads
//! in the header. At the right: the selected voice's own controls, a
//! page group `voice` of a page per voice whose tabs are the pads; then
//! the reverb with its return, and the bus. Each control's kind follows its parameter's: knobs for ranges,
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
use vxn3_params::def::{self, Kind, Voice};

const W: f32 = 1120.0;
const H: f32 = 640.0;
/// The mixer.
const PX: f32 = 16.0;
const PY: f32 = 48.0;
const PW: f32 = 784.0;
const PH: f32 = H - PY - 16.0;
/// The fixed column at the right.
const RX: f32 = 816.0;
const RW: f32 = 288.0;

const FONT: &str = "font-family=\"'Jost*'\" font-weight=\"500\"";
const INK: &str = "#17181b";
const LABEL: &str = "#2e3035";
/// An unselected tab's name.
const DIM: &str = "#5c5f66";
const PANEL: &str = "#84868a";
const EDGE: &str = "#6a6d72";
const WELL: &str = "#1a1b1e";
/// The mixer's panel.
const MIXER: &str = "#808286";
/// The rule between the mixer's groups (0074).
const GROUP_RULE: &str = "#3f4146";

const BODY: &str = "#e0a24a";
const NOISE: &str = "#7fb7c9";
const PCM: &str = "#c98fae";
const DAC: &str = "#9bc27a";
const CHAIN: &str = "#cfc9bd";
const REVERB: &str = "#2f4a9e";
const ECHO: &str = "#7a5c0c";
const BUS: &str = "#a8441c";

/// The rendered faceplate (ticket 0048): `blender/faceplate.py --bake`
/// renders the plate, each page's art and the skins' frames into
/// `render/`, linked from here relative to the SVG.
pub const RENDER: &str = "render";
/// A knob's marker reaches past the knob by this, over its black ring,
/// so the LED arc (`src/knob.rs`) draws inside the control.
pub const KNOB_RING: f32 = 4.5;
/// A pad's marker reaches past the pad by this, over its red ring
/// (`src/pad.rs`).
pub const PAD_RING: f32 = 3.0;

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
    let p = def::VOICE
        .iter()
        .find(|p| p.key == key)
        .unwrap_or_else(|| panic!("no voice parameter `{key}` in vxn3-params' def.rs"));
    assert!(
        !p.kit,
        "`{key}` is set by the voice's kit (ADR 0002 §3), not a parameter: take it off the faceplate"
    );
    p
}

fn global_param(key: &str) -> &'static def::Param {
    let p = def::GLOBAL
        .iter()
        .find(|p| p.key == key)
        .unwrap_or_else(|| panic!("no global parameter `{key}` in vxn3-params' def.rs"));
    assert!(
        !p.kit,
        "`{key}` is set by the machine's kit (ADR 0002 §3), not a parameter: take it off the faceplate"
    );
    p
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
    controls: String,
    /// Each page's group, number, art and controls.
    pages: Vec<Page>,
    /// The page being drawn, by its position in `pages`.
    page: Option<usize>,
    /// Each control's name and its binding, a Rust expression.
    pub bindings: Vec<(String, String)>,
    /// Each meter control's name and its source, a Rust expression.
    pub meters: Vec<(String, String)>,
    /// Controls drawn by a widget of vxn-3's own: the name and the
    /// widget, a Rust expression in `control`, its id.
    pub widgets: Vec<(String, String)>,
    /// Each skin the markers name, and its count of frames, rendered to
    /// `render/{skin}.{frame}.png`.
    pub skins: Vec<(String, usize)>,
    /// The plate's areas by name (`header`, `mixer`, `voice`, `fx`,
    /// `bus`), each `[x, y, w, h]`: what the manual's figures crop to.
    pub regions: Vec<(&'static str, [f32; 4])>,
}

impl Plate {
    fn new() -> Self {
        Self {
            art: String::new(),
            controls: String::new(),
            pages: Vec::new(),
            page: None,
            bindings: Vec::new(),
            meters: Vec::new(),
            widgets: Vec::new(),
            skins: Vec::new(),
            regions: vec![("plate", [0.0, 0.0, W, H]), ("header", [0.0, 0.0, W, PY])],
        }
    }

    fn art(&mut self) -> &mut String {
        match self.page {
            Some(p) => &mut self.pages[p].art,
            None => &mut self.art,
        }
    }

    /// Draw on page `n` of `group` until [`end_page`](Self::end_page).
    fn begin_page(&mut self, group: &'static str, n: usize) {
        self.pages.push(Page {
            group,
            n,
            art: String::new(),
            controls: String::new(),
        });
        self.page = Some(self.pages.len() - 1);
    }

    /// Draw outside the pages again.
    fn end_page(&mut self) {
        self.page = None;
    }

    /// Name `skin`, of `frames` frames, for a marker's `data-skin`.
    fn skin(&mut self, skin: &str, frames: usize) -> String {
        if !self.skins.iter().any(|(s, _)| s == skin) {
            self.skins.push((skin.to_owned(), frames));
        }
        skin.to_owned()
    }

    /// The render of what is drawn here so far, over it: `name` in
    /// `render/`, covering `x`, `y`, `w`, `h`.
    fn rendered(&mut self, name: &str, x: f32, y: f32, w: f32, h: f32) {
        let _ = writeln!(
            self.art(),
            "  <image href=\"{RENDER}/{name}.png\" x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\"/>"
        );
    }

    fn bind(&mut self, name: &str, binding: String) {
        self.bindings.push((name.to_owned(), binding));
    }

    fn marker(&mut self, shape: &str) {
        let out = match self.page {
            Some(p) => &mut self.pages[p].controls,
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

    /// A section: a panel filled `fill`, with its title in `ink` and an
    /// accent rule.
    #[allow(clippy::too_many_arguments)]
    fn section(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        title: &str,
        accent: &str,
        fill: &str,
        ink: &str,
    ) {
        let _ = writeln!(
            self.art(),
            "  <rect x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\" rx=\"5\" fill=\"{fill}\" stroke=\"{EDGE}\" data-layer=\"panel\"/>\n  <rect x=\"{}\" y=\"{}\" width=\"18\" height=\"2\" fill=\"{accent}\"/>",
            x + 10.0,
            y + 19.0
        );
        self.text(x + 34.0, y + 21.0, 10.0, ink, "start", 2.0, title);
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
                // The marker covers the ring; the skin is the knob's size's.
                // Cycled (`build.rs`): the pointer, then the knob.
                let skin = self.skin(&format!("knob_{knob}"), 2);
                self.marker(&format!(
                    "<circle id=\"knob.{name}\" cx=\"{cx}\" cy=\"{cy}\" r=\"{}\" data-skin=\"{skin}\" fill=\"#ff00ff\"/>",
                    r + KNOB_RING
                ));
                self.bind(name, it.binding("ParamKnob"));
                self.widgets.push((
                    name.to_owned(),
                    format!(
                        "Box::new(RubberKnob::new(&faceplate::skins::{}))",
                        skin.to_uppercase()
                    ),
                ));
                self.text(cx, cy + r + 15.0, 8.0, LABEL, "middle", 1.0, label);
            }
            Ctl::Toggle => {
                let (w, h) = (26.0, 14.0);
                let ty = y + 16.0;
                self.well(cx - w / 2.0, ty, w, h);
                self.skin("key_toggle", 2);
                self.marker(&format!(
                    "<rect id=\"toggle.{name}\" x=\"{}\" y=\"{ty}\" width=\"{w}\" height=\"{h}\" data-skin=\"key_toggle\" fill=\"#ff00ff\"/>",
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
                if let [low, high] = &legends[..] {
                    self.paddle(it, cx, y, low, high);
                    return;
                }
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

    /// A two-position switch (0050): a bat lever out of the plate,
    /// thrown up or down, a toggle skinned a frame per position (down,
    /// then up) and bound with `ParamSelector`, which picks a position
    /// by height. The marker is tall (16×32) for the lever's reach; the upper
    /// position's legend beside its top, the lower's beside its foot.
    fn paddle(&mut self, it: &Item, cx: f32, y: f32, low: &str, high: &str) {
        let (w, h) = (16.0, 32.0);
        let (x, ty) = (cx - w / 2.0, y + 9.0);
        self.text(x + w + 3.0, ty + 7.0, 6.5, LABEL, "start", 0.0, high);
        self.text(x + w + 3.0, ty + h - 2.0, 6.5, LABEL, "start", 0.0, low);
        let skin = self.skin("paddle", 2);
        self.marker(&format!(
            "<rect id=\"toggle.{}\" x=\"{x}\" y=\"{ty}\" width=\"{w}\" height=\"{h}\" data-skin=\"{skin}\" fill=\"#ff00ff\"/>",
            it.name
        ));
        self.bind(&it.name, it.binding("ParamSelector"));
        self.text(cx, y + 53.0, 8.0, LABEL, "middle", 1.0, it.label);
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
        self.skin("key_wide", 2);
        self.marker(&format!(
            "<rect id=\"button.{name}\" x=\"{}\" y=\"{y}\" width=\"{w}\" height=\"{h}\" data-skin=\"key_wide\" fill=\"#ff00ff\"/>",
            cx - w / 2.0
        ));
        self.bind(name, binding);
        if !label.is_empty() {
            self.text(cx, y + h + 13.0, 7.0, LABEL, "middle", 1.0, label);
        }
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
        let _ = writeln!(
            s,
            "  <image href=\"{RENDER}/plate.png\" x=\"0\" y=\"0\" width=\"{W}\" height=\"{H}\"/>"
        );
        for p in &self.pages {
            let _ = writeln!(s, "<g id=\"page.{}.{}\">\n{}</g>", p.group, p.n, p.art);
        }
        s.push_str("<g id=\"controls\">\n");
        s.push_str(&self.controls);
        for p in &self.pages {
            let _ = writeln!(
                s,
                "  <g data-page=\"{}.{}\">\n{}  </g>",
                p.group, p.n, p.controls
            );
        }
        s.push_str("</g>\n</svg>\n");
        s
    }

    /// For review: the markers drawn in place, with voice page `voice`
    /// and effects page `fx` shown, so a PNG shows where every control
    /// sits.
    pub fn preview_svg(&self, voice: usize, fx: usize) -> String {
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
        let _ = writeln!(
            s,
            "  <image href=\"{RENDER}/plate.png\" x=\"0\" y=\"0\" width=\"{W}\" height=\"{H}\"/>"
        );
        s.push_str(&show(&self.controls));
        for p in self
            .pages
            .iter()
            .filter(|p| (p.group == "voice" && p.n == voice) || (p.group == "fx" && p.n == fx))
        {
            s.push_str(&p.art);
            s.push_str(&show(&p.controls));
        }
        s.push_str("<g id=\"controls\"><rect id=\"knob.none\" x=\"0\" y=\"0\" width=\"1\" height=\"1\"/></g>\n</svg>\n");
        s
    }
}

/// A page of a page group.
struct Page {
    group: &'static str,
    n: usize,
    art: String,
    controls: String,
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
    let p = voice_param(key);
    assert!(
        p.only.is_empty() || p.only.contains(&voice.key),
        "voice `{}` has no `{key}` (only {:?} do, ADR 0004 §5): take it off its panel",
        voice.key,
        p.only
    );
    format!(
        "host(Param::Voice(Voice::{}, VoiceParam::{}))",
        camel(voice.key),
        camel(key)
    )
}

/// A global's index, as a Rust expression.
fn global_index(key: &str) -> String {
    global_param(key);
    format!("host(Param::Global(Global::{}))", camel(key))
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

/// The mixer's groups (0074), in the strips' order: each voice's group,
/// and the group's colour. The first three are the header's bars'.
const GROUPS: [&str; 4] = ["#c8641a", "#a8457f", "#2c7fa3", "#5f8a3a"];

/// `voice`'s group, an index into [`GROUPS`].
fn group(voice: &Voice) -> usize {
    match voice.key {
        "kick" | "snare" | "rim" | "clap" => 0,
        "low_tom" | "mid_tom" | "high_tom" => 1,
        "closed_hat" | "open_hat" | "crash" | "ride" => 2,
        "cowbell" | "claves" | "tambourine" => 3,
        other => {
            panic!("voice `{other}` has no group: add it to group() in crates/vxn3/layout.rs")
        }
    }
}

/// The mixer's grey washed with `color`, as a solid ink: the share of
/// the colour in a group's strips.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0..=255
fn wash(color: &str) -> String {
    const SHARE: f32 = 0.08;
    let channel = |hex: &str, i: usize| {
        f32::from(u8::from_str_radix(&hex[1 + 2 * i..3 + 2 * i], 16).unwrap())
    };
    let mixed: Vec<String> = (0..3)
        .map(|i| {
            let c = channel(MIXER, i) * (1.0 - SHARE) + channel(color, i) * SHARE;
            format!("{:02x}", c.round() as u8)
        })
        .collect();
    format!("#{}", mixed.concat())
}

fn header(p: &mut Plate) {
    let _ = writeln!(
        p.art(),
        "  <defs>\n    <linearGradient id=\"plate\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\">\n      <stop offset=\"0\" stop-color=\"#95979b\"/>\n      <stop offset=\"1\" stop-color=\"#84868a\"/>\n    </linearGradient>\n  </defs>\n  <rect width=\"{W}\" height=\"{H}\" fill=\"#111214\"/>\n  <rect x=\"4\" y=\"4\" width=\"{}\" height=\"{}\" rx=\"7\" fill=\"url(#plate)\" stroke=\"#4a4c53\"/>",
        W - 8.0,
        H - 8.0
    );
    // The name; beside it a quantised ramp, three steps (the layers),
    // then who made it. Placed by the printed plate's type, measured
    // from a bake: a name's capitals print 0.50 of its size tall, and
    // VXN-3 at 30 with tracking 5 prints 78.5 wide.
    let (size, base, track) = (30.0, 33.5, 5.0);
    let cap = 0.50 * size;
    p.text(24.0, base, size, INK, "start", track, "VXN-3");
    let ramp = 24.0 + 78.5 + 11.0;
    let (step_w, gap) = (5.0, 2.5);
    for (i, colour) in ["#c8641a", "#2c7fa3", "#a8457f"].into_iter().enumerate() {
        let h = cap * (i + 1) as f32 / 3.0;
        let x = ramp + (step_w + gap) * i as f32;
        let _ = writeln!(
            p.art(),
            "  <rect x=\"{x}\" y=\"{}\" width=\"{step_w}\" height=\"{h}\" rx=\"1\" fill=\"{colour}\"/>",
            base - h
        );
    }
    let by = ramp + 3.0 * step_w + 2.0 * gap + 12.0;
    let by_size = 14.0;
    p.text(
        by,
        base - cap / 2.0 + 0.25 * by_size,
        by_size,
        LABEL,
        "start",
        3.0,
        "HERR DOKTOR",
    );

    // Presets, one row mid-header: the name (‹ › step, a click
    // browses), then save, save as and init.
    let (px, pw) = (380.0, 200.0);
    p.well(px, 16.0, pw, 18.0);
    p.marker(&format!(
        "<rect id=\"preset.program\" x=\"{px}\" y=\"16\" width=\"{pw}\" height=\"18\" fill=\"#ff00ff\"/>"
    ));
    p.bind("program", "Box::new(PresetButton::new())".to_owned());
    let actions = [
        ("save", "SAVE", "PresetCommand::save()"),
        ("save_as", "SAVE AS", "PresetCommand::save_as()"),
        ("init", "INIT", "PresetCommand::init()"),
    ];
    let aw = 52.0;
    for (n, (name, legend, binding)) in actions.into_iter().enumerate() {
        let ax = px + pw + 12.0 + n as f32 * (aw + 8.0);
        p.well(ax, 18.0, aw, 14.0);
        p.text(ax + aw / 2.0, 28.0, 7.0, LABEL, "middle", 1.0, legend);
        p.marker(&format!(
            "<rect id=\"action.{name}\" x=\"{ax}\" y=\"18\" width=\"{aw}\" height=\"14\" fill=\"#ff00ff\"/>"
        ));
        p.bind(name, format!("Box::new({binding})"));
    }
}

/// The fixed column: the effects (the gated reverb and its return, or
/// the tape echo, a tab each), then the bus.
fn column(p: &mut Plate) {
    let (cw, ch, k) = (RW / 5.0, 74.0, 32.0);
    let mut y = PY + VPH + 8.0;
    let h = 30.0 + 2.0 * ch;
    p.regions.push(("fx", [RX, y, RW, h]));
    // The section; its title row the tabs of page group `fx`. Each tab's
    // key is fixed; each page draws the whole title row, its own effect's
    // name in its colour with a bar under it, the other's dimmed, so the
    // keys read as a choice of page and not as switches.
    let _ = writeln!(
        p.art(),
        "  <rect x=\"{RX}\" y=\"{y}\" width=\"{RW}\" height=\"{h}\" rx=\"5\" fill=\"{PANEL}\" stroke=\"{EDGE}\"/>"
    );
    let tabs = [("GATED REVERB", REVERB, 146.0), ("TAPE ECHO", ECHO, 90.0)];
    let (tw, th, ty) = (16.0, 12.0, y + 10.0);
    let tab_x = |i: usize| RX + 10.0 + tabs[..i].iter().map(|t| t.2).sum::<f32>();
    for i in 0..tabs.len() {
        let tx = tab_x(i);
        p.skin("key_tab", 2);
        p.marker(&format!(
            "<rect id=\"tab.fx.{i}\" x=\"{tx}\" y=\"{ty}\" width=\"{tw}\" height=\"{th}\" data-skin=\"key_tab\" fill=\"#ff00ff\"/>"
        ));
        p.bind(&format!("fx_{i}"), "Box::new(TabButton::new())".to_owned());
    }
    let body = |p: &mut Plate, n: usize| {
        let _ = writeln!(
            p.art(),
            "  <rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{PANEL}\"/>",
            RX + 2.0,
            y + 2.0,
            RW - 4.0,
            h - 4.0
        );
        for (i, (legend, accent, width)) in tabs.into_iter().enumerate() {
            let tx = tab_x(i);
            p.well(tx, ty, tw, th);
            let ink = if i == n { accent } else { DIM };
            p.text(tx + tw + 8.0, y + 21.0, 10.0, ink, "start", 2.0, legend);
            if i == n {
                let _ = writeln!(
                    p.art(),
                    "  <rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"2\" fill=\"{accent}\"/>",
                    tx - 2.0,
                    y + 27.0,
                    width - 16.0
                );
            }
        }
    };
    // Over each page's art, its render: the title row and the body.
    let render = |p: &mut Plate, n: usize| {
        p.rendered(
            &format!("page.fx.{n}"),
            RX + 2.0,
            y + 2.0,
            RW - 4.0,
            h - 4.0,
        );
    };
    let synced = |time: &str, division: &str, sync: &str, label| Item {
        custom: Some(format!(
            "Box::new(SyncedKnob::new({}, {}, {}, &DIVISION_LENGTHS))",
            global_index(time),
            global_index(division),
            global_index(sync)
        )),
        ..g(time, label)
    };
    // Each page on one grid: its sound along the top row; under it its
    // time's sync, the effects' routing, then its output pair; its meter
    // down the last column.
    let top = y + 32.0;
    let ry = top + ch - 4.0;
    let col = |n: usize| RX + cw * n as f32 + cw / 2.0;
    let tail = |p: &mut Plate, n: usize, sync: &str, out: [Item; 2], meter: (&str, &str)| {
        p.control(&g(sync, "SYNC"), col(0), ry, k);
        // Whether the effects' returns reach the bus or play on the FX
        // output alone (0072): one parameter, on both pages.
        p.control(
            &Item {
                name: format!("fx_main_{n}"),
                ..g("fx_main", "TO MAIN")
            },
            col(1),
            ry,
            k,
        );
        for (i, item) in out.iter().enumerate() {
            p.control(item, col(2 + i), ry, k);
        }
        p.meter(
            meter.0,
            meter.1,
            col(4) - 6.0,
            top + 4.0,
            12.0,
            ry - top + 36.0,
            "OUT",
        );
    };
    // Page 0: the reverb (ADR 0001).
    p.begin_page("fx", 0);
    body(p, 0);
    p.control(
        &synced("gate_hold", "gate_division", "gate_sync", "HOLD"),
        col(0),
        top,
        k,
    );
    p.control(&g("gate_release", "RELEASE"), col(1), top, k);
    p.control(&g("reverb_density", "DENSITY"), col(2), top, k);
    p.control(&g("reverb_mode", "MODE"), col(3), top, k);
    tail(
        p,
        0,
        "gate_sync",
        [g("return_hp", "RET HP"), g("return_level", "RETURN")],
        ("return_out", "MeterSource::Engine(meters::RETURN)"),
    );
    render(p, 0);
    p.end_page();
    // Page 1: the tape echo (ADR 0003).
    p.begin_page("fx", 1);
    body(p, 1);
    p.control(
        &synced("echo_time", "echo_division", "echo_sync", "TIME"),
        col(0),
        top,
        k,
    );
    p.control(&g("echo_feedback", "FEEDBACK"), col(1), top, k);
    p.control(&g("echo_tone", "TONE"), col(2), top, k);
    p.control(&g("echo_wobble", "WOW"), col(3), top, k);
    tail(
        p,
        1,
        "echo_sync",
        [g("echo_drive", "DRIVE"), g("echo_level", "LEVEL")],
        ("echo_out", "MeterSource::Engine(meters::ECHO)"),
    );
    render(p, 1);
    p.end_page();
    y += h + 8.0;
    p.section(RX, y, RW, PY + PH - y, "BUS", BUS, PANEL, BUS);
    p.regions.push(("bus", [RX, y, RW, PY + PH - y]));
    let row = 56.0;
    p.grid(
        &[
            g("clip_drive", "CLIP"),
            g("glue_threshold", "THRESH"),
            g("glue_makeup", "MAKEUP"),
            g("master", "MASTER"),
        ],
        RX,
        y + 26.0,
        4,
        50.0,
        row,
        28.0,
    );
    // Master ends the bus's row. Under it, the machine: its kit
    // (choosing a year sets every voice's Kit too, src/kit.rs), its Degrade
    // (0038) and Modern (every DAC bypassed), spaced evenly.
    let my_row = y + 26.0 + row;
    p.control(
        &Item {
            custom: Some(format!(
                "Box::new(MachineKit::new({}))",
                global_index("kit")
            )),
            ..g("kit", "KIT").dropdown().wide(56.0)
        },
        RX + 50.0,
        my_row,
        28.0,
    );
    p.control(&g("degrade", "DEGRADE"), RX + 112.0, my_row, 28.0);
    p.button(
        "modern",
        format!("Box::new(ParamToggle::new({}))", global_index("modern")),
        RX + 166.0,
        my_row + 16.0,
        "MODERN",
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

/// A strip's width.
const SW: f32 = PW / def::VOICES.len() as f32;
/// The selected voice's panel, at the top of the right column.
const VPH: f32 = 236.0;

/// The mixer: a strip per voice.
fn mixer(p: &mut Plate) {
    p.regions.push(("mixer", [PX, PY, PW, PH]));
    let _ = writeln!(
        p.art(),
        "  <rect x=\"{PX}\" y=\"{PY}\" width=\"{PW}\" height=\"{PH}\" rx=\"5\" fill=\"{MIXER}\" stroke=\"{EDGE}\"/>"
    );
    // The groups (0074): each a wash of its colour over its strips (a
    // tint, printed under the wells), a stripe of it over the names,
    // and a darker rule between groups.
    let mut first = 0;
    while first < def::VOICES.len() {
        let n = group(&def::VOICES[first]);
        let last = (first..def::VOICES.len())
            .take_while(|&i| group(&def::VOICES[i]) == n)
            .last()
            .unwrap();
        let (x0, x1) = (PX + SW * first as f32, PX + SW * (last + 1) as f32);
        let _ = writeln!(
            p.art(),
            "  <rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"3\" fill=\"{}\" data-layer=\"tint\"/>",
            x0 + 2.0,
            PY + 3.0,
            x1 - x0 - 4.0,
            PH - 6.0,
            wash(GROUPS[n])
        );
        let _ = writeln!(
            p.art(),
            "  <rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"2\" fill=\"{}\"/>",
            x0 + 4.0,
            PY + 6.0,
            x1 - x0 - 8.0,
            GROUPS[n]
        );
        first = last + 1;
    }
    for (i, voice) in def::VOICES.iter().enumerate() {
        let x = PX + SW * i as f32;
        let cx = x + SW / 2.0;
        if i > 0 {
            let between = group(voice) != group(&def::VOICES[i - 1]);
            let (w, fill) = if between {
                (2.0, GROUP_RULE)
            } else {
                (1.0, EDGE)
            };
            let _ = writeln!(
                p.art(),
                "  <rect x=\"{}\" y=\"{}\" width=\"{w}\" height=\"{}\" fill=\"{fill}\"/>",
                x - w / 2.0 + 0.5,
                PY + 8.0,
                PH - 16.0
            );
        }
        p.text(cx, PY + 18.0, 8.5, INK, "middle", 1.0, short(voice).0);
        // The pad: a press plays the voice and selects it, showing its
        // controls at the right (the tabs of page group `voice`). Its
        // lamps: selected, and each hit (src/pad.rs).
        let (pw, ph, py) = (44.0, 16.0, PY + 24.0);
        let px = cx - pw / 2.0;
        p.well(px, py, pw, ph);
        // The marker covers the pad's ring, which its lamps light.
        p.marker(&format!(
            "<rect id=\"tab.voice.{i}\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"#ff00ff\"/>",
            px - PAD_RING,
            py - PAD_RING,
            pw + 2.0 * PAD_RING,
            ph + 2.0 * PAD_RING
        ));
        let (name, voice_name) = (format!("voice_{i}"), camel(voice.key));
        p.bind(&name, format!("Box::new(Pad::new(Voice::{voice_name}))"));
        p.widgets
            .push((name, format!("Box::new(PadLamp::new(Voice::{voice_name}))")));
        let items = [
            v(voice, "mix_", "tune", "TUNE"),
            v(voice, "mix_", "accent", "SENS"),
            v(voice, "mix_", "variation", "VARY"),
            v(voice, "mix_", "send", "REVERB"),
            v(voice, "mix_", "echo_send", "ECHO"),
            v(voice, "mix_", "pan", "PAN"),
        ];
        // Rows with room between a legend and the knob under it; the
        // fader short, so they have it.
        let (top, row) = (PY + 46.0, 58.0);
        p.grid(&items, x, top, 1, SW, row, 26.0);
        // Mute and solo, side by side over the fader: lit buttons.
        let (bw, bh, by) = (18.0, 12.0, top + 6.0 * row + 8.0);
        for (n, (key, legend)) in [("mute", "M"), ("solo", "S")].into_iter().enumerate() {
            let bx = cx - bw - 3.0 + n as f32 * (bw + 6.0);
            p.well(bx, by, bw, bh);
            p.skin(&format!("key_{key}"), 2);
            p.marker(&format!(
                "<rect id=\"button.mix_{}_{key}\" x=\"{bx}\" y=\"{by}\" width=\"{bw}\" height=\"{bh}\" data-skin=\"key_{key}\" fill=\"#ff00ff\"/>",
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
        let (fw, fh) = (20.0, 96.0);
        let fy = PY + PH - fh - 30.0;
        let fx = cx - 18.0;
        p.well(fx, fy, fw, fh);
        // The tracks empty and filled (nothing over the render), and
        // the cap.
        p.skin("fader", 3);
        p.marker(&format!(
            "<rect id=\"fader.mix_{}_level\" x=\"{fx}\" y=\"{fy}\" width=\"{fw}\" height=\"{fh}\" data-skin=\"fader\" fill=\"#ff00ff\"/>",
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
}

/// Page `n` of group `voice`: voice `n`'s own controls (Kit, Decay,
/// Character, Note; the chain and LEARN; Choke, then a pitched
/// voice's Pitch Channel and Glide), shown while
/// its pad is the last pressed. Every page draws the whole panel, so the
/// region is the panel.
fn voice_panel(p: &mut Plate, n: usize, voice: &Voice) {
    p.begin_page("voice", n);
    let (cw, ch, knob) = (RW / 4.0, 68.0, 32.0);
    // The panel in its group's wash, as its strip is in the mixer; the
    // title dark, as the group colour on the panel was too faint to read.
    let accent = GROUPS[group(voice)];
    p.section(
        RX,
        PY,
        RW,
        VPH,
        &def_name(voice),
        accent,
        &wash(accent),
        INK,
    );
    let top = PY + 26.0;
    // Its kit, the length and balance of its layers, its note.
    p.grid(
        &[
            v(voice, "", "kit", "KIT").wide(62.0),
            v(voice, "", "decay", "DECAY"),
            v(voice, "", "character", voice.character.label()),
            v(voice, "", "note", "NOTE"),
        ],
        RX,
        top,
        4,
        cw,
        ch,
        knob,
    );
    // Its chain, and learn under the note: the next note-on sets it
    // (0025).
    p.grid(
        &[
            v(voice, "", "drive", "DRIVE"),
            v(voice, "", "tilt", "TILT"),
            v(voice, "", "transient", "TRANSIENT"),
        ],
        RX,
        top + ch,
        4,
        cw,
        ch,
        knob,
    );
    p.button(
        &format!("{}_learn", voice.key),
        format!(
            "Box::new(LearnButton::new({}, LAST_NOTE_VALUE))",
            voice_index(voice, "note")
        ),
        RX + 3.5 * cw,
        top + ch + 18.0,
        "LEARN",
    );
    // Its choke group, and on a voice a note can pitch, its channel and
    // glide (ADR 0004). Its macro, Character, is with the voice's own
    // controls above (0038).
    let mut last = vec![v(voice, "", "choke", "CHOKE").dropdown().wide(50.0)];
    let pitched = voice_param("pitch_channel").only.contains(&voice.key);
    if pitched {
        last.extend([
            v(voice, "", "pitch_channel", "PITCH CH").wide(50.0),
            v(voice, "", "glide", "GLIDE"),
        ]);
    }
    p.grid(&last, RX, top + 2.0 * ch, 4, cw, ch, knob);
    // Its routing at the row's end, under learn: off, it plays on its
    // own output alone (0072).
    p.control(
        &v(voice, "", "main", "TO MAIN"),
        RX + 3.5 * cw,
        top + 2.0 * ch,
        knob,
    );
    // At the title row's end, a key that plays the voice, so a hit can
    // be tuned without reaching back to its pad; its legend before it.
    let play = RX + RW - 30.0;
    p.button(
        &format!("{}_play", voice.key),
        format!("Box::new(Audition::new(Voice::{}))", camel(voice.key)),
        play,
        PY + 7.0,
        "",
    );
    p.text(play - 23.0, PY + 18.0, 8.0, LABEL, "end", 1.0, "PLAY");
    // Over the art, its render: the panel and its edge.
    p.rendered(
        &format!("page.voice.{n}"),
        RX - 1.0,
        PY - 1.0,
        RW + 2.0,
        VPH + 2.0,
    );
    p.end_page();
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
    let mut p = Plate::new();
    header(&mut p);
    column(&mut p);
    mixer(&mut p);
    for (i, voice) in def::VOICES.iter().enumerate() {
        voice_panel(&mut p, i, voice);
    }
    p.regions.push(("voice", [RX, PY, RW, VPH]));
    p
}

/// `svg` with its renders linked from `dir`, the crate's directory, for
/// an SVG written elsewhere (`OUT_DIR`, previews).
pub fn linked(svg: &str, dir: &str) -> String {
    svg.replace(
        &format!("href=\"{RENDER}/"),
        &format!("href=\"{dir}/{RENDER}/"),
    )
}

/// The voice panel's pages: a voice each.
pub const PAGES: usize = def::VOICES.len();
