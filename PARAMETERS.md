# vxn-3's parameters

Generated from `crates/vxn3-params/src/def.rs` by its tests (`VXN3_BLESS=1 cargo test -p vxn3-params` rewrites it). Ids are what hosts and presets store, and never change.

## Globals

| id | name | range | default |
|---:|---|---|---|
| 1 | Master Level | -48 dB .. 6 dB | 0 dB |
| 100 | Reverb Mode | Non-linear / Plate | Non-linear |
| 101 | Gate Hold | 20 ms .. 2000 ms, exp (mid 250 ms) | 250 ms |
| 102 | Gate Sync | Off / On | Off |
| 103 | Gate Division | 1/32 / 1/16 / 1/8T / 1/8 / 1/4T / 1/4 / 1/2 / 1/1 | 1/8 |
| 104 | Gate Release | 1 ms .. 500 ms, exp (mid 30 ms) | 30 ms |
| 105 | Pre-gate Compression | 0 .. 1 | 0.3 |
| 106 | Reverb Envelope | Flat / Rising | Flat |
| 107 | Reverb Density | 0 .. 1 | 0.7 |
| 108 | Accent to Hold | 0 .. 1 | 0.3 |
| 110 | Return High-pass | 20 Hz .. 2000 Hz, exp (mid 200 Hz) | 100 Hz |
| 111 | Return Low-pass | 1000 Hz .. 20000 Hz, exp (mid 6000 Hz) | 9000 Hz |
| 112 | Return Width | 0 .. 2 | 1 |
| 113 | Return Level | -60 dB .. 6 dB | 0 dB |
| 114 | Return Degrade | Off / On | On |
| 115 | Return Clock | 4000 Hz .. 48000 Hz, exp (mid 16000 Hz) | 24000 Hz |
| 116 | Return Bits | 4 / 5 / 6 / 7 / 8 / 9 / 10 / 11 / 12 / 13 / 14 / 15 / 16 / Off | 12 |
| 117 | Return Law | Linear / µ-law | Linear |
| 200 | Clip Drive | 0 dB .. 24 dB | 0 dB |
| 201 | Glue Threshold | -40 dB .. 0 dB | -12 dB |
| 202 | Glue Ratio | 1:1 .. 10:1, exp (mid 2:1) | 2:1 |
| 203 | Glue Attack | 0.1 ms .. 30 ms, exp (mid 3 ms) | 10 ms |
| 204 | Glue Release | 50 ms .. 1200 ms, exp (mid 200 ms) | 200 ms |
| 205 | Glue Makeup | 0 dB .. 18 dB | 0 dB |
| 206 | Bus Mix | 0 .. 1 | 1 |
| 300 | Snare Weight | -1 .. 1, bipolar | 0 |
| 301 | Snare Crack | -1 .. 1, bipolar | 0 |
| 302 | Snare Size | -1 .. 1, bipolar | 0 |
| 303 | Era | 0 .. 1 | 0 |

## Every voice's

A voice's parameter's id is the voice's base plus the offset; its name is the voice's name and the parameter's ("Snare Body Tune").

| voice | base |
|---|---:|
| Kick | 1000 |
| Snare | 1100 |
| Rim | 1200 |
| Clap | 1300 |
| Low Tom | 1400 |
| Mid Tom | 1500 |
| High Tom | 1600 |
| Closed Hat | 1700 |
| Open Hat | 1800 |
| Crash | 1900 |
| Ride | 2000 |
| Cowbell | 2100 |
| Claves | 2200 |
| Tambourine | 2300 |

