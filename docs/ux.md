# UX guide

How OpenCodePers apps behave. The library does the rules marked **built in**;
the rest are for each app to follow.

## Layout
- Menu bar at the top, tools on the left, viewport in the centre, outliner and
  properties at the sides, timeline and status bar at the bottom.
- Each area is its own rounded region with a thin dark gutter. Resizable where
  content varies.
- Properties live in collapsible boxes; a vertical icon column switches groups.
- The viewport gets the space. No decoration that does not carry information.

## Direct manipulation (built in to value fields)
| Action | Result |
|---|---|
| Drag | change the value |
| Shift + drag | 10x finer |
| Ctrl/Cmd + drag | snap to 10 steps |
| Esc or right-click while dragging | cancel, restore the old value |
| Click / Enter | type a value, all selected |
| Backspace | reset to default |
| Arrows, PageUp/Down, Home/End | step, big step, range ends |

## Discoverability
- A status bar says what the mouse and keys do for the thing under them
  (`primitives::hint` / `current_hint`, **built in**).
- Every icon-only control has a tooltip with its name and shortcut (**built in**).
- Menus list the shortcut beside the command.

## Keyboard
- Everything reachable with Tab; a clear focus ring (**built in**).
- Ctrl+Z undo, Ctrl+Shift+Z redo. Single letters for tools (V, G, R, S), never
  while a field is being typed into.

## Editing safely
- Changes preview live. One drag is one undo step.
- Prefer undo to "are you sure?". Confirm only what undo cannot restore.
- Disable what cannot run, and say why in its tooltip.
- Errors sit under the field, say what to do next, and carry an icon so they do
  not rely on colour (`primitives::field_message`).
- Rename in place (double-click or F2).

## Wording
- Sentence case. Buttons are verbs: "Export mesh", not "OK".
- Units in the field, not in the label.
- Status messages say what happened: "Exported to exports/oak_01".

## Accessibility
- Text contrast at least 4.5:1 in every theme (tested).
- Never colour alone to carry meaning.
- Offer reduced motion (`Theme::reduced_motion`).
