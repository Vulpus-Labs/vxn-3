#import "../helpers.typ": legend, faceplate
#import "../generated/parameters.typ": voices

= Outputs

vxn-3 has #(voices.len() + 1) stereo outputs: the main output, then one
for each voice, named after it and in the mixer's order
(#voices.map(v => v.name).join(", ")).

== The main output

The main output carries the whole instrument: every voice, the gated
reverb and the tape echo, through the bus (clipper and compressor) and
#legend[MASTER]. If you use only one output, this is it, and you need
do nothing more.

== The voices' outputs

Each voice's output carries what that voice adds to the mix:

- after its chain, #legend[LEVEL] and #legend[PAN], so the strip's fader
  and pan apply;
- with #legend[M] and #legend[S] applied, so a muted voice's output is
  silent too;
- dry: no reverb and no echo;
- not through the bus or #legend[MASTER].

Each is delayed to line up exactly with the main output.

The main output keeps carrying every voice whether or not you use the
voices' outputs: a voice's output is a copy, not a tap that takes the
voice out of the main mix. Lowering or muting a voice silences it in
both places, so you can't remove one voice from the main output alone.
That leaves two ways of working:

- Use the voices' outputs for every voice and leave the main output
  unused (or muted in your host), adding reverb and echo with your
  host's own effects.
- Keep the main output as your kit, and bring a voice's own output up
  beside it for parallel processing: a crushed or compressed copy of
  the kick blended under the mix, say.

== Routing in a host

Hosts differ in how they show a multi-output instrument, but the steps
are similar:

+ Insert vxn-3 as an instrument, choosing its multi-output form if your
  host offers one.
+ Enable the extra outputs your host shows for it, or create a return
  track or mixer channel for each output you want to use.
+ Process each voice on its own channel with your host's EQ,
  compression and effects.

In the VST3 version all fifteen outputs are reported to the host as
main outputs.

vxn-3 renders every output whether or not your host connects it, so
the processing cost is the same either way.

== Latency

vxn-3 reports a fixed latency of 97 samples to the host (2 ms at
48 kHz), from its oversampling and converter models. Hosts compensate
for it automatically.