| offset | name | range | default |
|---:|---|---|---|
| 0 | Level | -60 dB .. 6 dB | 0 dB |
| 1 | Pan | -1 .. 1, bipolar | 0 |
| 2 | Tune | -24 st .. 24 st, bipolar | 0 st |
| 3 | Accent | 0 .. 1 | 0.5 |
| 4 | Choke Group (patch state) | None / 1 / 2 / 3 | None |
| 5 | Note (patch state) | 0 .. 127 | 60 |
| 6 | Reverb Send | 0 .. 1 | 0 |
| 10 | Body Level | -60 dB .. 6 dB | 0 dB |
| 11 | Body Tune | -24 st .. 24 st, bipolar | 0 st |
| 12 | Body Decay | 5 ms .. 5000 ms, exp (mid 250 ms) | 250 ms |
| 13 | Body Pitch Env | 0 st .. 48 st | 0 st |
| 14 | Body Pitch Time | 1 ms .. 500 ms, exp (mid 30 ms) | 30 ms |
| 15 | Body Wave | Sine / Triangle | Sine |
| 16 | Body Detune | 1× .. 3× | 1.6× |
| 20 | Noise Level | -60 dB .. 6 dB | 0 dB |
| 21 | Noise Tune | 200 Hz .. 16000 Hz, exp (mid 3000 Hz) | 3000 Hz |
| 22 | Noise Decay | 5 ms .. 5000 ms, exp (mid 250 ms) | 250 ms |
| 23 | Noise Filter | Band-pass / High-pass | Band-pass |
| 24 | Noise Resonance | 0 .. 1 | 0.2 |
| 25 | Snappy | 0 .. 1 | 0.5 |
| 26 | Noise Bursts | 1 / 2 / 3 / 4 / 5 / 6 | 1 |
| 27 | Burst Spacing | 2 ms .. 40 ms, exp (mid 10 ms) | 10 ms |
| 30 | PCM Level | -60 dB .. 6 dB | 0 dB |
| 31 | PCM Tune | -24 st .. 24 st, bipolar | 0 st |
| 32 | PCM Decay | 5 ms .. 5000 ms, exp (mid 250 ms) | 250 ms |
| 33 | PCM Hit | Kick / Snare / Rim / Clap / Tom / Crash / Ride / Jingle | Snare |
| 40 | Clock | 2000 Hz .. 48000 Hz, exp (mid 12000 Hz) | 48000 Hz |
| 41 | Clock Track | 0 .. 1 | 1 |
| 42 | Reconstruction | Off / 2-pole / 4-pole / 6-pole | 4-pole |
| 43 | Reconstruction Tracks Clock | Off / On | On |
| 44 | Reconstruction Cutoff | 1000 Hz .. 20000 Hz, exp (mid 8000 Hz) | 12000 Hz |
| 45 | Body Degrade | Off / On | Off |
| 46 | Body Bits | 4 / 5 / 6 / 7 / 8 / 9 / 10 / 11 / 12 / 13 / 14 / 15 / 16 / Off | 12 |
| 47 | Body Law | Linear / µ-law | Linear |
| 48 | Body Input Filter | 0 .. 1 | 0 |
| 49 | Body Envelope | Degrade, then envelope / Envelope, then degrade | Degrade, then envelope |
| 50 | Noise Degrade | Off / On | Off |
| 51 | Noise Bits | 4 / 5 / 6 / 7 / 8 / 9 / 10 / 11 / 12 / 13 / 14 / 15 / 16 / Off | 12 |
| 52 | Noise Law | Linear / µ-law | Linear |
| 53 | Noise Input Filter | 0 .. 1 | 0 |
| 54 | Noise Envelope | Degrade, then envelope / Envelope, then degrade | Degrade, then envelope |
| 55 | PCM Degrade | Off / On | On |
| 56 | PCM Bits | 4 / 5 / 6 / 7 / 8 / 9 / 10 / 11 / 12 / 13 / 14 / 15 / 16 / Off | 8 |
| 57 | PCM Law | Linear / µ-law | µ-law |
| 58 | PCM Input Filter | 0 .. 1 | 0 |
| 59 | PCM Envelope | Degrade, then envelope / Envelope, then degrade | Degrade, then envelope |
| 60 | Drive | 0 .. 1 | 0 |
| 61 | Tilt | -12 dB .. 12 dB, bipolar | 0 dB |
| 62 | Transient | -1 .. 1, bipolar | 0 |
| 63 | Variation | 0 % .. 100 % | 0 % |
| 64 | Velocity to PCM | 0 % .. 100 % | 0 % |
| 65 | Mute | Off / On | Off |
| 66 | Solo | Off / On | Off |

## Voices' own defaults

Where a voice's default differs from the table above.

- **Kick**: Note 36, Body Decay 400 ms, Body Pitch Env 24 st, Noise Level -24 dB, Noise Decay 10 ms, PCM Level -60 dB, PCM Hit Kick.
- **Snare**: Note 38, Body Decay 120 ms, Noise Decay 180 ms, PCM Level -18 dB, Reverb Send 0.3.
- **Rim**: Note 37, Body Decay 25 ms, Body Detune 1×, Noise Level -30 dB, Noise Decay 8 ms, PCM Level -18 dB, PCM Hit Rim.
- **Clap**: Note 39, Body Level -60 dB, Noise Decay 200 ms, Noise Bursts 4, PCM Level -18 dB, PCM Hit Clap, Reverb Send 0.2.
- **Low Tom**: Note 41, Body Decay 400 ms, Noise Level -30 dB, PCM Level -60 dB, PCM Hit Tom.
- **Mid Tom**: Note 45, Body Decay 350 ms, Noise Level -30 dB, PCM Level -60 dB, PCM Hit Tom.
- **High Tom**: Note 48, Body Decay 300 ms, Noise Level -30 dB, PCM Level -60 dB, PCM Hit Tom.
- **Closed Hat**: Note 42, Choke Group 1, Body Decay 50 ms, Noise Filter High-pass, Noise Tune 7000 Hz, Noise Decay 50 ms, PCM Level -60 dB.
- **Open Hat**: Note 46, Choke Group 1, Body Decay 450 ms, Noise Filter High-pass, Noise Tune 7000 Hz, Noise Decay 450 ms, PCM Level -60 dB.
- **Crash**: Note 49, Body Level -12 dB, Body Decay 1500 ms, Noise Filter High-pass, Noise Tune 5000 Hz, Noise Decay 1500 ms, PCM Hit Crash, PCM Decay 2000 ms.
- **Ride**: Note 51, Body Level -12 dB, Body Decay 1200 ms, Noise Filter High-pass, Noise Tune 8000 Hz, Noise Level -18 dB, PCM Hit Ride, PCM Decay 1500 ms.
- **Cowbell**: Note 56, Body Decay 250 ms, Noise Level -60 dB, PCM Level -60 dB.
- **Claves**: Note 75, Body Decay 40 ms, Body Detune 1×, Noise Level -60 dB, PCM Level -60 dB.
- **Tambourine**: Note 54, Body Level -60 dB, Noise Filter High-pass, Noise Tune 6000 Hz, Noise Bursts 3, Noise Decay 250 ms, PCM Hit Jingle.
