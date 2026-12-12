#import "../helpers.typ": legend, faceplate
#import "../generated/parameters.typ": kits

= Kits

A kit is a whole drum machine, named by the year whose technology it
stands for. It sets everything about a voice's sound that has no
control of its own: which layers sound and how loud, their tunings and
envelopes, which ROM hit each voice plays, and the converter the layers
play through. For the machine as a whole it also sets a few things
about the reverb. There are seven: #kits.map(k => k.year).join(", ", last: " and ").

== The machine's kit and each voice's

There are two kinds of Kit control:

- The machine's #legend[KIT], under the bus. Choosing a year here sets
  the machine and all fourteen voices to it, as one step you can undo.
  Click it for the list of years, or turn the mouse wheel over it to
  step through them; Cmd-click (Ctrl-click on Windows and Linux)
  returns everything to 1984, the default.
- Each voice's #legend[KIT], in its panel. It changes that voice alone,
  and the voice brings its own year's converter with it.

So the usual way to work is to choose a machine first, then swap single
voices to other years. If you automate the machine's Kit from your
host, only the machine-wide settings follow; the voices keep their own
Kits.

== What a converter does

Early digital drum machines stored their sounds as samples and played
them through a digital-to-analogue converter, the DAC. The converter's
limits are much of their sound, and vxn-3 models them for each voice.
Every layer of every voice is generated cleanly first; the converter
then degrades the layers its kit sends through it, in these ways:

- *Clock.* The rate at which the converter plays samples. Below the
  host's rate it limits the top end and, more audibly, folds the
  sound's upper frequencies back down as inharmonic grit (aliasing)
  and leaves images of the sound above the clock. Lower clocks are
  grainier and darker.
- *Bits.* How finely each sample's level is measured: 12, 8 or 6 bits.
  Fewer bits add quantising noise, a gritty hiss that rides on the
  sound.
- *Law.* Linear converters space their levels evenly, so quiet sounds
  are noisier than loud ones. µ-law converters space them closer
  together near silence, so the noise follows the sound's level instead
  of sitting under it as a floor.
- *Reconstruction filter.* A low-pass filter after the converter, with
  2, 4 or 6 poles (steeper with more). It normally follows the clock as
  the voice is tuned. A _fixed_ filter stays where it was set for the
  untuned clock, so a voice tuned down lets more of its images through
  and gains a bright, ringing top.
- *Pitch.* How the machine retunes a sound. By _Clock_, tuning changes
  the converter's clock, as on early ROM machines: tune down and the
  sound gets slower, grainier and darker together. By _Resample_, the
  clock stays put and the sample is read faster or slower, as a sampler
  does, skipping samples to go up and repeating them to go down: tuning
  up adds a hard, metallic edge, and tuning down keeps the converter's
  bandwidth. Resample applies to the ROM layer; the synthesised body and
  noise aren't stored samples, so they are tuned cleanly either way.

On every kit the converter's quantising noise fades with each hit,
as it did on machines with an analogue amplifier after the converter,
so tails stay clean.

== The kits at a glance

#let through(k) = {
  let names = (("Body DAC", "body"), ("Noise DAC", "noise"), ("PCM DAC", "ROM"))
  let on = names.filter(n => k.every.at(n.at(0)) == "On").map(n => n.at(1))
  if on.len() == 0 [none#super[\*]] else { on.join(", ") }
}
#let recon(k) = {
  let r = k.every.at("DAC Reconstruction")
  if k.every.at("DAC Fixed Reconstruction") == "On" [#r, fixed] else [#r]
}

#figure(
  table(
    columns: (auto, auto, auto, auto, auto, auto, 1fr, auto),
    align: left,
    table.header[*Kit*][*Clock*][*Bits*][*Law*][*Pitch*][*Filter*][*Through the converter*][*Velocity to ROM*],
    ..kits.map(k => (
      [*#k.year*],
      k.every.at("Clock"),
      k.every.at("Bits"),
      k.every.at("DAC Law"),
      k.every.at("Pitch"),
      recon(k),
      through(k),
      k.every.at("Velocity to PCM"),
    )).flatten(),
  ),
  caption: [Each kit's converter, as it sets it on every voice. #super[\*] On
  1983 the hats, crash and ride play their ROM hits through the converter;
  on 1980 nothing does, and its converter settings go unused.
  _Velocity to ROM_ is how far velocity moves between the ROM's
  soft, medium and hard strengths (chapter 4).],
)

