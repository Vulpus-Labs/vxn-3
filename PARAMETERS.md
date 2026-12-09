# vxn-3's parameters

Generated from `crates/vxn3-params/src/def.rs` by its tests (`VXN3_BLESS=1 cargo test -p vxn3-params` rewrites it). Ids are what hosts and presets store, and never change.

## Globals

| id | name | range | default |
|---:|---|---|---|
| 1 | Master Level | -48 dB .. 6 dB | 0 dB |
| 100 | Reverb Mode | Non-linear / Plate | Non-linear |
| 101 | Gate Hold | 20 ms .. 2000 ms, exp (mid 250 ms) | 250 ms |
| 102 | Gate Sync | Off / On | Off |
| 103 | Gate Division | 1/32 / 1/16T / 1/16 / 1/16D / 1/8T / 1/8 / 1/8D / 1/4T / 1/4 / 1/4D / 1/2T / 1/2 / 1/2D / 1/1 | 1/8 |
| 104 | Gate Release | 1 ms .. 500 ms, exp (mid 30 ms) | 30 ms |
| 107 | Reverb Density | 0 .. 1 | 0.7 |
| 110 | Return High-pass | 20 Hz .. 2000 Hz, exp (mid 200 Hz) | 100 Hz |
| 113 | Return Level | -60 dB .. 6 dB | 0 dB |
| 200 | Clip Drive | 0 dB .. 24 dB | 0 dB |
| 201 | Glue Threshold | -40 dB .. 0 dB | -12 dB |
| 205 | Glue Makeup | 0 dB .. 18 dB | 0 dB |
| 300 | Snare Weight | -1 .. 1, bipolar | 0 |
| 301 | Snare Crack | -1 .. 1, bipolar | 0 |
| 302 | Snare Size | -1 .. 1, bipolar | 0 |
| 500 | Kit | 1980 / 1982 / 1983 / 1984 / 1987 / 1988 / 1990 | 1984 |
| 600 | Echo Time | 20 ms .. 1000 ms, exp (mid 250 ms) | 375 ms |
| 601 | Echo Sync | Off / On | Off |
| 602 | Echo Division | 1/32 / 1/16T / 1/16 / 1/16D / 1/8T / 1/8 / 1/8D / 1/4T / 1/4 / 1/4D / 1/2T / 1/2 / 1/2D / 1/1 | 1/8D |
| 603 | Echo Feedback | 0 .. 0.95 | 0.4 |
| 604 | Echo Tone | 0 .. 1 | 0.5 |
| 605 | Echo Wow | 0 .. 1 | 0.3 |
| 606 | Echo Drive | 0 dB .. 24 dB | 6 dB |
| 607 | Echo Level | -60 dB .. 6 dB | 0 dB |
| 501 | Modern | Off / On | Off |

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
| 3 | Sensitivity | 0 .. 1 | 0.5 |
| 4 | Choke Group (patch state) | None / 1 / 2 / 3 | None |
| 5 | Note (patch state) | 0 .. 127 | 60 |
| 6 | Reverb Send | 0 .. 1 | 0 |
| 60 | Drive | 0 .. 1 | 0 |
| 61 | Tilt | -12 dB .. 12 dB, bipolar | 0 dB |
| 62 | Transient | -1 .. 1, bipolar | 0 |
| 63 | Variation | 0 % .. 100 % | 0 % |
| 65 | Mute | Off / On | Off |
| 66 | Solo | Off / On | Off |
| 75 | Kit | 1980 / 1982 / 1983 / 1984 / 1987 / 1988 / 1990 | 1984 |
| 76 | Decay | -2 oct .. 2 oct, bipolar | 0 oct |
| 77 | Character | -1 .. 1, bipolar | 0 |
| 78 | Echo Send | 0 .. 1 | 0 |

## A few voices'

As above, on the voices named only.

| offset | name | voices | range | default |
|---:|---|---|---|---|
| 80 | Pitch Channel (patch state) | Kick, Low Tom, Mid Tom, High Tom | Off / 1 / 2 / 3 / 4 / 5 / 6 / 7 / 8 / 9 / 10 / 11 / 12 / 13 / 14 / 15 / 16 | Off |
| 81 | Glide | Kick, Low Tom, Mid Tom, High Tom | 0 ms .. 500 ms | 0 ms |

## Set by the kits

