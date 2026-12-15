# ADR 0004: The kick and toms played at a note's pitch

- **Status:** Accepted
- **Date:** 2026-12-08
- **Scope:** How a MIDI note sets the kick's and toms' pitch: the
  channel that carries it, how the pitch is taken, mono hits and glide,
  and the two parameters. Extends ADR 0001 §8 (the note map). Epic E009
  implements it.

## Context

A voice plays at its own pitch, moved by Tune; the note only chooses
the voice (ADR 0001 §8). A tuned kick, the 808 bass of trap and hip-hop,
and melodic toms need the note to set the pitch. The user (2026-12-08):
the kick and the toms.

A first idea gave the kick notes 96–120, played six octaves down (C1–C3).
With three toms as well there is no room: 96–127 is 32 notes, not four
ranges of two octaves, and below the drum map (0–34) some keyboards and
DAWs hide notes. silkscreen hands the engine each note's MIDI channel
(`NoteEvent::On { channel, key, velocity }`), which the note map
ignores today.

## Decision

### 1. A channel per pitched voice

The kick and the three toms each have a **Pitch Channel**: Off or 1–16.
A note-on on that channel plays the voice at the note's own pitch,
whatever the key; a bass line reads at true pitch in the piano roll.
The user's choice (2026-12-08) over a split high range.

- Default: Off on all four (0070, the user, 2026-12-15). Pitching is
  something the player turns on, so the note map plays on every channel
  until they do. Until 0070 the defaults were kick 2, low tom 3, mid
  tom 4, high tom 5; an outside review found a drum part on those
  channels silently left the note map, which the manual had to explain
  twice.
- A note on a channel some voice pitches plays only the voices pitched
  on it; the note map is skipped for it. On any other channel, the note
  map plays as now. Two voices may share a channel; both play, as two
  may share a note.
- The voice's Note still triggers it at its own pitch on every other
  channel, so a drum part and a bass part can share one instance.
- Pitch Channel is a patch-state parameter, as Note is: saved with the
  patch, out of automation.

### 2. The note sets the body's pitch

A pitched hit's body lands on the note: `f = 440 · 2^((key − 69) / 12)`
Hz. The hit takes one ratio, `f` over the pitch the body would have had
(the voice's own pitch, Tune and the kit's Body Tune), and applies it to
the whole hit, as Variation's jitter applies its ratio (ADR 0001 §8): the
noise's cutoff and the PCM layer move with the body, and at Pitch: Clock
the DAC's clock too. Tune and the kit's tuning stop mattering to a
pitched hit's body, so every kit plays in tune; the layers keep their
offsets from the body.

- The pitch envelope falls to the note: the kick's sweep and the toms'
  pitch-envelope amount end on `f`.
- The ratio is held within ±24 semitones of the voice's own pitch,
  Tune's range: the kick (50 Hz) 12.5–200 Hz, the low tom (90 Hz)
  22.5–360 Hz. A note beyond plays at the nearest end. Nothing reaches
  a clock or a resampler rate it can't already.
- Variation's pitch jitter still applies on top; it is 0 by default.
- Velocity, Sensitivity, chokes and the gate's keying apply as to any
  hit. Note-off is ignored, as for every voice.

### 3. Pitched hits are mono

A pitched hit fades every sounding hit of its voice over the choke's
3 ms (ADR 0001 §8), rather than letting the last two ring together: two
bass notes a tone apart beat against each other and muddy the low end.
A hit from the voice's Note keeps the voice's two slots as now. No
switch: a held chord of kicks isn't a use worth a parameter.

### 4. Glide

