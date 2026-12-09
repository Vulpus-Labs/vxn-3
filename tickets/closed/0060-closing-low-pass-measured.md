---
id: "0060"
title: "The closing low-pass: sources and a measurement"
priority: medium
created: 2026-12-09
epic: E008
depends: ["0059"]
---

## Summary

Some of the ROM machines that vxn-3's kits stand for put a low-pass
filter after the DAC that closed as the hit decayed. It took the
quantising noise out of the tail, where the hit had nothing left up
there to cover it. vxn-3's DAC has only a fixed or clock-tracking
reconstruction filter (ADR 0001 §5), so its 8-bit tails keep their top.

What 0057 found, from forum and magazine sources only:

- LM-1 and `LinnDrum`: kick, toms and congas through a 4-pole low-pass
  with no resonance (a CEM3320 on the tom/conga card, per a Gearspace
  post citing the service manual), sweeping down to remove the 8-bit
  noise.
- SP-1200: outputs 1–2 through an SSM2044 low-pass that starts open and
  closes over about 200 ms, most heard on kicks and bass; outputs 3–6
  fixed low-passes; 7–8 none.

This ticket settles what to build before it's built (CLAUDE.md: measure
DSP before designing it).

## Acceptance criteria

- [x] The sources checked against the service manuals or schematics
      where they can be found: each machine's filter (poles, chip),
      what drives its cutoff (the voice's envelope, a separate
      envelope, a fixed sweep), its range and its time, and which
      voices or outputs had it. What can't be found is said so.
- [x] A scratch harness (`scratch/`) renders the 1982, 1984 and 1987
      kits' kick and toms (and 1987's snare) with and without a
      candidate closing filter, and scores the difference with 0035's
      score. The candidates: cutoff following the loudest slot's
      envelope, and a sweep in time from the strike; 2 and 4 poles.
- [x] Cost measured: ns a sample for a voice with the filter retuned
      every sample, against the reconstruction's 12 ns (ADR 0001 §5).
- [x] The design written into ADR 0001 §5 (or a new ADR if it grows):
      where the filter sits in the chain (after the reconstruction,
      before the voice chain), what drives it, the controls a kit sets,
      and whether a player sees any of them (ADR 0002 §3: only what's
      heard is exposed). Put to the user before 0061 starts.

## Close-out (2026-12-09)

The sources are Linn's LM-1 service manual and `LinnDrum` service
notes, and E-mu's SP-1200 owner's and service manuals; the findings
are in ADR 0001 §5. The filter was 4-pole with no resonance. It was
opened at the strike and closed by a fixed RC (τ ≈ 100 ms), not by
the voice's envelope. No source gives the cutoffs in Hz.

The measurement is in `scratch/audibility -- closing` and `CLOSING.md`.
Because the kits degrade, then envelope, they make no tail noise for
the filter to remove. Set low enough to be heard, it acts as a tone
control instead. The design was put to the user, who decided not to
build it. 0061 and 0062 are deferred.
