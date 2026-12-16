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

- [x] `content/products/vxn-3/` and `content/manuals/vxn-3/` written,
      the faceplate image from the current render, the videos embedded.
- [x] `hugo` builds clean; every download link fetches.
- [x] The user has approved the pages; the site deployed.

## Progress (2026-12-12)

- The manual is on the site: `content/manuals/vxn-3/` (the 0.1.0 PDF,
  built with `VXN3_VERSION=0.1.0 manual/build.sh`, and the hardware
  render as its cover, `faceplate.py -- --view top`). The render's
  displays now show their defaults (the kick's pitch channel 2, not
  1984).

## Progress (2026-12-15)

- Both faceplate images re-rendered after 0070–0075: the manual's
  cover (`faceplate.py -- --view top`) and the product page's (the
  editor at 2×, `cargo test -p vxn3 --test editor manual_figures --
  --ignored`, `target/manual/figures/page0.png`). The hardware render's
  pitch channel now shows OFF and the TO MAIN keys are lit, as their
  defaults; it shows the group colours, the FX tabs and PLAY.
- The manual PDF rebuilt for 0070–0075 (`VXN3_VERSION=0.1.0
  manual/build.sh`) and copied in. Neither it nor the images are
  committed in the site yet.

## Progress (2026-12-16)

- The product page live (vulpus-labs-site e2fc7f2, draft off), with the
  pitch line corrected for 0070 and the effects' output and To Main
  named; the manual and its cover current (753e4f4). `hugo` builds
  clean; the six zips, `SHA256SUMS` and the manual PDF answer 200 from
  the built page's links; https://vulpuslabs.com/products/vxn-3/ is up.
- Left: the videos (not yet on the page).

## Close-out (2026-12-16)

The reel (16:9, rebuilt against 0.1.0) is on YouTube and embedded under
the product page's hero (vulpus-labs-site d2e034c): a product's
`video` key holds the YouTube id. Checked on the live page.
