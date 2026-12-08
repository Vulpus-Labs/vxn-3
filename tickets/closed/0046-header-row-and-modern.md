---
id: "0046"
title: "The header in one row, the machine in the bus, and MODERN"
priority: medium
created: 2026-12-08
epic: E007
depends: ["0044"]
---

## Summary

The user (2026-12-08): "Global kit selection and master volume can move
to the bottom right; buttons below the preset selection bar can move
alongside it. Subtitle moves alongside title. Add a \"modern\" button
that removes all DAC colour."

## Acceptance criteria

- [x] Title and subtitle in one row; the preset actions beside the
      preset name; the header 24 px shorter.
- [x] Kit and Master in the BUS section's second row, with MODERN.
- [x] Modern, a global (id 501): every layer and the return past their
      DACs while on; off, the kit's switches again.
- [x] Tests: Modern bit-identical to every DAC switch off, and back;
      the button latches it.

## Close-out (2026-12-08)

The room the header gave went to the faders (164 px). Modern doesn't
touch the kit's DAC values, only bypasses them, so turning it off
restores the kit exactly. ADR 0001 §9.

Then (the user, 2026-12-08): the Kit's list opened under the field, off
the bottom of the window. It opens above it when there's no room
below (`kit::kit_list`); a snapshot shows it open.
