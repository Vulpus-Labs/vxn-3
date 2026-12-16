#import "../helpers.typ": legend, faceplate
= Installing

== Formats and platforms

vxn-3 comes as a CLAP and a VST3 plugin for three platforms, and on
macOS as an Audio Unit too:

- *macOS*: universal (Apple silicon and Intel), signed and notarised.
- *Windows*: 64-bit (x64).
- *Linux*: 64-bit (x64).

There is no 32-bit build. Download it from #link("https://vulpuslabs.com")[vulpuslabs.com].
Each download is a zip holding one format (`vxn-3.clap`,
`vxn-3.vst3` or `vxn-3.component`, the Audio Unit) with the licences and
third-party notices. Use whichever format your host supports: all run
the same instrument. Logic Pro and GarageBand need the Audio Unit.

== Where the files go

Unzip the download and copy the plugin into the
plugin folder for your platform. These are the per-user folders, which
need no administrator rights:

#table(
  columns: (auto, 1fr, 1fr),
  table.header[*Platform*][*CLAP*][*VST3*],
  [macOS], [`~/Library/Audio/Plug-Ins/CLAP`], [`~/Library/Audio/Plug-Ins/VST3`],
  [Windows], [`%LOCALAPPDATA%\Programs\Common\CLAP`], [`%LOCALAPPDATA%\Programs\Common\VST3`],
  [Linux], [`~/.clap`], [`~/.vst3`],
)

The Audio Unit, `vxn-3.component`, goes in
`~/Library/Audio/Plug-Ins/Components`.

On macOS `~` is your home folder; in Finder, Go › Go to Folder… accepts
these paths as written. On Windows, paste the path into File Explorer's
address bar. Create the folder if it doesn't exist. Your host may also
scan a system-wide plugin folder; vxn-3 works from either.

On macOS every format, and on every platform the VST3, is a bundle:
a folder that holds the plugin. Copy each one whole.

== Finding it in your host

Restart your host, or ask it to rescan its plugins. vxn-3 is an
instrument, listed under Vulpus Labs as *vxn-3*. Put it on an
instrument track and play notes 36 to 75 (chapter 8) on MIDI channel 1
or 10, or press its pads.

If you update vxn-3, replace the old file and restart your host.
