#import "../helpers.typ": legend, faceplate
= The voices

== A voice's layers

Every voice has the three layers described in chapter 1: a synthesised
body, filtered noise and a PCM hit from the ROM. All fourteen voices
have all three, but a kit may set a layer so low that it is silent. The
clap and tambourine have no body to speak of, and the 1980 kit has no
ROM layer at all.

#table(
  columns: (auto, 1fr, 1fr),
  table.header[*Voice*][*Body*][*Noise*],
  [Kick], [an oscillator whose pitch falls], [a short click],
  [Snare], [two tuned resonators], [band-passed: the wires],
  [Rim, Claves], [one high, short resonator], [a click on the rim; none on the claves],
  [Clap], [none], [struck in bursts, then a tail],
  [Low, Mid, High Tom], [two tuned resonators], [faint],
  [Closed and Open Hat, Crash, Ride], [six square oscillators through a band-pass], [high-passed],
  [Cowbell], [two square oscillators through a band-pass], [none],
  [Tambourine], [none], [high-passed, struck in bursts],
)

Which ROM hit a voice plays, and how loud each layer is, is the kit's
choice. The ROM holds nine hits: kick, snare, rim, clap, tom, crash,
ride, a jingle and a hat. Each is stored at three strengths, soft,
medium and hard, with four slightly different takes of each.

The layers are mixed, each passing through the voice's modelled
converter or past it as the kit sets, and the sum goes through the
voice's chain: drive, then tilt, then transient. Then come level and
pan.

A voice can sound two hits at once, so a fast repeat doesn't cut off the
previous hit's tail. A third hit fades the oldest out over 2 ms.

#faceplate("voice", page: 0, width: 60%, caption: [The kick's panel, with the pitched voices' #legend[PITCH CH] and #legend[GLIDE].])

== Kit

Each voice has its own #legend[KIT], in its panel. It chooses the year
the voice's sound comes from: its layers' levels, tunings and envelopes,
and the converter it plays through. Choosing a kit on the machine
(chapter 5) sets every voice's Kit to the same year; afterwards you can
change any voice's on its own, to put a 1980 kick under a 1987 snare,
say. The voice keeps its own year's converter.

== Decay

#legend[DECAY] lengthens or shortens all of the voice's layers
together, by up to two octaves either way: at the left end every layer
dies in a quarter of the kit's time, at the right end it lasts four
times as long. At the centre the voice decays as its kit sets.

== Character

Each voice has one more control, its _Character_, which moves the part
of the sound that matters most on that voice. It is bipolar: at the
centre the voice plays as its kit voiced it, and each end takes it
further one way. Its legend, and its name in your host, say what it does:

