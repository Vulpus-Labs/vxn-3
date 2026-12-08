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
for a technology, chosen whole. A first set, to be voiced by ear (0040):

| Kit | The machine it stands for |
|---|---|
| 1980 | Analogue: synthesised layers only, no DAC |
| 1982 | An early ROM machine: 8-bit µ-law, 25–28 kHz, Pitch: Clock, a fixed reconstruction filter |
| 1984 | A ROM machine at 35 kHz, 8-bit, and the gated room of its records |
| 1987 | A 12-bit sampler at 26.04 kHz, Pitch: Resample (0034's sampler read) |
| 1988 | A 12-bit sampler at 40 kHz |

The fixed reconstruction filter (0033's loss, 0034's third candidate)
is a kit's design choice, not a control.

### 2. Kits mix, voice by voice

Each voice has a **Kit**: the year its sound comes from, its DAC with
it (a 1982 snare in a 1987 kit keeps its own machine's DAC). A global
**Kit** sets every voice's at once and chooses what isn't a voice's:
reverb and gate, the return's DAC, the bus.

### 3. The parameter list is the exposed set

What a kit sets is kit data, not parameters: typed, generated and
checked at build time (CLAUDE.md), read by the engine as the voice's
kit says. The parameters are what the faceplate shows, nothing more
(the user, 2026-12-08). No build is public, so the ids that go are
retired: the ledger keeps their lines and never reissues them.

Per voice, provisionally: Kit, Level, Pan, Tune, Decay (all the
voice's layers together), Send, Mute, Solo, and its macros (§4). A
control joins only where the audibility sweep (§5) shows it's heard
across the kits.

### 4. A few macros (provisional)

The user hasn't chosen; the starting point is both kinds, few of each:

- Kit-wide, about four: **Age** (how hard the kit's DAC works, within
  its own machine), **Room** (gate and reverb), **Punch** (transient
  and bus), **Tone** (tilt).
- Per voice, one or two, as the snare's Weight, Crack and Size (0024)
  are.

A macro offsets the kit's values, as 0024's do; at 0 the kit plays as
voiced.

### 5. Heard, measured

A control is exposed only if it's heard. The audibility sweep (0035)
renders each voice with each candidate control at its extremes against
its default, on every kit, and scores the change; a control exposed is
one whose change clears a threshold on the voices it's on. The figures
go here.

## Consequences

- The parameter table shrinks from 578 to well under 200; a host's list
  becomes readable and automation means something.
- A kit's voicing lives in code. Revoicing a kit changes every preset
  that uses it; before 1.0 that's accepted.
- The engine keeps its generality: the kits drive the same layers, DAC
  and chain. What changes is who sets them.
- The voice pages (0027) are redrawn for the smaller set (0039).
- 0028's kit list (808-ish, 909-ish, …) gives way to the years; its
  by-ear criteria stand, against the kits.

## Open questions

- The macros, kit-wide and per voice (§4).
- The kits' years and count (§1).
- Whether a voice's Kit should also choose its PCM hit, or the hit stay
  the voice's.
