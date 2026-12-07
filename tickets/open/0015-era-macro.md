---
id: "0015"
title: "The Era macro"
priority: high
created: 2026-12-07
epic: E003
depends: ["0014"]
---

## Summary

One macro moving clock rate, bit depth and filter order together from clean to early digital, offsetting the individual parameters (ADR 0001 §5). The path between is set by ear with the user.

## Acceptance criteria

- [ ] Era at 0 is the parameters as set; at 1, the agreed early-digital settings.
- [ ] The user has set the path by ear.
