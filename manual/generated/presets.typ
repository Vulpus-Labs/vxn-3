// Generated from crates/vxn3/presets.rs by its tests (`VXN3_BLESS=1 cargo test -p vxn3
// --test presets` rewrites it): the factory bank, by category.

#let bank = (
  ("Init", (
    ("Init", "The 1984 kit as voiced, every control at its default"),
  )),
  ("Electro", (
    ("1969", "1980's analogue kit as an early rhythm box: a short boxy kick, a hissing snare and hat, a short, sparse plate"),
    ("Bleep", "1980's rim, claves and cowbell up front, the rim echoing in sixteenths"),
    ("Breaker", "1980's analogue kit: a long swept kick, the clap and cowbell up, an echo on the clap"),
    ("Freestyle", "1984's ROM kit with a 1980 kick and toms, a gated snare and syncopated cowbell"),
    ("Miami Bass", "A 1980 kick tuned down and held long, the 1982 ROM's snare and claps"),
    ("Robot Rock", "1983's hybrid: driven kick, cracking snare, 6-bit hats, glued"),
  )),
  ("House", (
    ("Acid Room", "1983's kick, 1980's hats, the plate: room for an acid line"),
    ("Deep Garage", "1987's sampler, softly degraded: a lower kick, the hats darker and swung by Variation"),
    ("Jack", "A 1983 kick under 1987's clap, hats and tambourine, each hit a little different"),
    ("Peak Time", "1988's 12-bit kit pushed through the glue and the clipper, the crash in the room"),
    ("Warehouse", "1983's driven kick and open hat, the clap in a short room, the bus clipping"),
  )),
  ("Hip-hop", (
    ("Boom Bap", "1987's sampler degraded: a short heavy kick, the snare toward Weight, glued"),
    ("Boom Kick", "1980's kick tuned down and held two octaves long, under 1987's snare and hats"),
    ("Dusty", "1988's kit worn down: Degrade most of the way, dark hats, a wobbling echo on the snare"),
    ("Lo-Fi Loop", "The 1982 ROM's 8 bits, degraded further, a quarter-note echo on the snare"),
    ("Trap Room", "A long 1980 kick, rolling 1990 hats that never hit the same twice, the clap in the room"),
  )),
  ("Pop", (
    ("Arena", "1984 on the plate: a big snare, toms panned across, the crash in the room"),
    ("Ballad", "1990's kit softened: a long plate, a lighter kick, the ride forward"),
    ("Gated Room", "1984's kit with the snare and toms deep in the gated room"),
    ("Sheen", "1990's 16-bit kit, clean and glued: the closest vxn-3 comes to a modern kit"),
    ("Synthpop", "The 1982 ROM's claps and snare, 1980's toms echoing in dotted eighths"),
  )),
  ("Experimental", (
    ("Broken Converter", "1983's hybrid with Degrade at full and the clipper hard: cymbals in 2-bit pieces"),
    ("Clockwork", "1990's claves, rim and cowbell tuned up, never the same twice, echoing in triplets"),
    ("Dub Echo", "The snare and rim into the tape echo, feeding back and wobbling"),
    ("Pitched Metal", "1980's metal voices tuned down and banded wide, ringing into a long echo"),
    ("Underwater", "Every voice dark and long, a dense plate, the return's lows let in"),
  )),
)
