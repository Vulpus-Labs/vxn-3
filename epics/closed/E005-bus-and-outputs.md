---
id: E005
title: "Bus and outputs"
status: closed
created: 2026-12-07
---

## Goal

The dry sum and the return go through the clipper and glue compressor; each voice also has its own output; every voice, the return and the bus are metered.

Decisions: ADR 0001 §7.

## Tickets

| Ticket | What |
|---|---|
| 0020 | Bus: clipper, glue compressor, mix |
| 0021 | Multi-out per voice |
| 0032 | Metering: voices, return, bus in and out, gain reduction |
| 0043 | A tape echo, a second send per voice (ADR 0003) |

## Close-out (2026-12-09)

Every ticket is closed. 0021 brought multi-out, through silkscreen 0027 (v0.5.2).
