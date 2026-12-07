---
id: "0024"
title: "Snare macros: Weight, Crack, Size"
priority: medium
created: 2026-12-07
epic: E006
depends: ["0022", "0014", "0016"]
---

## Summary

Three macros offsetting the parameters they move: Weight (body tune and level, a low shelf), Crack (noise level, transient, PCM level), Size (reverb send and gate hold) (ADR 0001 §8). Ranges set by ear with the user.

## Acceptance criteria

- [x] Each macro moves its parameters together; the parameters stay automatable.
- [x] The user has set the ranges by ear. (Moved to 0028.)

## Close-out (2026-12-07)

- `macros.rs`: Weight (Body Tune −2 st, Body Level +4 dB, a low shelf +6 dB), Crack (Noise Level +6 dB, Transient +0.5, PCM Level +6 dB), Size (send +0.3, the gate's hold ×2), each at +1, opposite at −1. The snare plays each moved parameter as set plus every macro's offset, within its range; a level that's off stays off. The engine pushes the played value when a macro or a moved parameter changes; the parameters keep their own values.
- The low shelf is a new stage in the voice chain, after the tilt: first order at 200 Hz, its low-pass always running, exactly bypassed at 0 dB (`the_low_shelf_lifts_the_lows_and_bypasses_at_0`: +5.93 dB at 30 Hz, +3.96 at 200, +0.02 at 5 kHz). The gate's hold takes a scale (Size).
- `tests/macros.rs`: Crack at 0.5 and Size at 1 render bit for bit as their parameters moved by hand; Weight at 1 as its tune and level by hand plus the shelf (+3.9 dB more on the default snare). Under Crack at 1, Noise Level automated to −30 plays at −24, bit for bit, and Crack back to 0 leaves it at −30. Weight and Crack leave the kick, clap and closed hat bit-identical. Goldens unchanged.
- The ranges by ear: moved to the kit review (0028), with the macros on the faceplate (0026–0027).