Not parameters (ADR 0002 §3): a voice's Kit sets its own, the machine's Kit the globals. Their ids are reserved, never reissued.

| id or offset | name | range | default |
|---:|---|---|---|
| 105 | Pre-gate Compression | 0 .. 1 | 0.3 |
| 106 | Reverb Envelope | Flat / Rising | Flat |
| 108 | Accent to Hold | 0 .. 1 | 0.3 |
| 111 | Return Low-pass | 1000 Hz .. 20000 Hz, exp (mid 6000 Hz) | 9000 Hz |
| 112 | Return Width | 0 .. 2 | 1 |
| 114 | Return Degrade | Off / On | On |
| 115 | Return Clock | 4000 Hz .. 48000 Hz, exp (mid 16000 Hz) | 24000 Hz |
| 117 | Return Law | Linear / µ-law | Linear |
| 118 | Return Bits | 12 / 8 / 6 / 4 | 12 |
| 202 | Glue Ratio | 1:1 .. 10:1, exp (mid 2:1) | 2:1 |
| 203 | Glue Attack | 0.1 ms .. 30 ms, exp (mid 3 ms) | 10 ms |
| 204 | Glue Release | 50 ms .. 1200 ms, exp (mid 200 ms) | 200 ms |
| 206 | Bus Mix | 0 .. 1 | 1 |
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
| 33 | PCM Hit | Kick / Snare / Rim / Clap / Tom / Crash / Ride / Jingle / Hat | Snare |
| 45 | Body DAC | Off / On | Off |
| 50 | Noise DAC | Off / On | Off |
| 55 | PCM DAC | Off / On | On |
| 64 | Velocity to PCM | 0 % .. 100 % | 0 % |
| 67 | Clock | 25 kHz / 26.04 kHz / 28 kHz / 30 kHz / 35 kHz / 40 kHz / 44.1 kHz | 25 kHz |
| 68 | Bits | 12 / 8 / 6 / 4 | 8 |
| 69 | Pitch | Clock / Resample | Clock |
| 70 | DAC Law | Linear / µ-law | µ-law |
| 71 | DAC Reconstruction | Off / 2-pole / 4-pole / 6-pole | 4-pole |
| 72 | DAC Envelope | Degrade, then envelope / Envelope, then degrade | Degrade, then envelope |
| 73 | DAC Input Filter | 0 .. 1 | 0 |
| 74 | DAC Fixed Reconstruction | Off / On | Off |

## The kits

What each sets, over the voices' own defaults below.

