# ADR 0002: Kits by year, a few macros, and only the controls that are heard

- **Status:** Proposed (first draft)
- **Date:** 2026-12-08
- **Scope:** How a sound is chosen and shaped: kits, macros, and which
  controls are parameters. Supersedes ADR 0001 where they meet: §5's
  per-voice DAC controls and the machine's DAC globals, §8's macros,
  §9's voice pages, §10's parameter table. Epic E008 implements it.

## Context

ADR 0001 made the character parameters: every layer, the DAC, the
chain, all exposed. Measuring them says most aren't heard outside
narrow settings. 0033 cut the DAC's 20 per-voice controls to six; 0034
found the clock inaudible on most of the kit until the sources were
rebuilt to feed it, and Pitch audible only once Resample became a
sampler's read. The character is in how a whole machine's choices fit
together, not in any one control.

The user (2026-12-08): "pre-tuned kits (could be labelled with a year
number) with a small number of macros, and independent UI tuning
options only where these will genuinely make a difference to the
sound." Then: shrink the parameter list to the exposed set; kits mix,
voice by voice.

## Decision

### 1. A kit is a machine, labelled by its year

A kit is a complete voicing: every voice's layers, chain and DAC, the
DAC's design, the reverb and gate, the bus. It's labelled by a year
alone, as the faceplate names no product (ADR 0001 §9). The year stands
for a technology, chosen whole. The set, voiced and played by ear (0040):

