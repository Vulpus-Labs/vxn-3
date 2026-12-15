// Generated from crates/vxn3-params/src/def.rs by vxn3-params' tests
// (`VXN3_BLESS=1 cargo test -p vxn3-params` rewrites it): don't edit.

#let globals = (
  (id: 1, name: "Master Level", range: "-48 dB .. 6 dB", default: "0 dB", automatable: true),
  (id: 100, name: "Reverb Mode", range: "Non-linear / Plate", default: "Non-linear", automatable: true),
  (id: 101, name: "Gate Hold", range: "20 ms .. 2000 ms, exp (mid 250 ms)", default: "250 ms", automatable: true),
  (id: 102, name: "Gate Sync", range: "Off / On", default: "Off", automatable: true),
  (id: 103, name: "Gate Division", range: "1/32 / 1/16T / 1/16 / 1/16D / 1/8T / 1/8 / 1/8D / 1/4T / 1/4 / 1/4D / 1/2T / 1/2 / 1/2D / 1/1", default: "1/8", automatable: true),
  (id: 104, name: "Gate Release", range: "1 ms .. 500 ms, exp (mid 30 ms)", default: "30 ms", automatable: true),
  (id: 107, name: "Reverb Density", range: "0 .. 1", default: "0.7", automatable: true),
  (id: 110, name: "Return High-pass", range: "20 Hz .. 2000 Hz, exp (mid 200 Hz)", default: "100 Hz", automatable: true),
  (id: 113, name: "Return Level", range: "-60 dB .. 6 dB", default: "0 dB", automatable: true),
  (id: 200, name: "Clip Drive", range: "0 dB .. 24 dB", default: "0 dB", automatable: true),
  (id: 201, name: "Glue Threshold", range: "-40 dB .. 0 dB", default: "-12 dB", automatable: true),
  (id: 205, name: "Glue Makeup", range: "0 dB .. 18 dB", default: "0 dB", automatable: true),
  (id: 500, name: "Kit", range: "1980 / 1982 / 1983 / 1984 / 1987 / 1988 / 1990", default: "1984", automatable: true),
  (id: 600, name: "Echo Time", range: "20 ms .. 1000 ms, exp (mid 250 ms)", default: "375 ms", automatable: true),
  (id: 601, name: "Echo Sync", range: "Off / On", default: "Off", automatable: true),
  (id: 602, name: "Echo Division", range: "1/32 / 1/16T / 1/16 / 1/16D / 1/8T / 1/8 / 1/8D / 1/4T / 1/4 / 1/4D / 1/2T / 1/2 / 1/2D / 1/1", default: "1/8D", automatable: true),
  (id: 603, name: "Echo Feedback", range: "0 .. 0.95", default: "0.4", automatable: true),
  (id: 604, name: "Echo Tone", range: "0 .. 1", default: "0.5", automatable: true),
  (id: 605, name: "Echo Wow", range: "0 .. 1", default: "0.3", automatable: true),
  (id: 606, name: "Echo Drive", range: "0 dB .. 24 dB", default: "6 dB", automatable: true),
  (id: 607, name: "Echo Level", range: "-60 dB .. 6 dB", default: "0 dB", automatable: true),
  (id: 501, name: "Modern", range: "Off / On", default: "Off", automatable: true),
  (id: 304, name: "Degrade", range: "0 .. 1", default: "0", automatable: true),
  (id: 2, name: "FX to Main", range: "Off / On", default: "On", automatable: false),
)

#let voices = (
  (name: "Kick", base: 1000),
  (name: "Snare", base: 1100),
  (name: "Rim", base: 1200),
  (name: "Clap", base: 1300),
  (name: "Low Tom", base: 1400),
  (name: "Mid Tom", base: 1500),
  (name: "High Tom", base: 1600),
  (name: "Closed Hat", base: 1700),
  (name: "Open Hat", base: 1800),
  (name: "Crash", base: 1900),
  (name: "Ride", base: 2000),
  (name: "Cowbell", base: 2100),
  (name: "Claves", base: 2200),
  (name: "Tambourine", base: 2300),
)