- **1980**: PCM Level -60 dB, Body DAC Off, Noise DAC Off, PCM DAC Off, kick: Body Decay 700 ms, kick: Body Pitch Env 30 st, kick: Noise Level -36 dB, snare: Body Tune -2 st, snare: Body Decay 150 ms, snare: Noise Level 0 dB, snare: Noise Decay 220 ms, snare: Snappy 0.65, rim: Body Decay 18 ms, rim: Noise Level -24 dB, clap: Noise Bursts 5, clap: Noise Decay 260 ms, low_tom: Body Pitch Env 8 st, low_tom: Body Decay 500 ms, low_tom: Noise Level -24 dB, mid_tom: Body Pitch Env 8 st, mid_tom: Body Decay 450 ms, mid_tom: Noise Level -24 dB, high_tom: Body Pitch Env 8 st, high_tom: Body Decay 400 ms, high_tom: Noise Level -24 dB, closed_hat: Body Decay 40 ms, closed_hat: Noise Decay 40 ms, open_hat: Body Decay 600 ms, open_hat: Noise Decay 600 ms, crash: Body Level 0 dB, crash: Noise Tune 7000 Hz, crash: Body Decay 2500 ms, crash: Noise Decay 2500 ms, ride: Body Level -6 dB, ride: Noise Level -10 dB, ride: Body Decay 1500 ms, cowbell: Body Decay 300 ms, claves: Body Decay 30 ms, tambourine: Noise Bursts 4, tambourine: Noise Decay 300 ms, Return Degrade Off.
- **1982**: Velocity to PCM 100 %, Body DAC On, Noise DAC On, PCM DAC On, Clock 25 kHz, Bits 8, DAC Law µ-law, Pitch Clock, DAC Fixed Reconstruction On, kick: PCM Level 0 dB, kick: Body Level -12 dB, kick: Body Decay 250 ms, kick: Noise Level -40 dB, snare: PCM Level 0 dB, snare: Body Level -12 dB, snare: Noise Level -12 dB, snare: PCM Decay 150 ms, rim: PCM Level 0 dB, rim: Body Level -12 dB, clap: PCM Level 0 dB, clap: Noise Level -12 dB, low_tom: PCM Level 0 dB, low_tom: Body Level -12 dB, low_tom: Body Decay 300 ms, mid_tom: PCM Level 0 dB, mid_tom: Body Level -12 dB, mid_tom: Body Decay 280 ms, high_tom: PCM Level 0 dB, high_tom: Body Level -12 dB, high_tom: Body Decay 260 ms, closed_hat: PCM Level 3 dB, closed_hat: PCM Hit Hat, closed_hat: PCM Decay 45 ms, closed_hat: Body Level -24 dB, closed_hat: Noise Level -60 dB, open_hat: PCM Level 5 dB, open_hat: PCM Hit Hat, open_hat: PCM Decay 700 ms, open_hat: Body Level -24 dB, open_hat: Noise Level -60 dB, crash: PCM Decay 900 ms, crash: Body Level -20 dB, crash: Noise Level -12 dB, ride: PCM Decay 900 ms, ride: Body Level -20 dB, ride: Noise Level -30 dB, tambourine: PCM Decay 200 ms, tambourine: Noise Level -12 dB, cowbell: Body Decay 150 ms, claves: Body Decay 25 ms, Return Bits 8.
- **1983**: PCM Level -60 dB, Body DAC Off, Noise DAC Off, PCM DAC Off, Clock 30 kHz, Bits 6, DAC Law Linear, Pitch Clock, DAC Reconstruction 2-pole, DAC Fixed Reconstruction On, kick: Body Decay 450 ms, kick: Body Pitch Env 20 st, kick: Noise Level -18 dB, kick: Noise Decay 6 ms, snare: Body Tune 2 st, snare: Body Decay 130 ms, snare: Noise Level -3 dB, snare: Noise Decay 200 ms, snare: Snappy 0.6, rim: Body Tune 3 st, rim: Body Decay 12 ms, rim: Noise Level -18 dB, clap: Noise Bursts 5, clap: Noise Decay 220 ms, low_tom: Body Pitch Env 6 st, low_tom: Body Decay 380 ms, low_tom: Noise Level -30 dB, mid_tom: Body Pitch Env 6 st, mid_tom: Body Decay 340 ms, mid_tom: Noise Level -30 dB, high_tom: Body Pitch Env 6 st, high_tom: Body Decay 300 ms, high_tom: Noise Level -30 dB, closed_hat: PCM DAC On, closed_hat: PCM Level 0 dB, closed_hat: PCM Hit Hat, closed_hat: PCM Decay 60 ms, closed_hat: Body Level -24 dB, closed_hat: Noise Level -60 dB, open_hat: PCM DAC On, open_hat: PCM Level 0 dB, open_hat: PCM Hit Hat, open_hat: PCM Decay 1500 ms, open_hat: Body Level -24 dB, open_hat: Noise Level -60 dB, crash: Body DAC On, crash: Noise DAC On, crash: PCM DAC On, crash: PCM Level 0 dB, crash: PCM Decay 1800 ms, crash: Body Level -24 dB, crash: Noise Level -18 dB, ride: Body DAC On, ride: Noise DAC On, ride: PCM DAC On, ride: PCM Level 0 dB, ride: PCM Decay 1800 ms, ride: Body Level -20 dB, ride: Noise Level -30 dB, cowbell: Body Tune 1 st, cowbell: Body Decay 200 ms, claves: Body Tune 2 st, claves: Body Decay 40 ms.
- **1984**: Body DAC On, Noise DAC On, PCM DAC On, Clock 35 kHz, Bits 8, DAC Law µ-law, Pitch Clock, closed_hat: PCM Level 3 dB, closed_hat: PCM Hit Hat, closed_hat: PCM Decay 100 ms, closed_hat: Body Level -24 dB, closed_hat: Noise Level -60 dB, open_hat: PCM Level 5 dB, open_hat: PCM Hit Hat, open_hat: PCM Decay 1200 ms, open_hat: Body Level -24 dB, open_hat: Noise Level -60 dB, Pre-gate Compression 0.5.
- **1987**: Velocity to PCM 100 %, Body DAC On, Noise DAC On, PCM DAC On, Clock 26.04 kHz, Bits 12, DAC Law Linear, Pitch Resample, DAC Reconstruction 2-pole, kick: PCM Level -3 dB, kick: Body Level -3 dB, kick: Body Decay 550 ms, kick: Body Pitch Env 18 st, snare: PCM Level -3 dB, snare: Body Tune -3 st, snare: Noise Decay 260 ms, snare: PCM Decay 400 ms, rim: PCM Level -6 dB, clap: PCM Level -3 dB, clap: Noise Bursts 5, clap: Noise Decay 300 ms, low_tom: PCM Level -3 dB, low_tom: Body Pitch Env 6 st, low_tom: Body Decay 550 ms, mid_tom: PCM Level -3 dB, mid_tom: Body Pitch Env 6 st, mid_tom: Body Decay 500 ms, high_tom: PCM Level -3 dB, high_tom: Body Pitch Env 6 st, high_tom: Body Decay 450 ms, closed_hat: Body Level -6 dB, closed_hat: Noise Tune 6000 Hz, closed_hat: Body Decay 70 ms, closed_hat: Noise Decay 70 ms, open_hat: Body Level -12 dB, open_hat: Noise Tune 5000 Hz, open_hat: Body Decay 800 ms, open_hat: Noise Decay 800 ms, crash: PCM Decay 2500 ms, crash: PCM Tune -2 st, crash: Body Level -18 dB, crash: Noise Level -12 dB, ride: PCM Decay 2500 ms, ride: PCM Tune -3 st, ride: Body Level -18 dB, ride: Noise Level -12 dB, cowbell: Body Tune -2 st, cowbell: Body Decay 350 ms, claves: Body Tune -2 st, claves: Body Decay 50 ms, tambourine: PCM Decay 400 ms, tambourine: Noise Level -9 dB.
- **1988**: Velocity to PCM 60 %, Body DAC On, Noise DAC On, PCM DAC On, Clock 40 kHz, Bits 12, DAC Law Linear, Pitch Resample, DAC Reconstruction 6-pole, kick: PCM Level -9 dB, kick: Body Level -2 dB, kick: Body Decay 300 ms, kick: Body Tune 2 st, kick: Noise Level -12 dB, snare: PCM Level -6 dB, snare: Body Tune 3 st, snare: Snappy 0.6, snare: Noise Tune 8000 Hz, snare: Noise Decay 150 ms, rim: PCM Level -9 dB, rim: Body Tune 2 st, clap: PCM Level -12 dB, clap: Noise Bursts 3, clap: Noise Decay 150 ms, low_tom: PCM Level -9 dB, low_tom: Body Tune 2 st, low_tom: Body Decay 300 ms, mid_tom: PCM Level -9 dB, mid_tom: Body Tune 2 st, mid_tom: Body Decay 280 ms, high_tom: PCM Level -9 dB, high_tom: Body Tune 2 st, high_tom: Body Decay 260 ms, closed_hat: Noise Tune 9000 Hz, closed_hat: Body Level -12 dB, closed_hat: Body Decay 70 ms, closed_hat: Noise Decay 70 ms, open_hat: Noise Tune 9000 Hz, open_hat: Body Level -12 dB, open_hat: Body Decay 700 ms, open_hat: Noise Decay 700 ms, crash: PCM Decay 3000 ms, crash: PCM Tune 2 st, crash: Body Level -18 dB, crash: Noise Tune 7500 Hz, crash: Noise Decay 2500 ms, ride: PCM Decay 2500 ms, ride: PCM Tune 2 st, ride: Body Level -18 dB, ride: Noise Level -12 dB, ride: Noise Tune 10000 Hz, cowbell: Body Tune 2 st, cowbell: Body Decay 180 ms, claves: Body Tune 2 st, claves: Body Decay 25 ms, tambourine: Noise Tune 9000 Hz, tambourine: Noise Level -6 dB.
- **1990**: Velocity to PCM 100 %, Body DAC On, Noise DAC On, PCM DAC On, Clock 44.1 kHz, Bits 12, DAC Law Linear, Pitch Resample, DAC Reconstruction 4-pole, kick: PCM Level 0 dB, kick: PCM Decay 300 ms, kick: Body Level -9 dB, kick: Body Decay 280 ms, kick: Body Pitch Env 16 st, kick: Noise Level -15 dB, snare: PCM Level 0 dB, snare: PCM Decay 250 ms, snare: Body Level -9 dB, snare: Body Tune 1 st, snare: Noise Level -6 dB, snare: Noise Tune 9000 Hz, snare: Noise Decay 140 ms, snare: Snappy 0.55, rim: PCM Level 0 dB, rim: Body Level -12 dB, clap: PCM Level 0 dB, clap: Noise Level -9 dB, clap: Noise Bursts 4, clap: Noise Decay 180 ms, low_tom: PCM Level 0 dB, low_tom: Body Level -9 dB, low_tom: Body Pitch Env 4 st, low_tom: Body Decay 320 ms, mid_tom: PCM Level 0 dB, mid_tom: Body Level -9 dB, mid_tom: Body Pitch Env 4 st, mid_tom: Body Decay 300 ms, high_tom: PCM Level 0 dB, high_tom: Body Level -9 dB, high_tom: Body Pitch Env 4 st, high_tom: Body Decay 280 ms, closed_hat: Body Level -12 dB, closed_hat: Noise Tune 9000 Hz, closed_hat: Body Decay 45 ms, closed_hat: Noise Decay 45 ms, open_hat: Body Level -12 dB, open_hat: Noise Tune 8000 Hz, open_hat: Body Decay 400 ms, open_hat: Noise Decay 400 ms, crash: PCM Decay 1800 ms, crash: PCM Tune 1 st, crash: Body Level -24 dB, crash: Noise Level -15 dB, ride: PCM Decay 1800 ms, ride: Body Level -24 dB, ride: Noise Level -18 dB, cowbell: Body Decay 180 ms, claves: Body Decay 30 ms, tambourine: PCM Decay 300 ms, tambourine: Noise Level -12 dB, Return Degrade Off.

