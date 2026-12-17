# vxn-3: working conventions

vxn-3 is Vulpus Labs' drum machine: fourteen synthesised voices of
three layers each, a modelled-DAC degradation stage, gated reverb and a
bus, as a CLAP, VST3 and Audio Unit plugin (ADR 0001). The repository is public and
self-contained: it builds on the public silkscreen library
(<https://github.com/Vulpus-Labs/silkscreen>) and crates.io, nothing
else.

## Process

- Decisions live in `adrs/NNNN-slug.md`, one per topic. A change that
  alters a decision updates or supersedes the ADR in the same change.
- Work is tracked in `epics/` and `tickets/` (see `tickets/README.md`).
  Work tickets in dependency order. When a ticket's criteria are met,
  tick them, add a `## Close-out (YYYY-MM-DD)` section and `git mv` it
  to `tickets/closed/`. Close an epic the same way.
- Commit per ticket, with the ticket number in the subject. Commits use
  the user's GitHub noreply identity (set in this checkout's git config).
- Measure DSP before designing it: aliasing and cost from a scratch
  harness, figures into the ADR.

## Public

- Nothing private goes in: no code, documents, names or paths from
  Vulpus Labs' private repositories. Kernels are written fresh here, in
  `vxn3-dsp`, never copied in.
- silkscreen comes from one git tag in `Cargo.toml`. To work on both,
  uncomment the `[patch]` at its end; when silkscreen tags a release,
  comment it out and bump the tag. Library work is ticketed in
  silkscreen and named here in `depends` ("silkscreen 0027").
- The toolchain (`rust-toolchain.toml`) matches silkscreen's: snapshots
  depend on it.

## Code

- `vxn3-engine` depends only on `silkscreen-bridge` and `vxn3-dsp`, and
  never allocates or locks on the audio thread.
- No web build.
- Prefer generated, typed code over runtime lookup. Build-time errors
  name the offending element and the fix.
- Parameter ids are fixed once a build is public; new parameters go at
  the end of the table.
- The faceplate is original art: never copy another product's skin.

## Layout

- `crates/vxn3-dsp`: generic kernels, with their tests.
- `crates/vxn3-params`: the parameters' declaration (`src/def.rs`) and
  the typed names generated from it. After changing the declaration,
  `VXN3_BLESS=1 cargo test -p vxn3-params` rewrites `PARAMETERS.md` and
  `ids.ledger`; inspect the diff. Never remove a line from the ledger.
- `crates/vxn3-engine`: the drum machine's DSP (`Drums`).
- `crates/vxn3`: the `ParamSpec` table, `vxn3.svg` and the editor.
- `crates/vxn3-plugin`: the CLAP plugin; VST3 and Audio Unit through
  silkscreen's wrapper.
- `blender/faceplate.py`: the faceplate as hardware, built from
  `vxn3.svg`. `/Applications/Blender.app/Contents/MacOS/Blender -b -P
  blender/faceplate.py -- --view top|hero|pads` renders to
  `target/blender/`; it prints any legend that overlaps a control.
  A script can import it (`hardware(options([...]))`; `--live` gives
  each lamp its own material, ticket 0063).
  `-- --bake` renders the editor's plate, pages and skins into
  `crates/vxn3/render/` (committed; a test fails when they are older
  than `vxn3.svg`): rerun it after any layout change, then re-bless.
- `scratch/`: measuring harnesses, not shipped (`scratch/degradation`:
  0004's, with its `RESULTS.md`). Workspace members, so they keep
  building; run them with `--release`.

## Building the plugin

Install silkscreen's tool at the tag `Cargo.toml` pins:
`cargo install --locked --git https://github.com/Vulpus-Labs/silkscreen --tag v0.6.1 silkscreen-tool`.
Then `cargo silkscreen bundle vxn3-plugin --vst3 --validate --install`
builds `target/bundled/vxn-3.clap` and `vxn-3.vst3`, runs Steinberg's
validator and installs both. On macOS, `--au` as well builds
`vxn-3.component` and runs `auval` on the installed copy; its codes in
`crates/vxn3-plugin/Cargo.toml` never change. Restart the DAW after installing.

## Verification

```sh
cargo fmt --all --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
```

Visual changes are checked by PNG snapshots. Re-bless with
`SILKSCREEN_BLESS=1 cargo test` and inspect the diffs before committing.
