#import "../helpers.typ": legend, faceplate
= Effects and bus

vxn-3 has two effects, a gated reverb and a tape echo, each fed by a
send on every voice's strip, and a bus that everything passes through
on its way to the main output. The effects share a section of the
faceplate: click #legend[GATED REVERB] or #legend[TAPE ECHO] to see one
or the other. Both run all the time, whichever is showing.

== The gated reverb

#faceplate("fx", width: 60%, caption: [The gated reverb's controls.])

A gated reverb is a short, dense burst of reverb that stops abruptly
instead of fading: the big, clipped room on a snare. In vxn-3 the gate
is opened by the voices themselves. Any hit of a voice whose
#legend[REVERB] send is up opens it, at the moment its sound arrives,
so you don't need to route a trigger. The gate holds open, then closes
over the release time; a new hit while it is open starts the hold
again from that hit. While the gate is closed the reverb is emptied, so
every hit from silence sounds the same.

The voices' sends are mixed into one mono feed, taken after each
voice's level and before its pan. The reverb's return is stereo.

=== Mode

The #legend[MODE] lever chooses the reverb:

- #legend[NL], non-linear (the default): a dense spray of reflections
  spread evenly over the hold and release, then nothing. This is the
  classic hard-gated sound, with no natural decay in it.
- #legend[PLT], plate: a plate reverb, cut off by the gate.

Switching modes while the reverb sounds crossfades between them, without
a click.

=== The gate

- #legend[HOLD]: how long the gate stays open after a hit, from 20 ms to
  2 s (250 ms by default).
- #legend[SYNC]: with it on, #legend[HOLD] chooses a note length at the
  host's tempo instead, from 1/32 to a whole note, with triplet and
  dotted values from 1/16 to 1/2. The default is an eighth note. With
  no tempo from the host, 120 bpm is used.
- #legend[RELEASE]: how long the gate takes to close, from 1 ms (a hard
  cut) to 500 ms (a fade).

Softer hits hold the gate open a little less long, as far as the
voice's #legend[SENS] allows. Each kit also compresses the reverb
before the gate, which evens out its level across the hold; 1984
compresses it more than the others.

=== Density

#legend[DENSITY] works differently in each mode. In #legend[NL] it sets
how many reflections fill the hold: low settings are sparse and grainy,
high ones smooth. A change takes effect the next time the gate opens
from closed. In #legend[PLT] it sets how long the plate itself would
ring: higher is a longer, fuller plate within the same gate.

=== The return

- #legend[RET HP]: a high-pass filter on the return, from 20 Hz to
  2 kHz (100 Hz by default), to keep the reverb out of the low end.
  Turn it up to leave only the bright part of the room on the snare.
- #legend[RETURN]: the return's level, from −60 dB to +6 dB.
- #legend[OUT]: the return's meter.

The return also passes through a low-pass filter set by the kit and,
on most kits, a converter of its own (chapter 5). It is added to the
dry voices before the bus, so the clipper and compressor act on both
together.

== The tape echo

#faceplate("fx", echo: true, width: 60%, caption: [The tape echo's controls.])

The tape echo models a tape delay: a record head that saturates, a
playback head whose speed wanders, and repeats that lose top and
bottom each time round. The #legend[ECHO] sends are mixed into one mono
feed, taken after each voice's level and before its pan, and the echo
returns in the centre of the mix, before the bus. Unlike the reverb it
has no gate: it simply repeats whatever it is sent.

- #legend[TIME]: the delay, from 20 ms to 1 s (375 ms by default).
  Changing it glides over a fraction of a second, so repeats already
  sounding bend in pitch, as when a tape machine's speed is changed.
- #legend[SYNC]: with it on, #legend[TIME] chooses a note length at the
  host's tempo, from the same list as the reverb's hold. The default is
  a dotted eighth. A synced time longer than 1 s plays at 1 s.
- #legend[FEEDBACK]: how much of each repeat comes round again, from 0
  (a single repeat) to 0.95 (a long trail). Each pass through the loop
  loses low end, so repeats don't build up mud.
- #legend[TONE]: a low-pass filter on the repeats, from dark (1.5 kHz)
  to bright (16 kHz). With feedback, each repeat is darker than the one
  before.
- #legend[WOW]: how much the tape's speed wavers: a slow wow, a faster
  flutter and a random drift, together. At 0 the repeats are steady;
  turned up they waver in pitch.
- #legend[DRIVE]: how hard the record head is driven, from 0 to 24 dB
  (6 dB by default). Higher drive saturates the repeats, rounding their
  peaks and thickening them. Their level is made up, so Drive changes
  the colour more than the loudness. With feedback, each repeat
  saturates again.
- #legend[LEVEL]: the echo's return level, from −60 dB to +6 dB, with
  its #legend[OUT] meter.

== The bus

#faceplate("bus", width: 60%, caption: [The bus and its meters.])

The voices, the reverb's return and the echo's return are summed and
pass through the bus: a soft clipper, then a compressor, then the
master level.

- #legend[CLIP]: how hard the sum is driven into the soft clipper, from
  0 to 24 dB. The clipper's ceiling is full scale. At 0 dB it only
  rounds off peaks near full scale; turned up it adds weight and
  density to the whole kit, then audible distortion. It is
  oversampled to keep aliasing down.
- #legend[THRESH]: the glue compressor's threshold, from −40 dB to 0 dB
  (−12 dB by default). The compressor works gently (a soft knee and a
  moderate ratio, which the kit sets) and treats both channels together. Lower
  the threshold for more compression, to pull the kit together.
- #legend[MAKEUP]: gain after the compressor, from 0 to 18 dB, to win
  back the level it takes.
- #legend[MASTER]: the main output's level, from −48 dB to +6 dB.

The meters: #legend[IN] shows the sum going into the bus;
#legend[GR] shows gain reduction, the clipper's and the compressor's
side by side, reading down from the top over 24 dB; #legend[OUT] shows
the main output.

The bus and #legend[MASTER] act on the main output only. The outputs
per voice (chapter 9) bypass them.
