#import "../helpers.typ": legend, faceplate
= Degrade

#legend[DEGRADE], beside the machine's Kit under the bus, builds the
whole machine cheaper. At 0 every kit plays exactly as voiced. Turning
it up works each layer's own technology below its specification, as if
it had been made with a cruder converter or looser parts, so what it
does depends on whether the layer plays through a converter or past it.

== On a converter

For every layer that goes through its voice's converter, Degrade:

- takes away resolution, up to 4 bits at full, a fraction of a bit at a
  time, so the grit rises smoothly rather than in steps (an 8-bit kit
  ends at 4 bits, 1983's 6-bit cymbals at 2);
- slows the converter's clock, by up to an octave at full, while keeping
  the hit's pitch: less top end, and the folded-back grit moves lower
  where it is easier to hear.

The reverb's own converter loses bits in the same way, where the kit
has one.

== On analogue layers

For a layer that goes past the converter (every layer on 1980, the
drums on 1983, and every layer when #legend[MODERN] is on), Degrade
loosens the analogue circuits, as if built with cheaper parts:

- each voice's body drifts off pitch, by up to 30 cents at full,
  alternately sharp and flat from voice to voice so neighbours part;
- the pitch wanders by up to 10 cents more, moving toward a new point
  every second and a half;
- hiss rides on each analogue layer, following its envelope, up to
  24 dB under it.

Degrade's wandering has its own random sequence, so it doesn't change
what #legend[VARY] does.

== Where you will hear it

Degrade was measured voice by voice on every kit. Honestly, it is not
equally strong everywhere:

- *Clearly*: most voices on 1982 and 1984; and the closed hat, crash
  and tambourine on every kit with a converter, usually by a lot. On
  1983 the open hat breaks up early: at halfway its 6 bits have already
  become 4.
- *Less*: the clap, rim, ride and open hat on 1982 and 1984 change less
  than the rest of those kits.
- *Barely*: the kick, toms, cowbell and claves on 1987, 1988 and 1990.
  Their sound has little high-frequency content for a slower clock to
  affect, and 12 bits less 4 still leaves 8: at full, what Degrade
  adds to the kick is 24 to 28 dB under it. Taking these kits further,
  down to 4 bits, was tried and heard: it added only about 4 dB more
  grit to the kick and toms, and it broke the 1990 rim, so it was left
  out. This is deliberate, not a fault.
- *Subtly*: 1980. Measured one voice at a time, its change is small: a
  lone voice has no other pitch to drift against. In a whole kit the
  voices drift apart from each other.

If you want a lo-fi kit, start from 1982 or 1984 and raise Degrade;
if you want a clean low end with gritty hats and cymbals, use 1987 to
1990, where Degrade leaves the kick and toms nearly alone.
