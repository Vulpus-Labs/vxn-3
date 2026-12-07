---
id: E004
title: "Gated reverb"
status: closed
created: 2026-12-07
---

## Goal

Voices send to a reverb gated by their own triggers, non-linear by default, with a degraded, filtered return.

Decisions: ADR 0001 §6.

## Tickets

| Ticket | What |
|---|---|
| 0016 | Gated reverb: sends, internal key, gate |
| 0017 | Non-linear reverb program |
| 0018 | Plate mode into the gate |
| 0019 | Reverb return: filters, width, degradation |

## Close-out (2026-12-07)

Every ticket closed: 0016, 0017, 0018, 0019. What each built and measured is in its close-out; the decisions as built are in ADR 0001.
