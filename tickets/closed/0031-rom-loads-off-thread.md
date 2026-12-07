---
id: "0031"
title: "The ROM loads on its own thread"
priority: high
created: 2026-12-07
epic: E002
depends: ["0010"]
---

## Summary

Generating the PCM ROM took 0.83 s inside `Drums::new`, on whatever thread the host activated the plugin on, freezing the host. Generate it on a thread of its own instead, and let the engine pick it up, without blocking or allocating on the audio thread, when it's done (ADR 0001 §3).

## Acceptance criteria

- [x] Building the engine doesn't wait for the ROM.
- [x] Hits before it's loaded play without their PCM layers; the same engine plays them after, with no call from the host.
- [x] The audio thread never blocks or allocates for it.

## Close-out (2026-12-07)

- `Rom::load` starts a `vxn3-rom` thread once per process (if none can start, it generates in place, as before); `Drums::new` calls it and returns. `Rom::ready` is `OnceLock::get`, one acquire load: each voice tries it at a hit until it has the ROM, and strikes its PCM layer only then. `Drums::rom_ready` tells the editor.
- `tests/rom_load.rs`, alone in its binary: the engine builds in 0.25 ms against the ROM's 0.81 s (release); a rim hit before is PCM-silent, one after sounds, on the same engine. `no_alloc` still passes.
- Tests and offline renders use `Drums::loaded`, which waits for the ROM first.
