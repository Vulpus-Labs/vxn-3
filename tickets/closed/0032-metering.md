---
id: "0032"
title: "Metering: voices, return, bus in and out, gain reduction"
priority: medium
created: 2026-12-07
epic: E005
depends: ["0020", "0026", "silkscreen 0028"]
---

## Summary

Peak meters on every voice, the reverb return and the bus's input and
output, and gain reduction on the bus: the glue compressor's and the
clipper's (ADR 0001 §7, Metering).

The engine reports, through `Engine::meters` (each a stereo peak over
the block; telemetry keeps the largest until the editor takes it):

| meter | what |
|---|---|
| 0–13 | each voice after its level and pan: what it adds to the bus |
| 14 | the return after Return Level: what it adds to the bus |
| 15 | the bus's input: dry sum plus return, before the clipper |
| 16 | gain reduction, as `1 / gain` (≥ 1, so the largest is the deepest): the clipper's (`abs(drive · x) / abs(tanh(drive · x))`, the louder side) as the left channel, the glue's as the right |

The output after Bus Mix and Master is the plugin's own output, which
silkscreen meters without the engine.

In the editor: `meter.` controls with the default dBFS style for the
voices, return, bus input and output; the reduction meter gets a
widget of vxn-3's own (`EditorState::set_widget`) reading the same
`meter_reading`, drawn from the top down on a 0 to −24 dB scale, its bars labelled CLIP and GLUE.

## Acceptance criteria

- [x] The engine reports meters 0–16 as above, allocating nothing; a test
      per meter against a known signal (a voice's peak with pan hard
      left, the glue's reduction on a steady sine over threshold, the
      clipper's at a known drive).
- [x] Cost measured with every voice sounding, recorded in ADR 0001 §7.
- [x] The faceplate: a stereo meter by each mixer fader and on each
      voice page; one on the return; bus IN, GR (glue and clip, side by
      side) and OUT.
- [x] Snapshots with the harness driving each meter (`engine_meter`),
      the reduction meter included.

## Progress (2026-12-07)

The engine half is in: `vxn3_params::meters`, `Engine::meters` on
`Drums`, peaks kept by each voice, the reverb and the bus; tests in
`vxn3-engine` (`a_voice_alone_meters_what_it_adds_to_the_bus`,
`the_return_meters_the_reverb_it_adds`,
`gain_reduction_reads_one_at_rest`, and the bus's
`its_meters_read_the_glues_reduction_and_the_clippers`, with makeup at
0 and 6 dB, so makeup never reads as reduction). Cost under 10 ns a
sample for the kit (ADR 0001 §7).

A measuring note: in the main checkout's `target/` the kit's cost runs
bimodal, 2.3 or 2.5–2.8 µs a sample, for HEAD's code as much as this
change's; in a fresh checkout's target both hold at 2.3. Compare costs
in clean checkouts, alternating.

The faceplate and the gain-reduction widget waited for 0026's layout to
land in `crates/vxn3`.

## Close-out (2026-12-07)

The editor half: `build.rs` generates each meter's source from the
layout (`meter_sources()`: `MeterSource::Engine(meters::…)` for the
voices, return, bus input and reduction, `MeterSource::Output` for the
bus's output), set in `state()`. `src/gr.rs` is the reduction widget:
two bars, clip and glue, lit from the top in 1 dB segments down to
−24 dB (`segments_light_from_the_top_by_the_db`). `the_meters_show_the_engines`
drives every engine meter and the reduction (2 and 4, so 6 and 12 dB)
and snapshots the mixer at 2x (`meters_2x`).