## Voices' own defaults

Where a voice's default differs from the table above.

- **Kick**: Pitch Channel 2, Note 36, Body Decay 400 ms, Body Pitch Env 24 st, Noise Level -24 dB, Noise Decay 10 ms, PCM Level -60 dB, PCM Hit Kick.
- **Snare**: Note 38, Body Decay 120 ms, Noise Decay 180 ms, PCM Level -18 dB, Reverb Send 0.3.
- **Rim**: Note 37, Body Decay 25 ms, Body Detune 1×, Noise Level -30 dB, Noise Decay 8 ms, PCM Level -18 dB, PCM Hit Rim.
- **Clap**: Note 39, Body Level -60 dB, Noise Decay 200 ms, Noise Bursts 4, PCM Level -18 dB, PCM Hit Clap, Reverb Send 0.2.
- **Low Tom**: Pitch Channel 3, Note 41, Body Decay 400 ms, Noise Level -30 dB, PCM Level -60 dB, PCM Hit Tom.
- **Mid Tom**: Pitch Channel 4, Note 45, Body Decay 350 ms, Noise Level -30 dB, PCM Level -60 dB, PCM Hit Tom.
- **High Tom**: Pitch Channel 5, Note 48, Body Decay 300 ms, Noise Level -30 dB, PCM Level -60 dB, PCM Hit Tom.
- **Closed Hat**: Note 42, Choke Group 1, Body Decay 50 ms, Noise Filter High-pass, Noise Tune 7000 Hz, Noise Decay 50 ms, PCM Level -60 dB.
- **Open Hat**: Note 46, Choke Group 1, Body Decay 450 ms, Noise Filter High-pass, Noise Tune 7000 Hz, Noise Decay 450 ms, PCM Level -60 dB.
- **Crash**: Note 49, Body Level -12 dB, Body Decay 1500 ms, Noise Filter High-pass, Noise Tune 5000 Hz, Noise Decay 1500 ms, PCM Hit Crash, PCM Decay 2000 ms.
- **Ride**: Note 51, Body Level -12 dB, Body Decay 1200 ms, Noise Filter High-pass, Noise Tune 8000 Hz, Noise Level -18 dB, PCM Hit Ride, PCM Decay 1500 ms.
- **Cowbell**: Note 56, Body Decay 250 ms, Noise Level -60 dB, PCM Level -60 dB.
- **Claves**: Note 75, Body Decay 40 ms, Body Detune 1×, Noise Level -60 dB, PCM Level -60 dB.
- **Tambourine**: Note 54, Body Level -60 dB, Noise Filter High-pass, Noise Tune 6000 Hz, Noise Bursts 3, Noise Decay 250 ms, PCM Hit Jingle.
