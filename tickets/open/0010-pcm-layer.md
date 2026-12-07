---
id: "0010"
title: "PCM layer: a generated ROM, played at tune"
priority: high
created: 2026-12-07
epic: E002
depends: ["0003"]
---

## Summary

A tiny ROM of hits generated at load from fixed seeds (snare, rim, clap, tom, crash, ride and jingle hits, 48 kHz, full quality), off the audio thread into fixed buffers. A voice plays its chosen hit with band-limited interpolation at a rate set by tune (ADR 0001 §3).

## Acceptance criteria

- [ ] The ROM is identical on every load (hashed in a test).
- [ ] Playback at ±24 semitones with aliasing below −80 dB (measured), before degradation.
- [ ] No allocation on the audio thread.
