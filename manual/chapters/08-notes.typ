#import "../helpers.typ": legend, faceplate
#import "../generated/parameters.typ": own-defaults, every, few, voices

= Notes and MIDI

== The note map

Each voice is played by one MIDI note, its #legend[NOTE]. The defaults
follow the General MIDI drum map, so a drum part written for General
MIDI plays the right voices:

#let after(name, prefix) = {
  let o = own-defaults.find(o => o.voice == name)
  let s = if o == none { none } else { o.sets.find(s => s.starts-with(prefix)) }
  if s == none { none } else { s.slice(prefix.len()) }
}
#let pitched = few.find(p => p.name == "Pitch Channel").voices.split(", ")
#let note-default = every.find(p => p.name == "Note").default

#table(
  columns: (1fr, auto, auto),
  align: (left, right, right),
  table.header[*Voice*][*Note*][*Pitch channel*],
  ..voices.map(v => {
    let n = after(v.name, "Note ")
    let c = after(v.name, "Pitch Channel ")
    (v.name, if n == none { note-default } else { n },
      if v.name in pitched { if c == none { "Off" } else { c } } else { "–" })
  }).flatten(),
)

A note no voice is mapped to is ignored. Two voices may share a note;
both play. Note-offs are ignored, as on any drum machine: each hit
plays out its own length.

=== Changing a voice's note

Select the voice with its pad, then either turn #legend[NOTE] in its
panel to the note number you want, or use #legend[LEARN]: click it (its
lamp lights while it waits), then play a note from your keyboard or
host. The voice takes that note, as one step you can undo. Click
#legend[LEARN] again before a note arrives to cancel. The pads don't
count as notes for learning.

The note map is saved with your project and with presets, but isn't
offered to the host for automation.

== MIDI channels

The note map listens on every MIDI channel, except the channels that
play the kick and toms at pitch (below): by default channels
#pitched.map(n => after(n, "Pitch Channel ")).join(", ", last: " and ").
So a drum part on channel 1, or on channel 10 as General MIDI uses,
plays the note map. If a part on one of the pitch channels plays the
wrong thing, set that voice's #legend[PITCH CH] to Off.

== Playing the kick and toms at pitch

The #pitched.join(", ", last: " and ") can be played at the pitch of a
note, for a bass line on the kick or melodies on the toms.
Each has a #legend[PITCH CH] in its panel: Off, or a MIDI channel from 1
to 16. Any note on that channel plays the voice with its body at the
note's pitch, whatever the key, so the part reads at true pitch in your
piano roll. The same voice still plays at its own pitch from its
#legend[NOTE] on every other channel, so a drum part and a bass part can
share one instance of vxn-3 on two tracks.

On a pitch channel:

- The note sets the body's pitch. The noise and the ROM layer move with
  it, keeping their relation to the body. #legend[TUNE] and the kit's
  tuning no longer change the body's pitch, so every kit plays in tune.
- The pitch envelope falls onto the note: a kick's sweep ends on the
  note you played.
- The pitch is held to within two octaves of the voice's own pitch. The
  kick reaches from 12.5 Hz to 200 Hz, the low tom from 22.5 Hz to
  360 Hz; notes beyond play at the nearest end.
- Pitched hits are monophonic: a new note fades out the voice's
  previous hit over 3 ms, so bass notes don't beat against each other.
- On the toms, the second resonator dies away quickly on pitched hits,
  so the knock is in the attack and the tail is the note.
- Velocity, #legend[SENS], choke groups and the reverb's gate work as for
  any hit.

Only one channel can be set per voice, but two voices may share a
channel; a note on it then plays both, each at that pitch. A channel
used by any pitched voice no longer plays the note map at all.

=== Glide

#legend[GLIDE], from 0 to 500 ms, slides between pitched notes. When a
pitched note arrives while the voice's previous hit still sounds, the
new hit starts at the previous note's pitch and slides to its own over
the glide time. From silence, or with #legend[GLIDE] at 0, a hit starts
on its own note. Overlapping notes in the piano roll don't matter, as
note-offs are ignored; what counts is whether the previous hit is still
sounding. Shorten the voice's #legend[DECAY] if you want fewer notes to
glide.

== Velocity

A note's velocity sets how hard the voice is struck, as far as its
#legend[SENS] allows (chapter 4). The pads play at 0.7 of full
velocity, or full velocity with Shift.
