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

- Defaults: kick 2, low tom 3, mid tom 4, high tom 5. Channel 10, the
  General MIDI drum channel, is left alone, so a GM part sent there
  still plays the note map.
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

## Consequences

- An instance plays drums and an 808 bass, or melodic toms, from one
  MIDI track per channel, at true pitch.
- Channels 2–5 stop playing the note map by default. A part that sent
  drums on those channels needs the voice's Pitch Channel set to Off.
- The note map gains a channel table; the cost is a lookup per note.

## Open questions

- Whether a tom's second resonator (Body Detune) should keep its ratio
  to the note or be tuned to an interval: settle by ear (0052).
- Pitch bend on a pitched channel: not now.