| Kit | The machine it stands for |
|---|---|
| 1980 | Analogue: synthesised layers only, no DAC |
| 1982 | An early ROM machine: 8-bit µ-law, 25–28 kHz, Pitch: Clock, a fixed reconstruction filter |
| 1983 | A hybrid: analogue drums, and hats and cymbals in a 6-bit ROM at about 30 kHz (0055) |
| 1984 | A ROM machine at 35 kHz, 8-bit, and the gated room of its records |
| 1987 | A 12-bit sampler at 26.04 kHz, Pitch: Resample (0034's sampler read) |
| 1988 | A 12-bit sampler at 40 kHz |
| 1990 | A 16-bit ROM machine at 44.1 kHz (0056) |

The fixed reconstruction filter (0033's loss, 0034's third candidate)
is a kit's design choice, not a control.

*Voiced apart (0040, a first draft).* As first built (0036), every kit
shared the voices' defaults and differed only in its DAC, a reverb
setting or two: the user (2026-12-08) found "Kit" misleading, as it
"suggests significantly different voicing when actually it's slightly
changing quantising and resample noise", and chose to make the kits
differ rather than rename the control. Each year now voices its drums
too (`def::KITS`, a kit's `voices`); 1984 stays the voices' defaults,
but for its hats (0059, below):

- **1980**: no ROM. Longer, deeper synthesis: kick decay 700 ms and a
  30-semitone fall, toms falling 8, a snappier snare, longer clap and
  open hat, cymbals carried by metal and noise.
- **1982**: the ROM forward (0 dB) and the synthesis back (−12 dB),
  short samples, short cowbell and claves.
- **The ROM hat on 1982 and 1984 (0059).** The LM-1's and `LinnDrum`'s
  hats were recordings too, so both kits play the ROM's hat (0058)
  alone, body and noise off, the closed hat the same hit cut short:
  1982 at 45 ms and 700 ms, 1984 at 100 ms and 1.2 s. Their PCM Level,
  +3 dB closed and +5 open, keeps 1984's hats as loud as its
  synthesised ones were (within 0.7 dB over 500 ms). At 60 ms, 1984's
  closed hat scored 1.0 dB from 1983's; at 100 ms, 24.6.

  With body and noise off, the hats' Character (body against the rest)
  had nothing to turn to. The metal body now sits under the ROM hat at
  −24 dB on 1982, 1983 and 1984: as voiced it's the ROM's hat; at −1
  the metal alone; at +1 the ROM hat alone. Under the halfway tilt
  (§4), +1 was the ROM hat 14 dB quieter than as voiced; the user
  (2026-12-09) chose to boost the quieter end rather than cut the
  louder (§4, *Boost, don't cut*). So +1 now only takes out the
  metal, scarcely heard (0.0–0.1 dB at 1984), and the test that every
  Character moves at both ends excuses the hats' +1.
- **1983** (0055): the TR-909's design. Every drum analogue, past the
  DAC, with no ROM layer: a clicking kick (20-semitone fall, 450 ms),
  a brighter, snappier snare, toms falling 6, a sharp rim shot. The
  hats are the ROM's hat alone (0058), through the DAC: the open hat's
  PCM Decay at 1.5 s, so its stored ring sets its length, the closed
  hat's at 60 ms, as the 909's VCA cut its one hat short. The crash
  and ride lead with their ROM hits through it. The DAC:
  30 kHz, 6 bits, linear, *degrade, then envelope*, Pitch: Clock, a
  fixed 2-pole reconstruction. The machine had no cowbell or claves: a
  short, higher pair.

  *Crush, then fade (0057).* 0055 built it *envelope, then degrade*,
  the one setting where 6 bits is heard apart from 8 (0054), and its
  tails crumbled to silence under the 6-bit step: the open hat at
  about 300 ms, the crash at about 400 ms. The TR-909 did the other:
  its 6-bit ROM's output went through an analogue VCA, its envelope
  analogue on the hats and driven from the ROM's address counter on the
  crash and ride, then an analogue low-pass (Sound On Sound,
  "Practical Cymbal Synthesis"; forum readings of the schematic,
  unchecked against it). Its quantising noise fades with the hit, and
  the tails ring out. The user (2026-12-09) chose the machine's order.
  The cost: 6 bits is now scarcely heard apart from 8 on this kit (8 →
  6 scores 0.0–0.4 dB on the hats and cymbals, `-- bits`), as 0054
  measured for every *degrade, then envelope* context. The crash's and
  ride's own decays are stored in the ROM and quantised at full scale,
  as the 909's were; the hats were synthesised at a steady level and
  faded after, which the 909's (recordings of real cymbals, decaying
  in the ROM) weren't. An input filter at the clock's Nyquist moves
  none of it (0.1–0.4).

  *A ROM hat (0058).* The hats now play the ROM's hat, its ring stored
  and quantised at 6 bits. 8 → 6 on the open hat: 2.7 dB (0.7 with its
  PCM Decay at 600 ms, the fade taking it before its stored ring gets
  quiet); the closed hat, cut at 60 ms, 0.1. With body and noise both
  off, Balance did nothing on these hats; since 0059 the metal body
  sits under them at −24 dB (below).
- **1987**: ROM and synthesis layered (−3 dB), longer and fatter:
  snare down 3 semitones, toms falling 6, darker hats, cymbal samples
  pitched down and long, a longer clap.
- **1988**: crisper: tuned up 2–3 semitones, a clicking kick, a snappy
  bright snare, bright noise-led hats, cymbal samples pitched up.

- **1990** (0056): the 16-bit ROM machines of 1989–94 (the Roland
  R-8, the Alesis SR-16, the MPC3000). Its DAC is near clean, so its
  sound is the voicing: ROM hits forward (0 dB) over the synthesis
  (−9), short and bright (a 300 ms kick with a click, a bright, snappy
  snare, toms falling 4, crisp noise-led hats, long cymbal samples), a
  clean return. The DAC: 44.1 kHz, 12 bits standing for 16, linear,
  Pitch: Resample, 4 poles. No 16-bit position: 12 → 8 scores 0.1–0.6
  dB (ADR 0001 §5), so 16 against 12 is less still; and the 1988 kit's
  DAC against none (`-- clean`, `scratch/audibility/CLEAN.md`) scores
  under 1 dB but on the hats, crash and tambourine (1.7–2.0), the same
  at 44.1 kHz as at 40: the hold's top, not the bits or the clock.

*Measured* (`scratch/audibility -- kits`, 0035's score of each kit
against 1984, voice by voice): every cell is at least 3.9 dB (1988's
ride); most are over 10, and 1982's kick is 34.8. 1983 (`-- kits 1984`
and `-- kits 1980`, crushing then fading since 0057, its hats the
ROM's since 0058): at least 1.5 dB from 1984 (ride; tambourine 2.2)
and 3.7 from 1980 (rim); its hats 5.3 and 6.7 from 1984's; as 0055 built it, its open hat and crash scored 54–58
against both, their tails cut. 1990: at least 2.8
dB from 1988 (ride; cowbell 3.0) and 5.5 from 1987 (tambourine). By
ear is the user's call (0040).

*The ROM's velocity layers and variants (0045).* Built in 0010 and
0030, then unheard: Velocity → PCM went to the kits (§5) and no kit set
it, and the variants played only above Variation 0. The user
(2026-12-08) took them back: the ROM kits set Velocity → PCM (1982 and
1987 100 %, 1988 60 %); 1980 has no ROM layer and 1984 stays a
fixed-velocity ROM machine. The variants stay Variation's: at VARY 0
every hit is the same (ADR 0001 §8; a kit round-robin switch came and
went the same day). Sensitivity (the voice's
Accent, ADR 0001 §8) scales the spread, and itself moves a softer hit's
strike. Balance's tilt was measured again (§4): the ROM kits' snare,
crash and ride moved by up to 1.5 dB.

### 2. Kits mix, voice by voice

Each voice has a **Kit**: the year its sound comes from, its DAC with
it (a 1982 snare in a 1987 kit keeps its own machine's DAC). A global
**Kit** sets every voice's at once and chooses what isn't a voice's:
reverb and gate, the return's DAC, the bus.

*As built (0042).* The engine's global Kit sets only the kit-wide
controls; each voice's Kit is its own host parameter. So the editor
does "every voice's at once" (the user, 2026-12-08): the header's Kit
(`crates/vxn3/src/kit.rs`, `MachineKit`) opens a list of years, and a
choice, the wheel or Cmd-click (the default kit) sets the global Kit
and all fourteen voices' Kits as one undo step. A voice's own Kit can
then differ. Host automation of the global Kit moves the kit-wide
controls alone.

### 3. The parameter list is the exposed set

What a kit sets is kit data, not parameters: typed, generated and
checked at build time (CLAUDE.md), read by the engine as the voice's
kit says. The parameters are what the faceplate shows, nothing more
(the user, 2026-12-08). No build is public, so the ids that go are
retired: the ledger keeps their lines and never reissues them.

Per voice, provisionally: Kit, Level, Pan, Tune, Decay (all the
voice's layers together), Send, Mute, Solo, and its macros (§4). A
control joins only where the audibility sweep (§5) shows it's heard
across the kits (§5's figures; the user confirmed the set, 2026-12-08,
Drive, Tilt and Transient staying per voice).

*As built (0036, 0037):* the declaration marks a kit's controls
(`.kit()`); a kit names only those, checked at build time, and
`KIT_VALUES` holds each kit's value for every control. A voice's Kit
plays its kit's values through the engine's own setters, so they glide
where the controls do; the machine's Kit does the same for the
kit-wide globals. The DAC's design (Law, Reconstruction, Envelope,
Input Filter) moved from the machine to each voice, with a fixed
reconstruction as a kit's choice (ADR 0001 §5). Decay is ±2 octaves
of every layer's decay time together. The default kit is 1984.
Parameters: 16 globals (Master, Kit, Reverb Mode and Density, Gate
Hold, Sync, Division and Release, Return Level and High-pass, Clip
Drive, Glue Threshold and Makeup, and the snare's macros until 0038)
and 15 a voice: 226, from 578. At 0038 the snare's three gave way to
Degrade: 14 globals, 224.

### 4. A few macros

The user (2026-12-08): both kinds, few of each. The starting point
was about four kit-wide (Age, Room, Punch, Tone) and one or two a
voice. As decided (the user, 2026-12-11): one kit-wide, **Degrade**
(first called Age, renamed by the user, as a DAC's clock doesn't slow
with age), the only one that reaches what a voice's controls can't (Room, Punch and
Tone are the reverb's, the bus's and each voice's chain); and one a
voice, **Character**. The snare's Weight, Crack and Size (0024) fold
into its Character; Size, the send and the gate's hold, is gone.

A macro offsets the kit's values; at 0 the kit plays as voiced.

*Character (0038).* The layers' levels are the kit's, so nothing
exposed reached the hats' metal (the user, 2026-12-08). A body-against-
noise Balance fixed the hats but did nothing on voices with one layer:
kick, toms, rim, cowbell and claves have no noise to speak of, clap and
tambourine no body (the user, 2026-12-08). So each voice has one
macro, Character, bipolar, 0 the kit as voiced, whose action is the
voice's own (`def::Character`), named for it in the host and on the
faceplate:

- **Body/Noise** (hats, crash): below 0 the noise turns down, to
  silence at −1; above 0 the body.
- **Weight/Crack** (snare, 0038): Body/Noise, each end shaped as
  0024's macros were. Toward −1, Weight: the body up to 2 semitones
  lower and a 200 Hz low shelf up to +6 dB; toward +1, Crack: Transient
  up to +0.5 (added to Transient as set, held to its range). Their
  level moves are the balance's. The tilt is solved with the shaping
  in: the snare's moved by −1.0 to −1.8 dB (`tests/balance.rs`), and
  `tests/macros.rs` checks each end against the same moves by hand.
- **Body/PCM** (ride): the same, between body and ROM hit (and its
  noise, with the ROM hit).
- **Sweep** (kick, toms, rim, claves): the body's pitch envelope ±24
  semitones; below no fall, a rise, to 12 semitones.
- **Snap** (clap, tambourine): Snappy ±0.25.
- **Band** (cowbell): its band-pass ±1.5 octaves.

*Measured* (`scratch/audibility -- character`, 0035's score, dB at −1
/ +1, as voiced at 1984): kick 11.7 / 12.3, snare 16.7 / 18.1, rim
10.0 / 18.0, clap 22.7 / 26.8, toms 5.1–5.5 / 11.1–12.5, hats 4.4–4.5 /
3.3–3.6, crash 17.1 / 0.4, ride 10.9 / 2.8, cowbell 8.4 / 10.5, claves
11.4 / 19.0, tambourine 22.5 / 24.7. Crash and ride are lopsided: the
layer Character removes at +1 is the quieter one. A test checks every
voice moves at both ends (`tests/kits.rs`).

*Balance's ends as loud as each other* (the user, 2026-12-08: "full-left
and full-right should be equally loud"). The layers alone differ a lot,
and by kit: measured as momentary loudness (BS.1770, K-weighted, 400 ms,
the loudest over a hit at full velocity), the right end was louder than
the left by up to 17 dB (open hat, 1987) and the ride's by −8 to +14.
So a Balance is the first layer against the rest: the third layer goes
with the second, else a layer neither end touches (the ride's noise in
1980, which has no PCM; the ROM kits' PCM under the hats) sits under
both ends and they can't be evened. Toward each end that end's layers
leaned by half a tilt (until 0059: below), in dB, measured per voice and kit
(`vxn3-engine/src/balance_table.rs`, written by `tests/balance.rs`
under `VXN3_BLESS=1`, solved by the secant method through the chain's
drive); the middle is the kit's. Tilts run from −8 dB (the ride, 1980)
to 29 (the hats on their ROM hit, 1984, 0059); the test holds every
end pair within 0.5 dB.

*Boost, don't cut (0059).* Meeting halfway, a lopsided pair's ends
were both quieter than the kit as voiced: the ROM hats (0059), their
metal 24 dB under, lost 14 dB at +1. Now only the quieter end moves:
its layers rise by the whole tilt, so both ends are as loud as the
louder layer alone, and neither is cut. The tilt is the same number;
only where it's spent changed. Measured at 1984 (`-- character`, −1 /
+1): snare 16.8 / 16.4, crash 8.4 / 0.4 (was 17.1), ride 4.1 / 2.9
(was 10.9 / 2.8), closed hat 28.8 / 0.0, open hat 3.0 / 0.1.

*Every kit (0038, `scratch/audibility -- macros`, −1 / +1):* every
voice clears 1.5 dB at one end or both on every kit but the rim at
1982 and 1990 (0.7–1.2 at both: its ROM hit leaves the body little to
move); Weight/Crack 5.1 to 45.1. Under 1.5 at one end: the hats',
crash's and ride's +1 on the kits with a ROM hit (0.0–0.7: the end
takes away a metal body the kit sets 24 dB under the hit, by design,
0059).

*Degrade (0038).* One knob, 0 to 1, by the kit (beside it on the
faceplate). It works each layer's own machine past its spec, so it
reaches what no voice's control does:

- A layer through the DAC: its converter up to 4 bits coarser
  (`Quantiser::fractional`, a fraction at a time) and its clock up to
  an octave slower (the hit's pitch kept: the hold and a tracking
  reconstruction follow the clock, as Variation's jitter moves them).
  The reverb return's DAC loses the bits too.
- A layer past it, analogue (1980, 1983's drums, Modern): the voice's
  body up to 30 cents off (sharp and flat alternately by voice, so
  neighbours part), wandering up to 10 cents more toward a new point
  every 1.5 s, and hiss riding each analogue layer's envelope up to
  24 dB under it. Degrade has its own PRNG, so Variation's draws don't
  move; at 0 every render is bit for bit as before (the goldens).

*Measured* (`-- macros age`, at 1, dB): 1982 and 1984 2.0–20.3 on
most voices (clap, rim, ride and open hat 0.7–2.8); on every kit with
a DAC the closed hat, crash and tambourine 1.8–27.4, most over 5;
1983's open hat 25.5 already at 0.5 (6 bits to 4, linear). Not heard
on the score: the kick, toms, cowbell and claves at 1987–1990 (0.0–0.4:
8 bits and a 13 kHz clock don't touch them), and 1980 (0.1–1.0).
Tried and dropped: the hit sinking in the converter as it decays (a
step toward envelope first) scored ~0 or broke the hit (56–58 dB on
1983's cymbals); detune to a semitone and hiss to −12 dB left 1980's
clap and tambourine under 1.5, as a lone voice gives the score no pitch
to hear against; Clip Drive at 12 or 24 dB changed nothing that
failed. So Degrade's "audible on every kit" is the user's ear, not the
score: auditioned in REAPER and kept (the user, 2026-12-11).

*Revisited (0073):* the 12-bit kits taken down to 4 bits at full
(4 / 4 / 4 rather than 8 / 4 / 2) scored 0.2–1.2 on the kick, low tom
and cowbell at 1987–1990 against 0.0–0.1, and what Degrade adds there
(`-- residual`, the difference from the voice as voiced) rose only
~4 dB: the kick at 1987 −28 to −24 dB under the hit (above 2 kHz −35
to −29), at 1990 −24 to −20. With *degrade, then envelope* the
oscillator is quantised at full scale, so even 4 bits on a sine leaves
harmonics about 26 dB down whatever the hit: bits are a weak lever on
these voices. That law also quantised 1990's rim to silence as it
decayed (43.3) and made 1983's cymbals gentler (6 bits to 4, not 2).
Heard against the current law and dropped (the user, 2026-12-15): the
law stays a fixed 4 bits, and the kick and toms on 1987–1990 stay
nearly untouched.

### 5. Heard, measured

A control is exposed only if it's heard. The audibility sweep (0035)
renders each voice with each candidate control at its extremes against
its default, on every kit, and scores the change; a control exposed is
one whose change clears a threshold on the voices it's on.

*Measured (0035, `scratch/audibility/RESULTS.md`):* the score is the
worst 20 ms frame's mean third-octave level change, loudness-weighted,
in dB; a level change of g dB scores g, and about 1 dB is the least a
change can be and be heard. Two contexts: as voiced, and every layer
through the DAC at Tune −5.

- **The DAC, as voiced, is silent:** every DAC control scores under
  0.4 dB on every voice, as only the PCM layer goes through it and the
  PCM sits low. Through the DAC: Clock up to 7.4 (hats), Input Filter
  5.5, Pitch 4.8, Bits 2–4 on every voice; Reconstruction 1.2,
  Envelope 1.1, Law 0.3, each layer's DAC switch under 0.9. The DAC is
  heard when a kit is built round it, not as a control on a kit that
  isn't: its controls become the kits' (§1).
- **The chain is heard on every voice:** Drive 9–10, Transient 8–12,
  Tilt 2–6, Accent 2.5–3.8 (at velocity 0.8).
- **The layers are heard, voice by voice:** Snappy (snare, clap, hats,
  tambourine, up to 58), Body Pitch Env (kick, toms, rim, claves,
  12–38), Noise Bursts (snare, rim, clap, closed hat), Body Detune
  (3–5), Noise Resonance (hats, crash, tambourine, 9–12); PCM Hit
  (rim, ride, crash, tambourine). They're a kit's voicing; the most
  telling are the per-voice macros' material (§4).
- **Under 1.5 dB everywhere:** each layer's DAC switch, Law,
  Reconstruction, Envelope, Velocity → PCM (1.2), Return Degrade (0.3),
  Return Law (0), Glue Ratio (1.1), Glue Release (0.7), Bus Mix (1.4).
  Gate Sync and Division need a tempo to score; Snare Size moves only
  the reverb, which the voice sweep leaves out.

*The exposed set* (confirmed by the user, 2026-12-08; threshold 1.5 dB, and only what isn't a kit's
voicing):

- Per voice: Kit, Level, Pan, Tune, Decay, Send, Accent, Drive, Tilt,
  Transient, Variation, Note, Choke, Mute, Solo, and its macros.
- Globals: Master, Kit, Reverb Mode, Reverb Density, Gate Hold, Gate
  Sync, Gate Division, Gate Release, Return Level, Return High-pass,
  Clip Drive, Glue Threshold, Glue Makeup, and Degrade (§4).
- To the kits: every layer control, the DAC (Clock, Bits, Pitch, the
  layers' switches, Law, Reconstruction, Envelope, Input Filter, the
  return's DAC), Velocity → PCM, Pre-gate Compression, Reverb
  Envelope, Accent to Hold, Return Low-pass and Width, Glue Ratio,
  Attack and Release, Bus Mix. Snare Weight and Crack became the
  snare's Character, Size went (0038).

That's 15 a voice before macros: 210, and about 13 globals: under 230
with the macros, from 578.

## Consequences

- The parameter table shrinks from 578 to about 230; a host's list
  becomes readable and automation means something.
- A kit's voicing lives in code. Revoicing a kit changes every preset
  that uses it; before 1.0 that's accepted.
- The engine keeps its generality: the kits drive the same layers, DAC
  and chain. What changes is who sets them.
- The voice pages (0027) are redrawn for the smaller set (0039): a
  panel for the selected voice at the right (ADR 0001 §9, "As built
  (0039, 0041)").
- 0028's kit list (808-ish, 909-ish, …) gives way to the years; its
  by-ear criteria stand, against the kits.

## Open questions

- Whether a voice's Kit should also choose its PCM hit, or the hit stay
  the voice's.
