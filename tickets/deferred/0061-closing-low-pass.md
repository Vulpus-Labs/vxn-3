---
id: "0061"
title: "The closing low-pass in the DAC"
priority: medium
created: 2026-12-09
epic: E008
depends: ["0060"]
---

## Summary

The filter 0060 designs, built: a low-pass after the voice's DAC whose
cutoff closes as the hit decays, set per voice by its kit.

## Acceptance criteria

- [ ] The kernel in `vxn3-dsp`, written fresh, with its tests: its
      response at the cutoffs 0060 settles, and stable when retuned
      every sample.
- [ ] In `Voice`, on the sum of the degraded layers after the
      reconstruction filter, the layers past the DAC untouched; no
      allocation or lock on the audio thread. Off, it costs nothing
      and every golden is unchanged bit for bit.
- [ ] Its parameters at the end of the voice table (from id 82),
      `.kit()`; `PARAMETERS.md` and `ids.ledger` re-blessed, no line
      removed. On the faceplate only if 0060 says it's heard and
      exposed: then the layout, the Blender bake and the snapshots.
- [ ] Cost measured on a voice with it on, into ADR 0001 §5.

## Deferred (2026-12-09)

0060 found no tail noise for the filter to take out: the kits degrade,
then envelope (ADR 0001 §5, *No closing low-pass*). Reopen if a kit
moves to the envelope first, or if a closing filter is wanted as a tone.
