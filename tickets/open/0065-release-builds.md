---
id: "0065"
title: "Release builds for every platform, from a tag"
priority: high
created: 2026-12-11
epic: E010
depends: []
---

## Summary

A workflow that, on a `v*` tag, builds the CLAP and VST3 with
`cargo silkscreen bundle vxn3-plugin --vst3 --validate`: macOS with
`--universal --notarize` (a Developer ID from the repository's
secrets), Windows x64 and Linux x64; checks each; zips each with its
notices; and drafts a GitHub release holding the zips and a
`SHA256SUMS`. A manual run builds the same without a release, to prove
packaging before tagging. CI's silkscreen tool moves to the tag
`Cargo.toml` pins.

## Acceptance criteria

- [ ] `workflow_dispatch` builds all six bundles and uploads them as
      artifacts.
- [ ] macOS: both bundles universal (arm64 and x86_64 slices), signed,
      sealed, notarized and stapled; checked with `codesign --verify`
      and `spctl`.
- [ ] Every VST3 checked to hold the engine (the plugin's id in the
      binary), not only to link; every bundle through Steinberg's
      validator or clap-validator.
- [ ] Each zip carries the licence and third-party notices (CLAP,
      clap-wrapper, the VST3 SDK and Steinberg's trademark line).
- [ ] A `v*` tag drafts the release with the zips and `SHA256SUMS`.
- [ ] The signing secrets are set on the repository (the user).

## Progress (2026-12-15)

- The repository inherits the organisation's signing secrets but not
  `MACOS_SIGN_IDENTITY`; the workflow now reads the Developer ID
  Application identity from the certificate when it's unset.
- First manual run (49659962691): macOS signed, notarized (Accepted)
  and passed by Gatekeeper; Linux passed; Windows' VST3 validator
  passed all 47 tests, then exited 0xC0000005. A step now prints the
  validator's exit code on a Windows failure.
- Cause: the ROM's generator thread (1.4 s) still running when the
  validator unloaded the plugin. The last engine dropped now stops and
  joins it (`Rom::release`, `tests/rom_thread.rs`; ADR 0001 §3).