#let every = (
  (id: 0, name: "Level", range: "-60 dB .. 6 dB", default: "0 dB", automatable: true),
  (id: 1, name: "Pan", range: "-1 .. 1, bipolar", default: "0", automatable: true),
  (id: 2, name: "Tune", range: "-24 st .. 24 st, bipolar", default: "0 st", automatable: true),
  (id: 3, name: "Sensitivity", range: "0 .. 1", default: "0.5", automatable: true),
  (id: 4, name: "Choke Group", range: "None / 1 / 2 / 3", default: "None", automatable: false),
  (id: 5, name: "Note", range: "0 .. 127", default: "60", automatable: false),
  (id: 6, name: "Reverb Send", range: "0 .. 1", default: "0", automatable: true),
  (id: 60, name: "Drive", range: "0 .. 1", default: "0", automatable: true),
  (id: 61, name: "Tilt", range: "-12 dB .. 12 dB, bipolar", default: "0 dB", automatable: true),
  (id: 62, name: "Transient", range: "-1 .. 1, bipolar", default: "0", automatable: true),
  (id: 63, name: "Variation", range: "0 % .. 100 %", default: "0 %", automatable: true),
  (id: 65, name: "Mute", range: "Off / On", default: "Off", automatable: true),
  (id: 66, name: "Solo", range: "Off / On", default: "Off", automatable: true),
  (id: 75, name: "Kit", range: "1980 / 1982 / 1983 / 1984 / 1987 / 1988 / 1990", default: "1984", automatable: true),
  (id: 76, name: "Decay", range: "-2 oct .. 2 oct, bipolar", default: "0 oct", automatable: true),
  (id: 77, name: "Character", range: "-1 .. 1, bipolar", default: "0", automatable: true),
  (id: 78, name: "Echo Send", range: "0 .. 1", default: "0", automatable: true),
  (id: 82, name: "To Main", range: "Off / On", default: "On", automatable: false),
)

#let few = (
  (id: 80, name: "Pitch Channel", voices: "Kick, Low Tom, Mid Tom, High Tom", range: "Off / 1 / 2 / 3 / 4 / 5 / 6 / 7 / 8 / 9 / 10 / 11 / 12 / 13 / 14 / 15 / 16", default: "Off", automatable: false),
  (id: 81, name: "Glide", voices: "Kick, Low Tom, Mid Tom, High Tom", range: "0 ms .. 500 ms", default: "0 ms", automatable: true),
)

