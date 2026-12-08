---
id: "0033"
title: "The DAC as a machine's controls, not its configuration space"
priority: high
created: 2026-12-08
epic: E007
depends: ["0027"]
---

## Summary

The degradation stage exposes 20 parameters a voice (280 across the
kit), most inaudible outside narrow settings (the user, 2026-12-08):
noise bits, law and envelope position (quantised white noise is white
noise), body law and input filter, reconstruction cutoff (heard only
with tracking off). A real machine had one DAC design; what changed
per voice was the clock and which sounds went through it. Cut the
surface to that, before 0028 sets defaults on controls that go.

No build is public (no tags), so ids are retired, not kept: the
ledger keeps their lines and never reissues them.

## Decision (the user, 2026-12-08)

Per voice, six controls, all switched:

- **Bits:** 12 / 8 / 4. The return's Bits too (the user, 2026-12-08). Only depths audibly different from each other.
  12 is near clean (≈74 dB SNR); clean is a layer's DAC off.
- **Clock:** a stepped dial of real machines' rates (below).
- **Pitch:** Clock / Resample. Replaces continuous Track (0 or 1; in
  between was a blend no machine had). Clock: Tune moves the DAC clock,
  grain and images move with pitch (707, LinnDrum). Resample: the clock
  is fixed and the hit is resampled before it (a sampler).
- **Body DAC, Noise DAC, PCM DAC:** each layer through the DAC or clean.

Global, one DAC design for the machine:

- **Law:** Linear / µ-law.
- **Reconstruction:** Off / 2 / 4 / 6-pole, always tracking the clock.
- **Envelope position:** degrade, then envelope / envelope, then degrade.
- **Input filter** amount.

Removed: per-layer bits, law, input filter, envelope position;
Reconstruction Tracks Clock; Reconstruction Cutoff; continuous Track;
**Era** (the switches are the affordance; a continuous macro over
detents would jump). Lost with fixed cutoff: the ringing top of a
pitched-down hit under a fixed filter (ADR 0001 §5); restore as a
global toggle if 0028 misses it.

### Clock positions

Labelled by rate only on the faceplate (original art, no product
names). Sources checked 2026-12-08:

| Rate | Machine | Source | Note |
|---:|---|---|---|
| 25 kHz | Roland TR-707 (8-bit; crash and ride 6-bit) | Roland's TR-707 software page; Wikipedia | |
| 26.04 kHz | E-mu SP-12 / SP-1200 (12-bit linear) | Wikipedia; Rossum Electro (reissue) | |
| 28 kHz | Linn LM-1 (8-bit) | soundprogramming.net; Guitar Center | |
| 35 kHz | LinnDrum (8-bit, companding per forum only) | Guitar Center; Wikipedia gives 28–35 kHz | |
| 40 kHz | Akai MPC60 (12-bit) | Attack Magazine; vintagesynth.com; sequencer.de | confirmed 2026-12-08 |

Not found: Oberheim DMX, E-mu Drumulator. Add if sourced. Whether the
dial wants a lower position (below 25 kHz) for grit at Tune 0 is for
0028's ears; with Pitch at Clock, tuning down already lowers it.

## Acceptance criteria

- [x] `def.rs`: per voice Bits, Clock (stepped), Pitch, Body/Noise/PCM
      DAC; globals Law, Reconstruction, Envelope position, Input filter;
      the rest and Era removed. Ledger and `PARAMETERS.md` re-blessed;
      retired ids' lines kept.
- [x] Engine maps the new controls onto the stage; kernels may stay
      per-layer internally. Goldens updated where defaults moved, the
      diffs explained.
- [x] Faceplate: the DAC section redrawn for six switched controls a
      voice and the global DAC block; snapshots re-blessed and inspected.
- [x] Presets from 0027 that set removed parameters rewritten.
- [x] MPC60's 40 kHz confirmed from a second source or dropped.
- [x] ADR 0001 §5 (per-voice and per-layer controls, Era, the clock
      table with its sources) and §8 updated; 0028's Era criterion
      dropped.

## Close-out (2026-12-08)

- `def.rs`: per voice Clock (`dac_clock`, 67), Bits (`dac_bits`, 68),
  Pitch (`pitch`, 69); Body/Noise/PCM DAC keep their ids (45, 50, 55),
  renamed. Globals DAC Law, Reconstruction, Envelope, Input Filter
  (400–403); Return Bits as `return_dac_bits` (118). Retired: Clock,
  Track, Recon, Recon Tracks, Recon Cutoff, the twelve per-layer
  settings, Era (303), the old Return Bits (116). 771 parameters to
  578. The ledger only grew. The rates and depths are `def::DAC_CLOCKS`
  and `def::DAC_BITS`, checked against the labels (`tests/typed.rs`).
- Engine: `dac::{clock, poles, quantiser}`; a voice has one quantiser
  for its layers; `VoiceState::set_dac` takes the machine's globals.
  Kernels unchanged. `tests/clock.rs` rewritten for Pitch and the three
  depths; Era's tests gone; the return's SNR test reads 4 against 8
  bits with 12 as reference.
- Goldens: kick, toms, hats, cowbell and claves unchanged (PCM off).
  Snare, rim, clap, crash, ride and tambourine moved, their PCM's
  default clock 48 → 25 kHz: difference −38 dB (snare) to −11 dB
  (tambourine), −3 dB on the ride, where the PCM leads; their share
  above 11.25 kHz within 0.3 dB, since noise and body pass the DAC by
  default. Re-blessed; to be heard at 0028.
- Faceplate: the layers' DAC boxes gone; a DAC section per voice page
  with the machine's four boxed as *every voice*; Era gone from the
  header; Pitch's legends CLK / SMP. The voice's OUT meter now starts
  below the voice section's second row: full height, it overlapped the
  mixer's knobs and, apparently repainting while its page was hidden, left their
  anti-aliased edges a level off on the mixer page (4 pixels; a
  silkscreen issue, worth a ticket there).
- Cost: 2.2 µs a sample for the worst-case kit, within the ±15 %
  spread of 0011's 2.0.
- ADR 0001 §5, §6, §9 and §10 updated; 0028's Era criteria were dropped
  when this ticket was written.
