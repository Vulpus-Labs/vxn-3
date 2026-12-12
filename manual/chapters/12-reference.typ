#import "../generated/parameters.typ": globals, voices, every, few, own-defaults

= Parameter reference

Every parameter your host can automate or store, as the host names it.
A parameter marked _(state)_ is stored with the project and in presets
but not offered for automation. Ids are what hosts and presets store;
they never change between versions.

#let mark(p) = if p.automatable { p.name } else [#p.name _(state)_]

== The machine

#table(
  columns: (auto, 1fr, 1.6fr, auto),
  align: (right, left, left, left),
  table.header[*id*][*name*][*range*][*default*],
  ..globals.map(p => (str(p.id), mark(p), p.range, p.default)).flatten(),
)

== Every voice

Each voice has these. Its parameters' ids are the voice's base plus the
offset, and the host prefixes their names with the voice's: the
snare's Decay is _Snare Decay_, id #(voices.at(1).base + every.find(p => p.name == "Decay").id).

#table(
  columns: (1fr, auto, 1fr, auto, 1fr, auto),
  align: (left, right) * 3,
  table.header(..((([*voice*], [*base*]),) * 3).flatten()),
  ..voices.map(v => (v.name, str(v.base))).flatten(),
)

#table(
  columns: (auto, 1fr, 1.6fr, auto),
  align: (right, left, left, left),
  table.header[*offset*][*name*][*range*][*default*],
  ..every.map(p => (str(p.id), mark(p), p.range, p.default)).flatten(),
)

== Some voices

These only on the voices named.

#table(
  columns: (auto, 1fr, 1fr, 1.4fr, auto),
  align: (right, left, left, left, left),
  table.header[*offset*][*name*][*voices*][*range*][*default*],
  ..few.map(p => (str(p.id), mark(p), p.voices, p.range, p.default)).flatten(),
)

== Voices' own defaults

Where a voice starts somewhere other than the table above.

#for v in own-defaults [
  - *#v.voice*: #v.sets.join(", ").
]
