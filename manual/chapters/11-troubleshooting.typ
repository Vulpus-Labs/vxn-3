#import "../helpers.typ": legend, faceplate
= Troubleshooting

vxn-3 0.1.0 is a beta. If something here doesn't solve your problem,
please report it (below).

== The host doesn't list vxn-3

- Check that the plugin file is in the folder for its
  format and platform (chapter 2), not in a subfolder of the download,
  and that a bundle was copied whole.
- Rescan plugins in your host, or restart it. Some hosts only scan at
  start-up, or keep a list of plugins that failed and skip them until
  you clear it.
- Check that your host supports the format you installed. If it
  supports another, try that.
- vxn-3 is 64-bit only. A 32-bit host, or a host running under a 32-bit
  bridge, can't load it.
- On macOS, if a host doesn't list the Audio Unit, check it in Terminal
  with `auval -v aumu vxn3 VuLb`, and send the last lines it prints with
  your report.
- Look for it under instruments, not effects.

== No sound

- Is a voice muted, or is another voice soloed? While any #legend[S] is
  lit, only soloed voices are heard. The pads flash amber, not green,
  for voices that are struck but not heard.
- Are the voice's #legend[LEVEL] and the bus's #legend[MASTER] up?
  Watch the voice's meter and the #legend[OUT] meter under the bus.
- Press the pad. If the pad plays but your notes don't, the problem is
  the notes: check the voice's #legend[NOTE] in its panel, and watch
  whether the pad flashes when you play.
- If you have set the kick's or a tom's #legend[PITCH CH], a part on
  that channel plays the voice at pitch (chapter 8), not the note map.
  Move the part to another channel, or set #legend[PITCH CH] to Off.
- If you use the voices' outputs, check that the host is routing the
  ones you're listening to (chapter 9).

== The first hits sound thin

vxn-3 builds its ROM of sampled hits when it is first loaded, which
takes a second or so, in the background. Hits played before it is
ready play without their ROM layer. This happens once per session of
your host.

== CPU

vxn-3 renders every voice's layers, its converter models and its
outputs at your host's sample rate. If playback crackles or your
host's CPU meter is high:

- raise your host's audio buffer size;
- freeze or render the track once the part is written.

== Sounds change between versions

Until version 1.0, kits may be revoiced. Because a preset or project
stores which kit each voice uses, not the kit's voicing, a revoiced
kit changes every sound that uses it. If a sound matters, render it to
audio before updating.

== Reporting a problem

Report problems at
#link("https://github.com/Vulpus-Labs/vxn-3/issues")[github.com/Vulpus-Labs/vxn-3/issues].
Say which version of vxn-3, which format (CLAP, VST3 or Audio Unit), your host and
its version, and your operating system. Describe what you did, what you
expected and what happened; a preset file or a short project that shows
the problem helps most.