#table(
  columns: (auto, auto, 1fr),
  table.header[*Voice*][*Character*][*What it moves*],
  [Kick, Rim, Low, Mid and High Tom, Claves], [#legend[SWEEP]], [The body's pitch fall.],
  [Snare], [#legend[WEIGHT·CRACK]], [Body against noise and ROM hit, each end shaped.],
  [Clap, Tambourine], [#legend[SNAP]], [The noise's snap.],
  [Closed and Open Hat, Crash], [#legend[BODY·NOISE]], [Body against noise (and ROM hit).],
  [Ride], [#legend[BODY·PCM]], [Body against ROM hit (and noise).],
  [Cowbell], [#legend[BAND]], [The body's band-pass filter.],
)

=== Sweep

The body's pitch falls from higher to its own pitch at the start of each
hit: that fall is the difference between a thud and a zap. Turning
#legend[SWEEP] right deepens the fall by up to 24 semitones; turning it
left makes it shallower, and past no fall at all, into a rise of up to
12 semitones. On the kick, turn right for a longer, more dramatic
sweep; left for a flat, tonal thump.

=== Body against the rest

#legend[BODY·NOISE] and #legend[BODY·PCM] balance the body against the
other layers. Turned left, the other layers fade, to silence at the left
end, leaving the body; turned right, the body fades, to silence at the
right end. The quieter end is raised so both ends are about as loud as
each other. On the hats this is metal against hiss; on the ride, the
ringing metal against the sampled cymbal.

On the 1982, 1983 and 1984 kits the hats play the ROM's hat, with the
metal body set well under it. There, turning right removes a body you
can scarcely hear, so it changes little; the left end, the metal alone,
is where the control does its work. The crash and ride behave the same
way on kits where their ROM hit leads.

=== Weight and Crack

The snare's #legend[WEIGHT·CRACK] is a body-against-noise balance with
more at each end. Toward the left, _Weight_, the body leads, its pitch
drops by up to two semitones and a low shelf at 200 Hz lifts the bottom
by up to 6 dB. Toward the right, _Crack_, the noise and ROM hit lead
and the attack is sharpened (#legend[TRANSIENT] raised by up to 0.5).

=== Snap and Band

#legend[SNAP] makes the clap's or tambourine's noise louder and longer
to the right, quieter and shorter to the left. #legend[BAND] moves the
cowbell's band-pass filter up or down by up to an octave and a half,
from a dull clank to a thin ping.

== The chain

- #legend[DRIVE] is a soft saturator. At 0 the voice is clean; turning
  it up adds harmonics and thickens the hit, and at the top it nearly
  clips. It is oversampled, so it stays clean of aliasing at moderate
  settings; at full drive on bright voices you may hear some.
- #legend[TILT] tilts the tone around 1 kHz by up to 12 dB: right is
  brighter (more top, less bottom), left darker. At the centre it does
  nothing.
- #legend[TRANSIENT] shapes the attack. Right makes the first few
  milliseconds of each hit louder, by up to 12 dB, for more click and
  punch; left softens the attack, pushing the drum back. At the centre
  it does nothing.

== Tune

#legend[TUNE], on the mixer strip, moves all three layers together, by
up to 24 semitones either way. On kits whose converter is pitched by its
clock (chapter 5), tuning down also lowers the converter's clock, so a
voice gets grainier as you tune it down, as on the machines those kits
stand for.

== Sensitivity: velocity

#legend[SENS] sets how much a note's velocity changes the hit. At 0
every hit sounds the same whatever its velocity. Turned up, a softer
hit is quieter, its noise drops further than its body (less snap), its
drive and attack are reduced, and it plays a softer one of the ROM's
three strengths. A hit at full velocity always plays as set; the
control only changes the softer ones. The default, halfway, gives a
moderate response. On the 1982, 1987, 1988 and 1990 kits velocity also
moves through the ROM's strengths more widely; #legend[SENS] scales
that too.

Softer hits also hold the gated reverb open a little less long
(chapter 7).

== Variation

#legend[VARY] makes successive hits differ, as a drummer's do. At 0
every hit at the same velocity is identical, like a classic drum
machine. Turned up, each hit takes a new take from the ROM, fresh noise,
and small random changes to its tuning (up to 15 cents either way at
full), its decay (up to 5 %) and its converter's clock (up to 2 %). The
hats, crash, ride and cowbell share their oscillators between hits, so
their body's pitch doesn't vary.

The random sequence restarts each time your host's transport starts,
so a passage renders the same each time you play or bounce it.

== Choke groups

#legend[CHOKE] puts the voice in group 1, 2 or 3, or none. A hit on any
voice in a group silences the other voices in that group with a 3 ms
fade. The closed and open hats share group 1 by default, so a closed
hat cuts off a ringing open hat. A voice never chokes itself, so
repeated hits on one voice still overlap as described above.

== Mute and solo

#legend[M] mutes a voice; #legend[S] solos it. While any voice is
soloed, only soloed voices are heard. Mute wins over solo. Both are
parameters, saved with the project and presets, and can be automated.

A muted voice fades out smoothly rather than clicking. It keeps playing
underneath, so unmuting it in the middle of a long hit brings the rest
of the hit back. A muted voice doesn't feed the reverb or the echo, and
doesn't open the reverb's gate. Its pad still flashes, amber rather
than green.

== Sends, pan and level

#legend[REVERB] and #legend[ECHO] send the voice to the gated reverb
and the tape echo (chapter 7). The sends are taken after the voice's
level and before its pan, so the fader moves the send with the dry
sound, and the effects receive the voice in mono whatever its pan. By
default the snare sends 0.3 and the clap 0.2 to the reverb; every other
send starts at 0.

#legend[PAN] places the voice in the stereo mix. #legend[LEVEL] runs
from −60 dB, silent, to +6 dB.
