---
id: "0062"
title: "The kits that had a closing low-pass use it"
priority: medium
created: 2026-12-09
epic: E008
depends: ["0061"]
---

## Summary

The kits whose machines had the filter turn it on for the voices those
machines filtered: 1982 (LM-1) and 1984 (`LinnDrum`) on the kick and
toms, 1987 (SP-1200) on the voices its outputs 1–2 usually carried,
as 0060 found them.

## Acceptance criteria

- [ ] Voiced in `def::KITS` from 0060's findings; the other kits and
      voices unchanged.
- [ ] Scored: each changed voice against the same kit without the
      filter, and the kits against each other (`scratch/audibility --
      kits`); Balance's table re-blessed; moved goldens (1984 is the
      default kit) checked and re-blessed.
- [ ] ADR 0002 §1 updated for each kit.
- [ ] Plugin rebuilt and installed for the user to play.

## Deferred (2026-12-09)

0060 found no tail noise for the filter to take out: the kits degrade,
then envelope (ADR 0001 §5, *No closing low-pass*). Reopen if a kit
moves to the envelope first, or if a closing filter is wanted as a tone.