#let kits = (
  (year: "1980", every: ("Body Level": "0 dB", "Body Tune": "0 st", "Body Decay": "250 ms", "Body Pitch Env": "0 st", "Body Pitch Time": "30 ms", "Body Wave": "Sine", "Body Detune": "1.6×", "Noise Level": "0 dB", "Noise Tune": "3000 Hz", "Noise Decay": "250 ms", "Noise Filter": "Band-pass", "Noise Resonance": "0.2", "Snappy": "0.5", "Noise Bursts": "1", "Burst Spacing": "10 ms", "PCM Level": "-60 dB", "PCM Tune": "0 st", "PCM Decay": "250 ms", "PCM Hit": "Snare", "Body DAC": "Off", "Noise DAC": "Off", "PCM DAC": "Off", "Velocity to PCM": "0 %", "Clock": "25 kHz", "Bits": "8", "Pitch": "Clock", "DAC Law": "µ-law", "DAC Reconstruction": "4-pole", "DAC Envelope": "Degrade, then envelope", "DAC Input Filter": "0", "DAC Fixed Reconstruction": "Off"), machine: ("Return Degrade": "Off")),
  (year: "1982", every: ("Body Level": "0 dB", "Body Tune": "0 st", "Body Decay": "250 ms", "Body Pitch Env": "0 st", "Body Pitch Time": "30 ms", "Body Wave": "Sine", "Body Detune": "1.6×", "Noise Level": "0 dB", "Noise Tune": "3000 Hz", "Noise Decay": "250 ms", "Noise Filter": "Band-pass", "Noise Resonance": "0.2", "Snappy": "0.5", "Noise Bursts": "1", "Burst Spacing": "10 ms", "PCM Level": "0 dB", "PCM Tune": "0 st", "PCM Decay": "250 ms", "PCM Hit": "Snare", "Body DAC": "On", "Noise DAC": "On", "PCM DAC": "On", "Velocity to PCM": "100 %", "Clock": "25 kHz", "Bits": "8", "Pitch": "Clock", "DAC Law": "µ-law", "DAC Reconstruction": "4-pole", "DAC Envelope": "Degrade, then envelope", "DAC Input Filter": "0", "DAC Fixed Reconstruction": "On"), machine: ("Return Bits": "8")),
  (year: "1983", every: ("Body Level": "0 dB", "Body Tune": "0 st", "Body Decay": "250 ms", "Body Pitch Env": "0 st", "Body Pitch Time": "30 ms", "Body Wave": "Sine", "Body Detune": "1.6×", "Noise Level": "0 dB", "Noise Tune": "3000 Hz", "Noise Decay": "250 ms", "Noise Filter": "Band-pass", "Noise Resonance": "0.2", "Snappy": "0.5", "Noise Bursts": "1", "Burst Spacing": "10 ms", "PCM Level": "-60 dB", "PCM Tune": "0 st", "PCM Decay": "250 ms", "PCM Hit": "Snare", "Body DAC": "Off", "Noise DAC": "Off", "PCM DAC": "Off", "Velocity to PCM": "0 %", "Clock": "30 kHz", "Bits": "6", "Pitch": "Clock", "DAC Law": "Linear", "DAC Reconstruction": "2-pole", "DAC Envelope": "Degrade, then envelope", "DAC Input Filter": "0", "DAC Fixed Reconstruction": "On"), machine: (:)),
  (year: "1984", every: ("Body Level": "0 dB", "Body Tune": "0 st", "Body Decay": "250 ms", "Body Pitch Env": "0 st", "Body Pitch Time": "30 ms", "Body Wave": "Sine", "Body Detune": "1.6×", "Noise Level": "0 dB", "Noise Tune": "3000 Hz", "Noise Decay": "250 ms", "Noise Filter": "Band-pass", "Noise Resonance": "0.2", "Snappy": "0.5", "Noise Bursts": "1", "Burst Spacing": "10 ms", "PCM Level": "0 dB", "PCM Tune": "0 st", "PCM Decay": "250 ms", "PCM Hit": "Snare", "Body DAC": "On", "Noise DAC": "On", "PCM DAC": "On", "Velocity to PCM": "0 %", "Clock": "35 kHz", "Bits": "8", "Pitch": "Clock", "DAC Law": "µ-law", "DAC Reconstruction": "4-pole", "DAC Envelope": "Degrade, then envelope", "DAC Input Filter": "0", "DAC Fixed Reconstruction": "Off"), machine: ("Pre-gate Compression": "0.5")),
  (year: "1987", every: ("Body Level": "0 dB", "Body Tune": "0 st", "Body Decay": "250 ms", "Body Pitch Env": "0 st", "Body Pitch Time": "30 ms", "Body Wave": "Sine", "Body Detune": "1.6×", "Noise Level": "0 dB", "Noise Tune": "3000 Hz", "Noise Decay": "250 ms", "Noise Filter": "Band-pass", "Noise Resonance": "0.2", "Snappy": "0.5", "Noise Bursts": "1", "Burst Spacing": "10 ms", "PCM Level": "0 dB", "PCM Tune": "0 st", "PCM Decay": "250 ms", "PCM Hit": "Snare", "Body DAC": "On", "Noise DAC": "On", "PCM DAC": "On", "Velocity to PCM": "100 %", "Clock": "26.04 kHz", "Bits": "12", "Pitch": "Resample", "DAC Law": "Linear", "DAC Reconstruction": "2-pole", "DAC Envelope": "Degrade, then envelope", "DAC Input Filter": "0", "DAC Fixed Reconstruction": "Off"), machine: (:)),
  (year: "1988", every: ("Body Level": "0 dB", "Body Tune": "0 st", "Body Decay": "250 ms", "Body Pitch Env": "0 st", "Body Pitch Time": "30 ms", "Body Wave": "Sine", "Body Detune": "1.6×", "Noise Level": "0 dB", "Noise Tune": "3000 Hz", "Noise Decay": "250 ms", "Noise Filter": "Band-pass", "Noise Resonance": "0.2", "Snappy": "0.5", "Noise Bursts": "1", "Burst Spacing": "10 ms", "PCM Level": "0 dB", "PCM Tune": "0 st", "PCM Decay": "250 ms", "PCM Hit": "Snare", "Body DAC": "On", "Noise DAC": "On", "PCM DAC": "On", "Velocity to PCM": "60 %", "Clock": "40 kHz", "Bits": "12", "Pitch": "Resample", "DAC Law": "Linear", "DAC Reconstruction": "6-pole", "DAC Envelope": "Degrade, then envelope", "DAC Input Filter": "0", "DAC Fixed Reconstruction": "Off"), machine: (:)),
  (year: "1990", every: ("Body Level": "0 dB", "Body Tune": "0 st", "Body Decay": "250 ms", "Body Pitch Env": "0 st", "Body Pitch Time": "30 ms", "Body Wave": "Sine", "Body Detune": "1.6×", "Noise Level": "0 dB", "Noise Tune": "3000 Hz", "Noise Decay": "250 ms", "Noise Filter": "Band-pass", "Noise Resonance": "0.2", "Snappy": "0.5", "Noise Bursts": "1", "Burst Spacing": "10 ms", "PCM Level": "0 dB", "PCM Tune": "0 st", "PCM Decay": "250 ms", "PCM Hit": "Snare", "Body DAC": "On", "Noise DAC": "On", "PCM DAC": "On", "Velocity to PCM": "100 %", "Clock": "44.1 kHz", "Bits": "12", "Pitch": "Resample", "DAC Law": "Linear", "DAC Reconstruction": "4-pole", "DAC Envelope": "Degrade, then envelope", "DAC Input Filter": "0", "DAC Fixed Reconstruction": "Off"), machine: ("Return Degrade": "Off")),
)

