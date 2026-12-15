#import "../helpers.typ": legend, faceplate
= The faceplate

#faceplate("plate", caption: [The whole faceplate, with the snare selected.], page: 1)

The faceplate has four parts: the header along the top, the mixer
filling the left, and a column on the right holding the selected
voice's panel, the effects and the bus. Everything is on one screen;
nothing is hidden behind menus except the drop-down lists and the preset
browser.

== Using the controls

- *Knobs*: drag up or down. Hold Shift for fine adjustment. The mouse
  wheel also moves them. Double-click, or Cmd-click (Ctrl-click on
  Windows and Linux), returns a knob to its default.
- *Faders*: drag the cap, or click the track to jump there. Shift,
  double-click and Cmd-click work as on the knobs.
- *Buttons* (#legend[M], #legend[S], #legend[SYNC], #legend[MODERN],
  #legend[TO MAIN]) latch on and off with a click.
- *Displays* (#legend[KIT], #legend[CHOKE], #legend[PITCH CH]) open a list
  of choices when clicked.
- *The lever* (the reverb's #legend[MODE]): click above or below its
  middle to throw it up or down.

Every knob carries a ring of lights showing its value.

== The header

#faceplate("header", caption: [The header: the name, and the presets bar.])

The header holds the instrument's name and the presets bar. The wide
display shows the current preset's name. Click the arrows at its ends to
step to the previous or next preset, or click the name to open the
preset browser. Beside it:

- #legend[SAVE] saves over the current preset if it is one of yours; on a
  factory preset, or before anything is loaded, it asks for a name, as
  #legend[SAVE AS] does.
- #legend[SAVE AS] saves the sound as a new user preset, asking for a
  name and a folder.
- #legend[INIT] returns every control to its default.

Chapter 10 covers presets in full.

== The mixer

#faceplate("mixer", width: 80%, caption: [The mixer: a strip per voice.])

The mixer has a strip for each of the fourteen voices, in the order
#legend[KICK], #legend[SNARE], #legend[RIM], #legend[CLAP],
#legend[LO TOM], #legend[MID TOM], #legend[HI TOM], #legend[CL HAT],
#legend[OP HAT], #legend[CRASH], #legend[RIDE], #legend[C.BELL],
#legend[CLAVES] and #legend[TAMB]. The strips are in four groups, each
tinted its own colour, with a coloured line over the names: the drums
(kick to clap) in orange, the toms in magenta, the hats and cymbals in
blue, and the percussion (cowbell, claves and tambourine) in green. The
voice panel is tinted the selected voice's group colour, as its strip
is, with a bar of that colour beside its name.

From the top, each strip has:

- *The pad.* Clicking it plays the voice and selects it, showing its
  controls in the panel at the top right. A click plays at a moderate
  velocity (0.7 of full); Shift-click plays at full velocity. The pad
  plays the voice directly, whatever note it is mapped to, and sends
  nothing to your host. A red ring lights round the selected voice's
  pad. Each time the voice is struck, by a note, the pad or the host, the
  pad flashes green, or amber if mute or solo keep the voice from being
  heard.
- #legend[TUNE]: the voice's pitch, ±24 semitones.
- #legend[SENS]: how much velocity changes the sound (chapter 4).
- #legend[VARY]: how much each hit differs from the last.
- #legend[REVERB] and #legend[ECHO]: the sends to the gated reverb and
  the tape echo.
- #legend[PAN].
- #legend[M] and #legend[S]: mute and solo.
- #legend[LEVEL]: the voice's fader, with a meter beside it showing what
  the voice adds to the mix, after its level and pan.

== The voice panel

#faceplate("voice", page: 1, width: 60%, caption: [The voice panel, here the snare's.])

The panel at the top of the right column belongs to the voice whose pad
you last pressed; its title is the voice's name. It holds the controls
you set once per sound rather than balance against the others:

- #legend[KIT]: the year this voice's sound comes from (chapter 5).
- #legend[PLAY], at the top right: plays the voice, as its pad does,
  so you can tune a hit without reaching back to the mixer. Shift-click
  plays it at full velocity.
- #legend[DECAY]: how long the whole voice rings.
- The voice's _Character_ control. Its legend names what it does on this
  voice: #legend[WEIGHT·CRACK] on the snare, #legend[SWEEP] on the kick,
  and so on (chapter 4).
- #legend[NOTE] and #legend[LEARN]: the MIDI note that plays the voice,
  and a button to set it from the next note you play (chapter 8).
- #legend[DRIVE], #legend[TILT] and #legend[TRANSIENT]: the voice's
  chain.
- #legend[CHOKE]: its choke group.
- On the kick and the three toms only, #legend[PITCH CH] and
  #legend[GLIDE], for playing them at pitch (chapter 8).

== The effects

#grid(
  columns: 2,
  gutter: 12pt,
  faceplate("fx", caption: [The effects on the gated reverb's tab.]),
  faceplate("fx", echo: true, caption: [The same section on the tape echo's tab.]),
)

The middle section of the right column holds both effects, one at a
time. Its title row is a pair of tabs: click the key beside
#legend[GATED REVERB] or #legend[TAPE ECHO] to show that effect's
controls. The effect showing has its name in its colour, underlined;
the other's name is grey. Both effects run whichever tab is showing.

Both tabs share one layout. The effect's own sound runs along the top
row. Under it, from the left: #legend[SYNC] for its time,
#legend[TO MAIN] (whether the effects reach the main output; chapter 9, the same
switch on both tabs), then its output pair. Its #legend[OUT] meter runs
down the right edge.

- #legend[GATED REVERB]: #legend[HOLD], #legend[RELEASE],
  #legend[DENSITY] and #legend[MODE] (a lever, #legend[NL] or
  #legend[PLT]) along the top; #legend[RET HP] and #legend[RETURN] for
  the reverb's return.
- #legend[TAPE ECHO]: #legend[TIME], #legend[FEEDBACK], #legend[TONE]
  and #legend[WOW] along the top; #legend[DRIVE] and #legend[LEVEL] for
  the echo's output.

Chapter 7 describes each control.

== The bus and the machine

#faceplate("bus", width: 60%, caption: [The bus, with the machine's controls beneath it.])

The bottom section is the bus that every voice and both effects pass
through on the way to the main output: #legend[CLIP], #legend[THRESH],
#legend[MAKEUP] and #legend[MASTER] (chapter 7).

Beneath them are the controls for the whole machine:

- #legend[KIT]: choosing a year here sets the machine and every voice to
  it at once (chapter 5).
- #legend[DEGRADE]: builds the whole machine cheaper (chapter 6).
- #legend[MODERN]: takes every voice and the reverb's return past its
  converter, so you hear the kits' voicing without their digital
  colour (chapter 5).

Three meters stand at the right: #legend[IN], the level going into the
bus (the voices and the effects' returns together); #legend[GR], gain
reduction, the clipper's and the compressor's side by side, reading
down from the top over 24 dB; and #legend[OUT], the plugin's output.
