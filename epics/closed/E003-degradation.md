---
id: E003
title: "Degradation: the modelled DAC, per layer"
status: closed
created: 2026-12-07
---

## Goal

Every layer can be degraded: resampled at a clock that tracks tune, quantised, reconstructed, before or after its envelope; Era moves it all.

Decisions: ADR 0001 §5.

## Tickets

| Ticket | What |
|---|---|
| 0012 | Degradation: zero-order hold with BLEP residuals |
| 0013 | Degradation: input filter, quantiser, reconstruction |
| 0014 | Degradation: the voice clock tracks tune; per-layer switches |
| 0015 | The Era macro |

## Close-out (2026-12-07)

Every ticket closed: 0012, 0013, 0014, 0015. What each built and measured is in its close-out; the decisions as built are in ADR 0001.