**Glide**, 0–500 ms, 0 by default: a pitched hit that starts while its
voice still sounds starts at the pitch the sounding hit was heading to
(its note, without its pitch envelope's offset) and slides to its own in
semitones, linearly, over Glide. The pitch envelope sits on top of the
slide. From rest, or at Glide 0, it starts on its own note. At Pitch:
Clock the DAC's clock slides with it.

Glide is automatable.

### 5. Parameters

Two parameters a voice, ids 80 (`pitch_channel`) and 81 (`glide`) in
each voice's block (79 is retired). They're the kick's and the toms'
only: the declaration gains a way to give a parameter to named voices,
checked at build time, rather than declaring 28 dead host parameters on
the other ten. On the faceplate in the voice panel (0041) of those four.

### 6. As built (0052)

- `def::Param::only` names the voices a voice parameter is theirs. Every
  voice keeps a slot for it (the engine's arithmetic is unchanged; a
  voice without it holds its default, Pitch Channel Off), but only the
  named voices have an id, a ledger line and a host parameter. Those
  come after every voice's block, voice by voice (`HOST_EXTRAS`), so
  `Param::index` and `from_index` stay arithmetic and a table read.
  `Voice::has` says which. A voice's default for a parameter it doesn't
  have, an `.only` on a global or on a kit's control, and an unknown
  voice key each fail the build.
- The note map keeps a voice mask per channel beside its mask per
  note; a note-on whose channel has voices plays them pitched and skips
  the note map.
- A pitched tom's second resonator decays four times as fast as its
  first (its per-sample multiplier to the 4th power); a hit from the
  note map keeps them alike. The user (2026-12-08), playing the toms
  as a melody: the second "tends to swamp the pitch". At the kit's
  1.6× and 0.7 it rang as long as the note, a sixth above it; now the
  knock is in the attack and the tail is the note. Chosen over tuning
  it to an octave (more tonal, less a drum) and over turning it down
  (still inharmonic through the tail). Measured (`tests/pitched.rs`,
  low tom, 400 ms decay): over 80 ms the second falls 35.1 dB more
  than the first on a pitched hit, 0 on a note-map hit.
- A pitched hit's ratio is `2^((n − Tune − Body Tune) / 12)`, `n` the
  note in semitones from the voice's own pitch clamped to ±24, taken at
  the strike. The body's pitch is `own · 2^((Tune + Body Tune) / 12)`
  smoothed, so moving Tune while a pitched hit sounds moves it, as it
  moves any hit; the next hit lands on its note again.
- Mono is the choke's own fade (`VoiceState::choke`) on the voice's
  sounding hits; the new hit then takes a free slot as any hit does.
- Glide is an offset in semitones on the slot, stepped a sample; the
  DAC's clock follows it a block (64 samples) at a time. The noise's
  cutoff, now carried further than Variation's ±15 cents, is held below
  0.45 of the host's rate.
- Measured (`tests/pitched.rs`, 48 kHz): the kick at E1 and the low tom
  at A1, Tune +5 and Body Tune −3, settle within 0.02 cents of the note
  on all five kits; notes 127 and 0 play the kick at 200.000 and
  12.500 Hz; A1 to A2 over 200 ms averages 2.98 semitones up 25–75 ms
  in and is on A2 after it. At 96 kHz, G0 on the kick at Pitch: Clock
  puts the 25 kHz clock's first image at 12 225 Hz (−54 dB against the
  tone; −146 dB at 24 976 Hz), at Resample at 24 976 Hz (−60.5; −116 at
  12 225). The kit's cost (`tests/cost.rs`, three runs each against the
  parent): 2,398–2,688 ns a sample against 2,589–2,687: in the noise.
  The goldens didn't move.

## Consequences

- An instance plays drums and an 808 bass, or melodic toms, from one
  MIDI track per channel, at true pitch.
- A channel stops playing the note map only once a voice is set to
  it; by default none is (0070).
- The note map gains a channel table; the cost is a lookup per note.

## Open questions

- ~~Whether a tom's second resonator should keep its ratio to the note
  or be tuned to an interval~~: it keeps the ratio and decays four
  times as fast on a pitched hit (§6).
- Pitch bend on a pitched channel: not now.
