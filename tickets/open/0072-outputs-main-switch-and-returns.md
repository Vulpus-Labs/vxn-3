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

- [ ] ADR 0001 §7 updated: the per-voice Main switch, FX to Main and
      the FX port.
- [ ] `def.rs`: the per-voice Main and the global FX to Main appended
      at the end of the table, ids in the ledger; PARAMETERS.md
      re-blessed. Random keeps both (`Rule::Keep`: routing is the
      player's setup).
- [ ] Engine: with FX to Main off, the returns reach the FX port only.
- [ ] Engine: a voice with Main off is summed into its own port only;
      no allocation or locking; the FX port delayed to line up with the
      main output like the voices'.
- [ ] Ports: sixteen stereo outputs, the FX port named and last; the
      VST3 bundle validates.
- [ ] Faceplate: Main in the voice's panel (or strip), FX to Main by
      the effects' outputs; re-baked, snapshots re-blessed.
- [ ] Tests: Main off removes the voice from the main output and leaves
      its own output unchanged; the FX port carries the effects only;
      FX to Main off removes them from the main output and leaves the
      FX port unchanged.
- [ ] Manual chapter 9 rewritten around the two common setups.
