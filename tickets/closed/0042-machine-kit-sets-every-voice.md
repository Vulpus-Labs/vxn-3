---
id: "0042"
title: "The machine's Kit sets every voice's"
priority: medium
created: 2026-12-08
epic: E008
depends: ["0036"]
---

## Summary

The user (2026-12-08): "Changing the kit selector at the top should set
all instruments to that kit." It set only the kit-wide controls.

## Acceptance criteria

- [x] Choosing a year in the header's Kit sets every voice's Kit, as
      one undo step.
- [x] A test drives the list, the wheel and undo.

## Close-out (2026-12-08)

Done in the editor, not the engine: a voice's Kit is a host parameter,
so only an edit moves it where the host and the faceplate see it.
`MachineKit` asks for a panel (`UiRequest::Panel`), a `List` of years
registered with `EditorState::set_panel`; nothing new was needed in
silkscreen. Host automation of the global Kit still moves only the
kit-wide controls. ADR 0002 §2 updated.
