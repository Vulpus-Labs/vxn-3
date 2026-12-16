---
id: "0078"
title: "silkscreen 0.7.0: the new editor API"
priority: medium
created: 2026-12-16
depends: ["0077"]
---

## Summary

silkscreen 0.7.0 changes how a plugin declares its editor (silkscreen's
ADR 0001). vxn-3 is the first plugin to move, on a branch against the
unreleased library, so that problems are found before silkscreen tags it.

## Acceptance criteria

- [ ] On a branch, with the `[patch]` section pointing at a sibling
      checkout: `UI` uses the `PluginUi` builder; `state()` becomes an
      `EditorSetup`; the hand-written `editor` function and
      `VERSION` are gone.
- [ ] `Pad` uses `Wrap`, keeping only its press and tooltip.
- [ ] Anything awkward is reported on silkscreen 0053 before its tag.
- [ ] A session and a user preset saved by 0.1.0 load unchanged in a DAW.
- [ ] Tests pass and no snapshot changes; `cargo silkscreen bundle
      --validate` passes.
- [ ] After silkscreen tags 0.7.0: the tag is bumped, `[patch]` commented
      out, and the branch merged.

## Notes

silkscreen 0053 waits for the first five criteria, and the last waits for
silkscreen 0053. Parameter ids and `ids.ledger` must not change.
