# ADR 0003: A tape echo, a second send per voice

- **Status:** Accepted
- **Date:** 2026-12-08
- **Scope:** A second effect beside the gated reverb (ADR 0001 §6): its
  send, its kernel, its controls and where it sits on the faceplate.
  Ticket 0043 implements it.

## Context

The voice panel (0041) took the per-voice controls off the mixer
strips, which left room for another knob per strip. The user
(2026-12-08): "I reckon we have space now for a second per-channel
send, to a tape-flavoured delay."

## Decision

### 1. A send per voice, one mono echo

Each voice has an Echo Send (`echo_send`, id 78; 0 by default), after
its level and before its pan, as the reverb's Send is. The sends sum
into one mono bus, through one echo, and its return goes to both sides
at Echo Level before the bus, so the clipper and glue see it with the
voices and the reverb's return. The echo is not gated and isn't keyed
by hits: it runs every block (its cost, below, is small enough not to
need a sleep).

### 2. The kernel: `vxn3_dsp::TapeEcho`

- A delay line read with a Hermite interpolator (`Delay::read_hermite`),
  so a moving read stays smooth. At most 1 s.
- The time glides over 180 ms when changed, as a tape's speed does: the
  repeats already on the tape bend in pitch rather than jump.
- Wow (0.55 Hz, 0.6 % of the time), flutter (6.5 Hz, 0.15 %) and drift
  (low-passed noise, 0.3 %) move the playback head, scaled together by
  Echo Wow.
- The record head saturates: a bounded `tanh`-like curve, its input
  gain Echo Drive (0 to 24 dB) and its output divided by it, so the
  loop's small-signal gain is the feedback whatever the drive. The
  playback is then made up, outside the loop, so a −12 dBFS signal
  returns at unity: drive changes the colour, not the level.

  *Made up* (the user, 2026-12-08: "Echo drive doesn't seem to do
  much"). A full send arrives near 0 dBFS, so the head already squashed
  it, and dividing by the drive made the repeat quieter: at 24 dB its
  energy fell 11 to 13 dB (kick, snare, closed hat), heard as a fader,
  not as saturation. With the makeup, from 0 to 24 dB the repeat's
  energy stays within −3 to +4 dB while its peak falls 10 dB and its
  difference from the clean repeat rises to −1 to −5 dB.
- Feedback (to 0.95 as a parameter) returns from the playback head
  through each pass's losses: a 90 Hz high-pass, against low build-up,
  and a two-pole low-pass, Echo Tone, from 1.5 to 16 kHz.

### 3. The record head runs at 4×

Measured by `scratch/tape` (`RESULTS.md`), the worst folded harmonic
against the fundamental:

| Input | Drive | 1× | 4× |
|---|---:|---:|---:|
| 3331 Hz | 24 dB | −28.4 dB | −109.8 dB |
| 5003 Hz | 24 dB | −21.9 dB | −65.6 dB |
| 7013 Hz | 24 dB | −17.5 dB | −55.9 dB |

At 1× full drive folds a cymbal's upper partials back at −20 dB, and
each repeat folds again. At 4× (`Oversampler4`, its latency taken off
the read) it costs 80 ns per sample against 20, about 0.4 % of a core
at 48 kHz: always 4×.

### 4. Its time, free or synced

Echo Time (20 ms to 1 s, 375 ms by default), or with Echo Sync on,
Echo Division at the host's tempo, as the reverb's hold does, from the
same divisions. Both gained dotted values (the user, 2026-12-08: "Delay
sync needs dotted time values", then "gate needs dotted values too"):
1/32, then 1/16, 1/8, 1/4 and 1/2 each triplet, straight and dotted,
then 1/1. Gate Division's default stays 1/8; Echo Division's is 1/8D,
the tape echo's classic setting. Gate Division's steps moved: a state
saved before keeps its step number, not its length; a synced time past 1 s plays at 1 s. The faceplate's
TIME is one knob over both (`SyncedKnob`).

### 5. On the faceplate

Each mixer strip gains ECHO under REVERB (the reverb's send, renamed
from SEND). The right column's effects section is a page group, `fx`:
its title row holds two tabs, GATED REVERB (page 0, the reverb and its
return as before) and TAPE ECHO (page 1: TIME, SYNC, FEEDBACK, TONE,
WOW, DRIVE, LEVEL and the echo's meter, `meters::ECHO`).

The parameters are new and at the end of the table: Echo Send is the
voices' last (78), the echo's globals 600 to 607.
