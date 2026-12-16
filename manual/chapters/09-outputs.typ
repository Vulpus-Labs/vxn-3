#import "../helpers.typ": legend, faceplate
#import "../generated/parameters.typ": voices

= Outputs

vxn-3 has #(voices.len() + 2) stereo outputs: the main output, one for
each voice, named after it and in the mixer's order
(#voices.map(v => v.name).join(", ")), and last the effects' output,
_FX_.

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

== The effects' output

The FX output carries what the gated reverb and the tape echo add to
the mix: the reverb after #legend[RETURN], the echo after its
#legend[LEVEL]. Like the voices' outputs it doesn't pass through the
bus or #legend[MASTER].

All these outputs are delayed to line up exactly with the main output.

== To Main

A voice's own output is a copy: by default the voice also plays in the
main output. Each voice's panel has a #legend[TO MAIN] switch. Turn it
off and the voice leaves the main output and the bus, and plays on its
own output alone. Its reverb and echo sends still reach the effects.

The effects have the same switch, #legend[TO MAIN] second on the bottom row
of both the reverb's and the echo's page. Off, the reverb and echo
leave the main output and play on the FX output alone.

#legend[TO MAIN] off on a voice whose output your host doesn't route
silences it, so check the routing first. The common setups:

- *The kick on its own, the rest through the bus.* Turn the kick's
  #legend[TO MAIN] off and route its output to a channel of its own.
  The main output keeps everything else, with the reverb, echo and bus.
- *Everything apart.* Turn off #legend[TO MAIN] on every voice and on
  the effects; the main output falls silent, and each voice and the
  effects have their own outputs. Use your host's compression across
  them if you want the bus's glue: on separate outputs the compressor
  no longer pushes the reverb down under the drums.
- *Parallel processing.* Leave #legend[TO MAIN] on and bring a voice's
  own output up beside the main one: a crushed or compressed copy of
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

In the VST3 version all #(voices.len() + 2) outputs are reported to the host as
main outputs. The Audio Unit reports them as output buses, named as
above.

vxn-3 renders every output whether or not your host connects it, so
the processing cost is the same either way.

== Latency

vxn-3 reports a fixed latency of 97 samples to the host (2 ms at
48 kHz), from its oversampling and converter models. Hosts compensate
for it automatically.
