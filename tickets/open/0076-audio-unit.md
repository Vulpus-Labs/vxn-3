---
id: "0076"
title: "vxn-3 as an Audio Unit"
priority: medium
created: 2026-12-16
depends: ["silkscreen 0034"]
---

## Summary

Logic Pro and GarageBand load only Audio Units, so vxn-3 can't be used
in either. Ship an AUv2 `.component` for macOS beside the CLAP and VST3,
built by silkscreen's `bundle --au`.

A spike on 2026-12-16 built one by hand, for arm64, and it passed `auval`
and `auval -strict`. What it leaves open is how Logic presents the
sixteen outputs, and the editor in a real host.

## Acceptance criteria

- [x] The user has chosen the manufacturer and subtype codes. They are in
      `crates/vxn3-plugin/Cargo.toml`, with a comment that they never
      change once released: hosts save projects under them.
- [x] silkscreen's tag bumped to the release with `--au`, in
      `Cargo.toml`, the release workflow and `CLAUDE.md`'s install
      command.
- [x] `release.yml` builds the `.component` universal, signed and
      notarized, runs `auval` on it, gives it the checks the other macOS
      bundles get, and packages it as its own zip.
- [ ] In Logic: the plugin scans; its multi-output version offers the
      main mix, the fourteen voices and FX as separate outputs; and a
      project saves and reopens with its settings.
- [ ] In Logic and REAPER: the editor opens, resizes, and takes mouse
      and text input; automation and tempo sync work.
- [x] ADR 0001, the README, `CLAUDE.md`, the manual (installing, outputs,
      troubleshooting) and `CHANGELOG.md` include the Audio Unit.

## Notes

- The spike used `aumu`/`vxn3`/`VuLb` as placeholders. If those aren't
  the final codes, remove the spike's component from
  `~/Library/Audio/Plug-Ins/Components` before testing the real one.
- A small test host rendered all sixteen buses at 44.1, 48 and 96 kHz.
  The ten voices it played each sounded in the main mix and on their own
  bus, with the snare and clap also on FX. Two parameters survived a save
  and load into a second instance, and the editor opened three times and
  drew correctly.
- The Audio Unit reports its channel capabilities as `[0, 2]`, with
  sixteen output buses. If Logic offers only a stereo instrument, look
  there first.
- Logic isn't installed on the development machine, so the Logic checks
  need another Mac or an install.
- The product page and the downloads change when a version with the
  Audio Unit is released, not under this ticket.

## Progress (2026-12-16)

- The codes are `VuLb` and `vxn3`, type `aumu` (the user). silkscreen is
  at v0.6.0.
- `bundle --vst3 --au --universal --install --validate` on the
  development Mac: `auval` passes, and Steinberg's validator still passes
  the VST3 (47 of 47).
- The test host played all fourteen voices at 44.1, 48 and 96 kHz: each
  sounds in the main mix and on its own bus, and on no other voice's.
  State and the editor check out as in the spike. The Intel slice does
  the same under Rosetta when loaded directly.
- Rosetta's `auval` doesn't find vxn-3 on this Mac, though it finds and
  passes silkscreen's universal `gain-plugin`. The likely cause is that
  macOS remembers the arm64-only spike, installed first under the same
  codes and version. Check the Intel slice with `auval` on a Mac that
  never had the spike.
- 2026-12-17: a manual run of `release.yml` (49936679065) built, signed
  and notarized the `.component`, and `auval` passed it with its sixteen
  outputs. The zip from its artifacts passes Gatekeeper. `ci.yml` builds
  it too, but that workflow is disabled in GitHub, so the change there
  hasn't run.
- 2026-12-17: the signed build works in REAPER on the development Mac
  (the user).
- 2026-12-17: the manufacturer code is now `VULP`, before any release (the
  user); `VuLb` above is the code the builds so far carry. Apple keeps no
  registry; a search of the web and of public code on GitHub found no
  other plugin maker using `VULP`.
- 2026-12-17: released in 0.1.1 (release run 49945522024), so
  `aumu`/`vxn3`/`VULP` are now permanent. The published `.component` is
  universal and notarized, and passes `auval` installed on the development
  Mac, where it replaces the `VuLb` build. The product page and the
  downloads page link to it.
- To do: the checks in Logic, and the rest of the editor, automation and
  tempo checks in REAPER.
