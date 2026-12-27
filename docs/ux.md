# UX guide

The shared interaction language for OpenCodePers creative applications.
Spectrum 2 informs clarity, consistency and accessible component behaviour;
Blender informs editor layout, direct manipulation and information density.

## Workspace layout

- Treat the workspace as a set of useful editors, not a page of decorative cards.
- Give the viewport or primary canvas the largest share of space.
- Use a menu/application bar above the workspace and a compact status bar below.
- Use side editors for properties, outliners, asset browsers and tool settings.
- Use a timeline, console or task panel only when the application needs it.
- Separate editors with subtle borders and narrow gutters. Avoid nested rounded
  cards around every group.
- Panels should be resizable where content or user workflow benefits from it.
- Keep editor headers short, functional and consistent. Put contextual actions
  at the edge of the header, not in a separate card.
- Prefer collapsible property groups and aligned property rows over one card
  per setting.

## Controls and hierarchy

- Use one clear primary action in a view; secondary actions should be quieter.
- Use subtle/icon buttons for frequent viewport and toolbar actions.
- Every icon-only control needs a useful tooltip, accessible name and shortcut
  hint where one exists.
- Use segmented controls for a small number of mutually exclusive modes.
- Use tabs for distinct views, not as decoration.
- Keep labels close to their controls and align property values consistently.
- Disabled controls explain why they are unavailable.

## Direct manipulation

| Action | Result |
|---|---|
| Drag a numeric field | Change the value |
| Shift + drag | 10x finer adjustment |
| Ctrl/Cmd + drag | Snap to 10 steps |
| Esc or right-click while dragging | Cancel and restore the previous value |
| Click / Enter | Type a value |
| Backspace | Reset to default |
| Arrows, PageUp/Down, Home/End | Step, large step or range ends |

Changes should preview live. One drag should create one undo step. Prefer undo
to confirmation dialogs for reversible operations.

## Keyboard and feedback

- Everything interactive should be reachable by keyboard.
- Keep a visible focus ring; never rely on colour alone for selection or state.
- Ctrl+Z undo and Ctrl+Shift+Z redo. Avoid stealing single-letter shortcuts
  while a text field has focus.
- Show contextual help in the status bar for the item under the pointer.
- Ctrl+P opens the CommandPalette. Search should match command names,
  categories, descriptions and stable command keys.
- Bind keyboard shortcuts and palette entries to the same command registry.
- Use ToastHost for non-blocking background outcomes; routine success can
  expire automatically, but errors that need action should remain visible.
- Put validation feedback beside the field and say how to fix it.
- Status messages describe what happened: "Exported to exports/oak_01".


## Timeline and playback

- A timeline should show the current frame, playback state, frame range and
  meaningful markers without taking over the workspace.
- Scrubbing changes the preview frame immediately; the app owns the playback
  clock, simulation stepping and cache evaluation.
- Use marker labels for key poses, simulation events, bake boundaries or
  procedural milestones. Avoid a marker for every sample.
- Keep the transport controls close to the ruler and make frame entry numeric
  as well as draggable.

## Visual restraint

- No gradients, glass effects, ornamental shadows or decorative card grids.
- Use the neutral palette for most surfaces; app accents identify the product
  and communicate selection or primary actions.
- Use surface changes and thin separators to establish editor boundaries.
- Keep corner radii small and consistent. Reserve larger radii for dialogs
  and floating overlays.
- Motion is brief and functional. Respect `Theme::reduced_motion`.

## Multi-selection inspectors

When selected objects have different numeric values, display an em dash rather
than showing one object's value as though it applied to all. A valid edit
should apply a single value to the selection, including when it matches the
representative object's current value. Reset affordances must consider every
selected object, not only the representative value. Vector fields can show
mixed state independently for X, Y and Z.

## Accessibility

- Body text contrast is at least 4.5:1 in every built-in theme (tested).
- Important boundaries, focus rings and non-text controls meet 3:1 where
  applicable.
- Never communicate meaning through colour alone.
- Maintain usable text sizes in all density modes.
