#import "../helpers.typ": legend, faceplate
= Introduction

vxn-3 is a drum machine plugin for CLAP, VST3 and Audio Unit hosts. It has fourteen
voices: kick, snare, rim, clap, three toms, closed and open hats, crash,
ride, cowbell, claves and tambourine. It has no sequencer of its own:
you play it from your host's piano roll, a MIDI controller or its own
pads.

Version 0.1.0 is a free beta. It is complete enough to make music with,
but sounds and presets may still change before 1.0, and you may meet
problems. Chapter 11 says how to report them.

== Three layers a voice

Every voice is built from the same three layers:

- *Body*: a synthesised tone. On the kick it is an oscillator whose pitch
  falls; on the snare, toms, rim and claves, one or two tuned
  resonators struck like a drum; on the hats, crash and ride, six square
  oscillators at inharmonic ratios through a band-pass filter; on the
  cowbell, two squares through a band-pass.
- *Noise*: filtered white noise with its own envelope. On the clap and
  tambourine it is struck several times in quick succession before its
  tail, which gives them their flam.
- *PCM*: a short sampled hit played from a small ROM, as early sampling
  drum machines did. vxn-3 synthesises its ROM when it loads, so the
  hits are its own, with three velocity layers and four variations of
  each.

How loud each layer is, how long it lasts and how it is tuned come from
the voice's _kit_. A kit is a whole machine, named by a year from 1980
to 1990. Each year has its own converter: the digital-to-analogue
converter (DAC) through which the machine played its sounds, with its
own sample clock, bit depth and output filter. vxn-3 models that
converter for every voice, so a 1982 snare sounds grainy and a 1990
snare nearly clean. Each voice can come from a different year.

== The signal flow

Within a voice, each layer either passes through the voice's modelled
converter or bypasses it, as its kit decides. The three layers are
summed and go through the voice's chain: drive (a soft saturator), tilt
(a tone control) and transient (an attack shaper). Then come the
voice's level and pan.

From there each voice feeds three places:

- the main mix;
- a send to the *gated reverb*, a reverb whose tail is cut off by a gate
  opened by the hits that feed it;
- a send to the *tape echo*, a delay with a saturating record head and
  a wandering tape speed.

The reverb's and the echo's returns are added to the voices' sum, and
everything goes through the *bus*: a soft clipper, then a compressor
("glue"), then the master level, to the main stereo output. Each voice
also has a stereo output of its own, dry, and the reverb and echo
share one, for mixing in your host
(chapter 9).

== This manual

#table(
  columns: (auto, 1fr),
  table.header[*Chapter*][*What it covers*],
  [2 Installing], [Formats, platforms and where the files go.],
  [3 The faceplate], [A tour of the editor, section by section.],
  [4 The voices], [A voice's layers and controls.],
  [5 Kits], [The seven years and what each converter does to the sound.],
  [6 Degrade], [Building the machine cheaper: fewer bits, a slower clock, looser analogue.],
  [7 Effects and bus], [The gated reverb, the tape echo and the bus.],
  [8 Notes and MIDI], [The note map, learning notes, and playing the kick and toms at pitch.],
  [9 Outputs], [The main output, the outputs per voice and the effects', and To Main.],
  [10 Presets], [The factory bank and saving your own.],
  [11 Troubleshooting], [Common problems, and how to report one.],
  [12 Reference], [Every parameter, its range and default.],
)

Control names in #legend[this lettering] are the legends printed on the
faceplate. Your host lists the same parameters by fuller names (the
reference in chapter 12 gives them).
