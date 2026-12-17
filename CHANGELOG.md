# Changelog

All notable changes to vxn-3 are recorded here. Versions follow
[Semantic Versioning](https://semver.org/); before 1.0, sounds, presets
and parameters may still change between minor versions.

## 0.1.1 (2026-12-17)

The instrument itself is unchanged: sounds, parameters and presets are
those of 0.1.0.

- An Audio Unit for macOS, beside the CLAP and VST3, for Logic Pro,
  GarageBand and other hosts that load Audio Units.

## 0.1.0 (2026-12-15)

The first release: a free beta of the CLAP and VST3 plugins for macOS
(universal, signed and notarised), Windows x64 and Linux x64.

- Fourteen voices: kick, snare, rim, clap, three toms, closed and open
  hats, crash, ride, cowbell, claves and tambourine. Each has three
  layers: a synthesised body, filtered noise, and a PCM hit from a ROM
  that the plugin synthesises when it loads (three velocity layers, four
  variations each).
- Seven kits named by year, 1980 to 1990, each with its own modelled
  converter: sample clock, bit depth, companding law and output filter.
  Each voice can take its kit from a different year.
- Degrade, a macro that builds the machine cheaper: fewer bits and a
  slower clock on the converter, and looser tuning and hiss on the
  analogue layers.
- A gated reverb keyed by the hits that feed it, a tape echo with a
  saturating head and wandering speed, and a bus with a soft clipper,
  a compressor and a master level.
- A stereo output per voice and one for the effects. To Main takes a
  voice or the effects out of the main mix.
- A MIDI note per voice, with learn; the kick and toms can be played at
  pitch on a MIDI channel of their own.
- A mixer with a strip per voice, grouped and colour-coded; a panel for
  the selected voice, with a key to play it; pads that play and select.
- A factory bank of 27 presets in six styles, a browser, and Random,
  which makes a new kit from a factory one.
- A manual (PDF) covering every control.
