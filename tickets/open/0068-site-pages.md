---
id: "0068"
title: "vxn-3's pages on vulpuslabs.com"
priority: high
created: 2026-12-11
epic: E010
depends: ["0066", "0067"]
---

## Summary

In vulpus-labs-site: a product page for vxn-3 (free beta, CLAP and
VST3, the six downloads and their checksums, the faceplate, the
videos), and a manual page with the PDF, as the other products have.

## Acceptance criteria

- [ ] `content/products/vxn-3/` and `content/manuals/vxn-3/` written,
      the faceplate image from the current render, the videos embedded.
- [ ] `hugo` builds clean; every download link fetches.
- [ ] The user has approved the pages; the site deployed.

## Progress (2026-12-12)

- The manual is on the site: `content/manuals/vxn-3/` (the 0.1.0 PDF,
  built with `VXN3_VERSION=0.1.0 manual/build.sh`, and the hardware
  render as its cover, `faceplate.py -- --view top`). The render's
  displays now show their defaults (the kick's pitch channel 2, not
  1984).
