#import "../helpers.typ": legend, faceplate
= Installing

== Formats and platforms

vxn-3 comes in two plugin formats, CLAP and VST3, for three platforms:

- *macOS*: universal (Apple silicon and Intel), signed and notarised.
- *Windows*: 64-bit (x64).
- *Linux*: 64-bit (x64).

There is no 32-bit build. Download it from #link("https://vulpuslabs.com")[vulpuslabs.com].
Each download is a zip holding one format (`vxn-3.clap` or `vxn-3.vst3`)
with the licences and third-party notices. Use whichever format your host
supports: both run the same instrument.

== Where the files go

Unzip the download and copy `vxn-3.clap` or `vxn-3.vst3` into the
plugin folder for your platform. These are the per-user folders, which
need no administrator rights:

#table(
  columns: (auto, 1fr, 1fr),
  table.header[*Platform*][*CLAP*][*VST3*],
  [macOS], [`~/Library/Audio/Plug-Ins/CLAP`], [`~/Library/Audio/Plug-Ins/VST3`],
  [Windows], [`%LOCALAPPDATA%\Programs\Common\CLAP`], [`%LOCALAPPDATA%\Programs\Common\VST3`],
  [Linux], [`~/.clap`], [`~/.vst3`],
)

On macOS `~` is your home folder; in Finder, Go › Go to Folder… accepts
these paths as written. On Windows, paste the path into File Explorer's
address bar. Create the folder if it doesn't exist. Your host may also
scan a system-wide plugin folder; vxn-3 works from either.

On macOS both files, and on every platform the VST3, are bundles:
folders that hold the plugin. Copy each one whole.

== Finding it in your host

Restart your host, or ask it to rescan its plugins. vxn-3 is an
instrument, listed under Vulpus Labs as *vxn-3*. Put it on an
instrument track and play notes 36 to 75 (chapter 8) on MIDI channel 1
or 10, or press its pads.

If you update vxn-3, replace the old file and restart your host.