#let own-defaults = (
  (voice: "Kick", sets: ("Note 36", "Body Decay 400 ms", "Body Pitch Env 24 st", "Noise Level -24 dB", "Noise Decay 10 ms", "PCM Level -60 dB", "PCM Hit Kick",)),
  (voice: "Snare", sets: ("Note 38", "Body Decay 120 ms", "Noise Decay 180 ms", "PCM Level -18 dB", "Reverb Send 0.3",)),
  (voice: "Rim", sets: ("Note 37", "Body Decay 25 ms", "Body Detune 1×", "Noise Level -30 dB", "Noise Decay 8 ms", "PCM Level -18 dB", "PCM Hit Rim",)),
  (voice: "Clap", sets: ("Note 39", "Body Level -60 dB", "Noise Decay 200 ms", "Noise Bursts 4", "PCM Level -18 dB", "PCM Hit Clap", "Reverb Send 0.2",)),
  (voice: "Low Tom", sets: ("Note 41", "Body Decay 400 ms", "Noise Level -30 dB", "PCM Level -60 dB", "PCM Hit Tom",)),
  (voice: "Mid Tom", sets: ("Note 45", "Body Decay 350 ms", "Noise Level -30 dB", "PCM Level -60 dB", "PCM Hit Tom",)),
  (voice: "High Tom", sets: ("Note 48", "Body Decay 300 ms", "Noise Level -30 dB", "PCM Level -60 dB", "PCM Hit Tom",)),
  (voice: "Closed Hat", sets: ("Note 42", "Choke Group 1", "Body Decay 50 ms", "Noise Filter High-pass", "Noise Tune 7000 Hz", "Noise Decay 50 ms", "PCM Level -60 dB",)),
  (voice: "Open Hat", sets: ("Note 46", "Choke Group 1", "Body Decay 450 ms", "Noise Filter High-pass", "Noise Tune 7000 Hz", "Noise Decay 450 ms", "PCM Level -60 dB",)),
  (voice: "Crash", sets: ("Note 49", "Body Level -12 dB", "Body Decay 1500 ms", "Noise Filter High-pass", "Noise Tune 5000 Hz", "Noise Decay 1500 ms", "PCM Hit Crash", "PCM Decay 2000 ms",)),
  (voice: "Ride", sets: ("Note 51", "Body Level -12 dB", "Body Decay 1200 ms", "Noise Filter High-pass", "Noise Tune 8000 Hz", "Noise Level -18 dB", "PCM Hit Ride", "PCM Decay 1500 ms",)),
  (voice: "Cowbell", sets: ("Note 56", "Body Decay 250 ms", "Noise Level -60 dB", "PCM Level -60 dB",)),
  (voice: "Claves", sets: ("Note 75", "Body Decay 40 ms", "Body Detune 1×", "Noise Level -60 dB", "PCM Level -60 dB",)),
  (voice: "Tambourine", sets: ("Note 54", "Body Level -60 dB", "Noise Filter High-pass", "Noise Tune 6000 Hz", "Noise Bursts 3", "Noise Decay 250 ms", "PCM Hit Jingle",)),
)
