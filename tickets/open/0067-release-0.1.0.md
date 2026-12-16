---
id: "0067"
title: "0.1.0: tagged, built, on downloads.vulpuslabs.com"
priority: high
created: 2026-12-11
epic: E010
depends: ["0064", "0065", "0066"]
---

## Summary

The workspace at 0.1.0, a changelog, the `v0.1.0` tag, its drafted
release checked and published, and the six zips with their
`SHA256SUMS` on `downloads.vulpuslabs.com/vxn-3/0.1.0/`.

## Acceptance criteria

- [x] Version 0.1.0; `CHANGELOG.md` begun.
- [ ] Each zip installs and loads in a host on its platform (the user
      on macOS; the others as far as can be checked).
- [x] The zips fetched through the public URLs match `SHA256SUMS`; the
      macOS bundles pass Gatekeeper as notarized.

## Progress (2026-12-15)

- `v0.1.0` tagged; the release published with the changelog's notes:
  <https://github.com/Vulpus-Labs/vxn-3/releases/tag/v0.1.0>. The six
  zips fetched from it match `SHA256SUMS`; the macOS bundles pass
  Gatekeeper as notarized.
- 2026-12-16: the six zips and `SHA256SUMS` on
  `downloads.vulpuslabs.com/vxn-3/0.1.0/` (rsync, as the host's
  `downloads.md` describes). Fetched through the public URLs, all six
  match `SHA256SUMS`; the macOS bundles, quarantined, pass Gatekeeper
  as `Notarized Developer ID`.
- Left: installing each on its platform (the user on macOS).
