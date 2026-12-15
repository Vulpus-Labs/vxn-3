---
id: "0072"
title: "Outputs: a voice taken out of the main mix, and an effects return"
priority: high
created: 2026-12-15
epic: E010
depends: []
---

## Summary

A voice's output is a copy (ADR 0001 §7), so the usual multi-out setup
(kick on its own, the rest through the bus) can't be done, and using
only the voices' outputs loses the gated reverb and echo, which have no
output of their own. From an outside review (2026-12-15). Must land
before the first public build, since it adds parameters and changes the
output ports.

Proposal, to settle in ADR 0001 §7:

- Per voice, a **Main** switch (default on). Off: the voice leaves the
  main mix and the bus and plays only on its own output. Its reverb and
  echo sends still feed the effects.
- A stereo **FX** output after the voices': exactly what the reverb and
  echo add to the bus's input (`reverb.render` and `echo.render` in
  `Drums::render`), so after the return's DAC, gate, Return High-pass,
  Return Level and Echo Level; not through the clipper, glue or Master;
  delayed by the bus's latency like the voices' outputs. The returns
  render into their own buffer, are copied to the port and then added
  to the bus input as now. The glue's ducking of the reverb under the
  drums is lost on separate outputs; the manual says so.
- A global **FX to Main** switch (default on), the effects' counterpart
  of a voice's Main (the user, 2026-12-15). Off: the returns leave the
  bus input and play only on the FX output. With every voice's Main
  and FX to Main off, the main output is silent and every part has its
  own output.

## Acceptance criteria

- [x] ADR 0001 §7 updated: the per-voice Main switch, FX to Main and
      the FX port.
- [x] `def.rs`: the per-voice Main and the global FX to Main appended
      at the end of the table, ids in the ledger; PARAMETERS.md
      re-blessed. Random keeps both (`Rule::Keep`: routing is the
      player's setup).
- [x] Engine: with FX to Main off, the returns reach the FX port only.
- [x] Engine: a voice with Main off is summed into its own port only;
      no allocation or locking; the FX port delayed to line up with the
      main output like the voices'.
- [x] Ports: sixteen stereo outputs, the FX port named and last; the
      VST3 bundle validates.
- [x] Faceplate: Main in the voice's panel (or strip), FX to Main by
      the effects' outputs; re-baked, snapshots re-blessed.
- [x] Tests: Main off removes the voice from the main output and leaves
      its own output unchanged; the FX port carries the effects only;
      FX to Main off removes them from the main output and leaves the
      FX port unchanged.
- [x] Manual chapter 9 rewritten around the two common setups.

## Close-out (2026-12-15)

- Parameters: per voice `main`, "To Main", offset 82; global `fx_main`,
  "FX to Main", id 2. Both toggles, on by default, patch state (not
  automated). Ledger +15 lines.
- Engine (`Drums::render`): a voice renders alone when it is apart or
  To Main is off, and joins the main sum only with To Main on. The
  reverb and echo render into `fx` each block; it goes to the FX pair
  through its own bus-latency delay (`write_pair`, shared with the
  voices') and, with FX to Main on, into the sum before the bus.
  `OUTPUT_CHANNELS` 32; the plugin's ports end in "FX", with a
  compile-time check that ports and channels agree.
- `tests/outputs.rs`: the main output is voices plus effects; To Main
  off leaves the voice's own output (and the others') bit for bit and
  takes it out of the main; it still feeds the reverb; FX to Main off
  leaves the FX pair bit for bit and takes the effects out of the main;
  everything off, the main output is silent. The existing bit-for-bit
  test (main pair alone against all ports) still holds.
- Random keeps both switches (`Rule::Keep`).
- Faceplate: TO MAIN at the end of the voice panel's last row; TO MAIN
  at the bottom left of both effects pages (`fx_main_0`, `fx_main_1`).
  Re-baked (no overlaps), snapshots and the factory bank re-blessed.
- Cost: within noise (ADR 0001 §7). VST3 validator: 47 passed, 16
  output buses.
- Manual: chapter 9 rewritten (the FX output, To Main, three setups);
  chapters 1 and 3 mention them.
