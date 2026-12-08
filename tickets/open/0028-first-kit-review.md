---
id: "0028"
title: "A factory kit, and the first listening review"
priority: medium
created: 2026-12-07
epic: E007
depends: ["0027", "0020", "0015", "0024", "0033", "0040"]
---

## Summary

The by-ear review of the kits. The kits themselves are now ADR 0002's, by year, voiced in 0040 (the user, 2026-12-08), which takes over this ticket's first list (808-ish, 909-ish, 707-ish, LinnDrum-ish). The criteria below stand, heard against those kits.

## Acceptance criteria

- [ ] The kits load and play.
- [ ] The user has played the draft; follow-ups are tickets.
- [ ] Variation jitter ranges at 100 % set by ear (starting point ±15 cents, ±5 % decay, ±2 % clock) and per-voice Variation defaults for hats, ride and tambourine settled; ADR 0001 §8 updated (from 0030).
- [ ] The gate by ear: the pre-gate compressor's curve (threshold −40 dBFS, 5:1 and 16 dB makeup at 1), the 1 ms opening ramp, and the default sends and Return Level against the dry kit; ADR 0001 §6 updated (from 0016).
- [ ] Accent by ear: its spans (18 dB level, 12 dB more on the noise, Transient −1 and drive to 0 at full softness), each voice's depth, whether soft hits should pull Transient below its setting, and Accent to Hold's halving; ADR 0001 §8 updated (from 0022).
- [ ] The non-linear program by ear: Density's range (12–64 taps, diffusion 0.45–0.7), Rising's −20 dB floor, its level against the old units', and whether Density and Envelope should move while the gate is open; ADR 0001 §6 updated (from 0017).
- [ ] The plate by ear: Density's decay range (0.5–0.9), the paper's damping (0.0005, nearly none) and bandwidth for a gated plate, its modulation, and its level against the non-linear program's; ADR 0001 §6 updated (from 0018).
- [ ] The return by ear: its DAC's defaults (12 bits, 24 kHz, 4-pole reconstruction) and the filters' defaults; ADR 0001 §6 updated (from 0019).
- [ ] The bus by ear: tanh's ceiling at 0 dBFS and whether Clip Drive needs a makeup or a ceiling of its own, the glue's defaults (−12 dB, 2:1, 10/200 ms, active at Bus Mix 1), and whether 97 samples' latency is acceptable to play live; ADR 0001 §7 updated (from 0020).
- [ ] The snare macros' ranges by ear (a first guess at ±1: Weight −2 st, +4 dB, a +6 dB shelf at 200 Hz; Crack +6 dB noise and PCM, +0.5 transient; Size +0.3 send, the hold ×2), and whether Size should scale the kit's hold or the snare's alone; ADR 0001 §8 updated (from 0024).
