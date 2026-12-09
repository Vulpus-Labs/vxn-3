---
id: "0058"
title: "A hi-hat in the ROM, and 1983's hats on it"
priority: medium
created: 2026-12-09
epic: E008
depends: ["0057"]
---

## Summary

The TR-909's hats were recordings of real cymbals (a 14" Paiste Sound
Edge over a 14" A. Zildjian New Beat, sampled by Atsushi Hoshiai:
Attack Magazine's interview), decaying inside its 6-bit ROM, the VCA
fading them after. vxn-3's 1983 hats are synthesised at a steady level
and faded after the DAC (0057), so 6 bits does nothing to them. The ROM
gains a generated hi-hat, its own decay stored with it like the crash's
and ride's, and the 1983 kit plays its open and closed hats from it, the
closed hat cut short by PCM Decay as the 909 cut its hat with the VCA.
The user (2026-12-09): "yes, write the ticket and go ahead".

## Acceptance criteria

- [x] A ninth hit, Hat, at the end of the ROM and of PCM Hit: two
      mismatched plates' inharmonic partials and a wash, ringing about
      a second when open; three velocity layers, brighter when harder;
      four variants. The other hits unchanged, sample for sample.
- [x] The ROM's tests hold for it (its fold floor measured); its hash
      and size updated.
- [x] 1983's open and closed hats play it through the 6-bit DAC, their
      body and noise out.
- [x] Scored: 8 → 6 on 1983's hats (`-- bits`), and the kit against
      1984 and 1980 (`-- kits`); Balance's table re-blessed.
- [x] ADR 0001 §3 (the ROM) and ADR 0002 §1 (1983) updated.

## Close-out (2026-12-09)

- `rom.rs`: hit 8, Hat, after Jingle; PCM Hit gains "Hat" at its end.
  The ROM's first 3 799 668 samples hash as before (5a156a2a25358e5d):
  the other hits are unchanged. Middle layer −2.5 dB above 4 kHz, its
  fold ratio −9.6 dB (floor −12). ROM 18.2 MB (was 15.2), generated in
  1.33 s.
- 1983's hats: the ROM's hat through the 6-bit DAC, body and noise at
  −60 (off); open hat PCM Decay 1.5 s, closed 60 ms. 8 → 6 on the open
  hat 2.7 dB, closed 0.1. The kit's hats score 5.3 and 6.7 dB from
  1984's.
- Deviation: Balance, body against noise, has nothing to move on
  1983's hats. `tests/balance.rs` now leaves the tilt 0 where neither
  layer sounds (the secant had run to 175 dB on silence).
- Other kits' hats stay synthesised; the LM-1's and `LinnDrum`'s were
  recordings too, if 1982 and 1984 want it.
