#import "../helpers.typ": legend, faceplate
#import "../generated/presets.typ": bank
= Presets

A preset is a whole sound: every parameter's value, including the note
map, the pitch channels, mute and solo. The kits' voicing isn't stored
in a preset, only which kit each voice uses, so a preset always plays
its kits as the installed version of vxn-3 voices them.

== The presets bar

The bar in the header shows the current preset's name, or "Init"
before you have loaded one. A `*` after the name means you have changed
something since it was loaded or saved.

- Click the arrows at either end of the name to step to the previous
  or next preset: through the factory bank, then your own presets,
  wrapping round at the ends.
- Click the name to open the browser.
- #legend[SAVE] saves over the current preset if it is one of yours. On
  a factory preset, or with none loaded, it does what #legend[SAVE AS]
  does.
- #legend[SAVE AS] asks for a name and a folder, and saves a new user
  preset. If the name is taken it asks before replacing it.
- #legend[INIT] sets every control to its default, as one step you can
  undo: the 1984 kit as voiced.

Loading a preset is also one step you can undo. Your host keeps the
current preset's name with the project, so a project reopens showing
it.

== The browser

The browser opens over the faceplate. On the left are the factory
categories and then your own folders; on the right, the presets in the
chosen place. Click a preset to load it. Typing searches every preset
by name. Right-click one of your own presets (or use the … on its row)
to rename, move or delete it; right-click a folder to rename or delete
it, and use "+ New Folder" to make one. You can drag your own presets
onto a folder to move them. Esc closes the browser.

The browser's footer also offers Export and Import, for saving a preset
to a file of your choice and loading one from a file, and you can drop
`.preset` files onto the editor to import them.

=== Random

Random in the browser's footer makes a new kit from a factory one: it
picks a factory preset at random and moves its sound a little. Tunings,
decays, Character, the chain, the sends and the effects shift by small
amounts; now and then the whole machine moves to another year, a voice
takes a year of its own, or a wave, filter or ROM hit changes. Your
setup stays as it was: mute, solo, each voice's note, the pitch channels
and the choke groups. The preset's levels, bus and sync settings are
kept, with Master 1 dB lower to leave room for the peaks the changes
can add.

The new sound is named after the preset it came from ("Dusty Varied").
It isn't saved until you save it, and Undo takes you back.

== Where your presets are kept

Your own presets are files, one per preset, in a folder per platform:

#table(
  columns: (auto, 1fr),
  table.header[*Platform*][*Folder*],
  [macOS], [`~/Library/Audio/Presets/Vulpus Labs/vxn-3`],
  [Windows], [`%APPDATA%\Vulpus Labs\vxn-3\Presets`],
  [Linux], [`~/.local/share/vxn-3/presets` (or under `$XDG_DATA_HOME` if set)],
)

Folders in the browser are folders here. The files are plain text, so
you can back them up, copy them between computers or share them.

== The factory bank

The factory bank is read-only. Each preset starts from a kit and moves
a few controls from there; hover over a preset's name in the bar to
read its one-line description.

#table(
  columns: (auto, auto, 1fr),
  table.header[*Category*][*Preset*][*What it is*],
  ..bank.map(((cat, list)) => list.enumerate().map(((i, p)) =>
    (if i == 0 [*#cat*] else [], p.at(0), p.at(1) + ".")).flatten()).flatten(),
)
