# 0004: the degradation stage's hold, measured

Output of `cargo run --release -p degradation-measure` on an M3
(2026-12-07). The decision is in ADR 0001 §5.

- **Sines:** aliasing is the power below 20 kHz away from every wanted
  component (`|k·fc ± f|` below the host's Nyquist), against the wanted
  components' power. −89 dB is the measurement's floor (the window's
  sidelobes). Clocks avoid exact divisors of the host rate, where steps
  land on samples and every kernel scores the floor.
- **Snare:** a synthesised hit (two bending modes, high-passed noise),
  read at the clock by cubic Hermite, against a 64-tap table. Below
  20 kHz the figure includes the kernels' different responses in the top
  octave; below 15 kHz it is close to aliasing alone.
- **Cost:** a three-layer hold shares one clock and one residual lookup.
  The quantisers run once per clock tick; their per-host-sample cost
  scales with the clock.


### Sine aliasing, host 48 kHz

Aliasing below 20 kHz against the wanted components (dB); clock in kHz, sine 1 kHz | 5 kHz.

| kernel | 4.1 | 7.9 | 11.025 | 16.3 | 22.05 | 31.25 | 40 | 47.5 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| naive | -19 / -20 | -21 / -13 | -22 / -11 | -23 / -12 | -26 / -13 | -25 / -13 | -27 / -13 | -28 / -14 |
| polyBLEP (2) | -40 / -41 | -42 / -32 | -44 / -28 | -43 / -41 | -60 / -43 | -41 / -38 | -57 / -36 | -87 / -54 |
| table (8) | -54 / -54 | -57 / -42 | -64 / -36 | -61 / -88 | -89 / -89 | -55 / -82 | -89 / -69 | -89 / -89 |
| table (16) | -89 / -92 | -89 / -81 | -89 / -67 | -89 / -89 | -89 / -89 | -89 / -88 | -89 / -88 | -89 / -89 |
| table (32) | -89 / -92 | -89 / -88 | -89 / -90 | -89 / -89 | -89 / -89 | -89 / -89 | -89 / -89 | -89 / -89 |

The same, 5 kHz sine read from the host rate by cubic Hermite (table (16) and polyBLEP):

| kernel | 4.1 | 7.9 | 11.025 | 16.3 | 22.05 | 31.25 | 40 | 47.5 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| polyBLEP, Hermite read | -40 | -32 | -28 | -41 | -42 | -38 | -35 | -46 |
| table (16), Hermite read | -49 | -49 | -48 | -49 | -49 | -50 | -49 | -49 |

### Snare, host 48 kHz

Error against a 64-tap table, against the reference's power, below 20 kHz | below 15 kHz (dB).

| kernel | 8 | 16 | 26.04 | 40 |
|---|---:|---:|---:|---:|
| naive | -15 / -16 | -12 / -13 | -14 / -15 | -12 / -13 |
| polyBLEP (2) | -26 / -30 | -25 / -27 | -21 / -24 | -19 / -24 |
| table (8) | -32 / -45 | -33 / -46 | -28 / -37 | -25 / -37 |
| table (16) | -39 / -79 | -40 / -81 | -37 / -71 | -32 / -73 |
| table (32) | -51 / -85 | -51 / -87 | -50 / -83 | -45 / -88 |

### Sine aliasing, host 96 kHz

Aliasing below 20 kHz against the wanted components (dB); clock in kHz, sine 1 kHz | 5 kHz.

| kernel | 4.1 | 7.9 | 11.025 | 16.3 | 22.05 | 31.25 | 40 | 47.5 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| naive | -25 / -26 | -27 / -20 | -28 / -18 | -30 / -17 | -32 / -18 | -34 / -20 | -34 / -21 | -34 / -20 |
| polyBLEP (2) | -60 / -61 | -62 / -53 | -60 / -55 | -65 / -49 | -72 / -55 | -88 / -68 | -64 / -57 | -88 / -72 |
| table (8) | -89 / -88 | -89 / -90 | -89 / -91 | -89 / -89 | -89 / -89 | -89 / -89 | -89 / -89 | -89 / -89 |
| table (16) | -89 / -88 | -89 / -90 | -89 / -91 | -89 / -89 | -89 / -89 | -89 / -89 | -89 / -89 | -89 / -89 |
| table (32) | -89 / -88 | -89 / -90 | -89 / -91 | -89 / -90 | -89 / -89 | -89 / -89 | -89 / -89 | -89 / -89 |

### Snare, host 96 kHz

Error against a 64-tap table, against the reference's power, below 20 kHz | below 15 kHz (dB).

| kernel | 8 | 16 | 26.04 | 40 |
|---|---:|---:|---:|---:|
| naive | -21 / -22 | -18 / -19 | -21 / -22 | -19 / -19 |
| polyBLEP (2) | -39 / -42 | -38 / -39 | -33 / -36 | -30 / -35 |
| table (8) | -67 / -81 | -67 / -81 | -62 / -74 | -58 / -74 |
| table (16) | -87 / -88 | -86 / -87 | -79 / -81 | -84 / -85 |
| table (32) | -89 / -90 | -89 / -90 | -88 / -89 | -92 / -92 |

### Cost, ns per host sample (48 kHz, M3, release)

| stage | clock 12 kHz | clock 24 kHz | clock 44 kHz |
|---|---:|---:|---:|
| hold, naive, 1 layer | 3.6 | 3.7 | 4.0 |
| hold, naive, 3 layers | 3.7 | 4.3 | 4.5 |
| hold, polyBLEP (2), 1 layer | 3.7 | 3.8 | 6.8 |
| hold, polyBLEP (2), 3 layers | 4.6 | 6.4 | 8.4 |
| hold, table (8), 1 layer | 6.7 | 7.5 | 13.0 |
| hold, table (8), 3 layers | 6.6 | 10.1 | 16.8 |
| hold, table (16), 1 layer | 7.3 | 12.6 | 21.9 |
| hold, table (16), 3 layers | 9.4 | 15.9 | 27.1 |
| quantiser, linear (per clock tick) | 0.1 | 0.2 | 0.4 |
| quantiser, µ-law (per clock tick) | 1.2 | 2.5 | 4.6 |
| input filter (one-pole) | 3.1 | 3.1 | 3.1 |
| reconstruction, 2 poles | 3.9 | 3.9 | 3.9 |
| reconstruction, 4 poles | 4.1 | 4.1 | 4.1 |
| reconstruction, 6 poles | 4.3 | 4.3 | 4.3 |
| reconstruction, 6 poles, retuned every sample | 12.4 | 12.4 | 12.4 |
