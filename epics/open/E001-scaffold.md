---
id: E001
title: "Scaffold: workspace, parameter table, engine skeleton, plugin"
status: open
created: 2026-12-07
---

## Goal

The workspace builds, tests and lints from a clean clone, in CI on three platforms; the plugin loads in REAPER and plays silent voices from the note map; the cost of the degradation stage is measured before anything is built on it.

Decisions: ADR 0001 §1, §2, §10.

## Tickets

| Ticket | What |
|---|---|
| 0001 | Scaffold the workspace |
| 0002 | The parameter table |
| 0003 | Engine skeleton: note map, voices, slots |
| 0004 | Measure the degradation stage before building it |
| 0029 | vxn3-dsp: the kernels the engine builds on |