A kit may also set single voices differently from this table: its
hats, for example, are often voiced apart from its drums. The sections
below describe each year.

== The years

=== 1980

An analogue machine: synthesis only, with no ROM layer and no
converter. Its sounds are longer and deeper than the other kits': a
long kick with a deep pitch fall, toms that fall further, a snappier
snare, a longer clap and open hat, and cymbals made of metal and noise.
The reverb's return is clean. Reach for it for electro and for any
part that wants the sound of oscillators rather than samples.

=== 1982

An early ROM machine. Every layer plays through an 8-bit µ-law
converter at 25 kHz, retuned by its clock, behind a fixed
reconstruction filter. The ROM hits lead and the synthesis sits 12 dB
under them on most voices; the samples are short, as are the cowbell and claves. The
hats are the ROM's hat alone, over a quiet metal body. Velocity moves
fully across the ROM's strengths. Its reverb return is 8-bit. This is
the grainiest kit, and the one that changes most as you tune voices
down: each step down lowers the clock.

=== 1983

A hybrid. The drums are analogue, past the converter, with no ROM
layer: a clicking kick, a bright snappy snare, toms that fall, a sharp
rim. The hats, crash and ride play ROM hits through a 6-bit linear
converter at 30 kHz with a fixed 2-pole filter, as cymbals were stored
in machines of that time; the closed hat is the same sample cut
short. Its cowbell and claves are short and high.

=== 1984

A ROM machine at 35 kHz, 8-bit µ-law, retuned by its clock. Every layer
goes through the converter. It is the voices' own voicing, the default,
with the ROM's hat on the hats, and it compresses the reverb harder
before the gate (chapter 7) for the big gated room of its era.

=== 1987

A 12-bit sampler at 26.04 kHz, linear, retuned by resampling, with a
gentle 2-pole filter. Synthesis and ROM are layered equally (each 3 dB
down), and the sounds are longer and fatter: the snare 3 semitones
lower, falling toms, darker hats, cymbal samples pitched down and
long, a longer clap. Velocity moves fully across the ROM's strengths.
Its low clock gives it a dark, heavy colour, and tuning voices up adds
the sampler's metallic edge.

=== 1988

A 12-bit sampler at 40 kHz with a steep 6-pole filter, retuned by
resampling. Crisper: most voices tuned up 2 or 3 semitones, a clicking
kick, a bright snappy snare, bright noise-led hats, cymbal samples
pitched up. Velocity moves partly (60 %) across the ROM's strengths.

=== 1990

A 16-bit ROM machine at 44.1 kHz. Its converter is near clean (vxn-3
uses 12 bits for it, as 16 and 12 sound alike here), so its character
is its voicing: ROM hits forward over the synthesis (9 dB down), short
and bright, with a 300 ms kick with a click, a bright snare, toms
falling a little, crisp hats and long cymbal samples. The reverb's
return is clean. It is the nearest vxn-3 comes to a modern kit while
keeping a sampled sound.

== The reverb's own converter

The reverb's return passes through a converter of its own, as early
digital reverbs were themselves low-fidelity: 12 bits at 24 kHz on
1983, 1984, 1987 and 1988, 8 bits on 1982. On 1980 and 1990 the return
is clean. This follows the machine's Kit, not the voices'.

== Modern

#legend[MODERN], under the bus, takes every layer of every voice, and
the reverb's return, past its converter, whatever the kits say. Each
kit keeps its voicing (which layers sound, their tunings and
envelopes) without its digital colour. Use it to hear what a kit's
converter is doing, or when you want a kit's balance and shape but a
clean sound. Turn it off and the converters return as they were.
