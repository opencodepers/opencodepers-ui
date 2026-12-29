# Changelog

## 0.3.0 - 2026-12-29

### Added — 19 components

- `Toolbar`: groups related editor commands with hairline separators;
  `overflow_after(n)` moves later groups into a More menu.
- `CommandPalette` and `CommandItem`: searchable app command list with
  category, description, shortcut, icon, disabled state and keyboard
  navigation; the app owns the command registry and its effects.
- `Popover`: anchored overlay for secondary settings, closed by an outside
  click or Escape.
- `DockSpace`, `DockNode`, `DockStack` and `DockAxis`: nested horizontal and
  vertical split workspace with per-region tabs, resizable panes and an
  app-owned dock tree.
- `EditorTabBar`, `EditorTab` and `EditorTabBarResponse`: closable,
  reorderable editor tabs with active tracking and app-owned add/close events.
- `VectorInput`: aligned X/Y/Z field whose axes can be independently mixed.
- `RangeInput`: dual-ended minimum/maximum field with typing, scrubbing,
  arrow stepping and handles that cannot cross.
- `ColorInput`: colour swatch with an editable RGBA popup.
- `ColorRampEditor`, `ColorRampStop`, `ColorRampInterpolation` and
  `ColorRampResponse`: editable colour ramp with alpha preview, ordered stops,
  RGB or constant interpolation and add, move and delete actions.
- `AssetBrowser`, `AssetItem`, `AssetSort`, `AssetView` and
  `AssetBrowserResponse`: searchable list and grid browser with sorting,
  optional thumbnails and stable-key selection.
- `DataTable`, `TableRow`, `TableCell` and `TableColumn`: typed text, number,
  boolean and badge cells, per-column visibility, all-cell filtering,
  Shift-click multi-column sorting and app-owned row context menus. String
  rows keep working with `TableRow::new`.
- `CurveEditor`, `CurvePoint`, `CurveInterpolation` and
  `CurveEditorResponse`: editable curve with Linear, Smooth and Step
  interpolation.
- `NodeCanvas`, `GraphNode`, `GraphPort`, `GraphConnection`,
  `GraphCanvasView`, `GraphEndpoint`, `GraphPortDirection`,
  `GraphPortKind` and `NodeCanvasResponse`: node graph with typed sockets,
  compatible wire creation, selectable and deletable wires, node dragging,
  pan and zoom, Shift-click multi-selection, marquee selection, fit and focus
  keys, and an optional clickable minimap.
- `Timeline`, `TimelineMarker` and `TimelineResponse`: transport buttons,
  frame field, draggable ruler and clickable markers; playback stays in the
  app.
- `TimelineTrackEditor`, `TimelineTrack`, `TimelineKeyframe`,
  `KeyframeInterpolation`, `TimelineKeySelection` and
  `TimelineTrackEditorResponse`: named property lanes with draggable
  keyframes and Constant, Linear or Bezier interpolation.
- `ToastHost`, `ToastMessage`, `ToastTone`, `ToastPlacement` and
  `ToastHostResponse`: timed and persistent notifications.
- `ProfilerPanel`, `ProfileMetric`, `ProfileStats`, `ProfileStatus` and
  `ProfilerPanelResponse`: selectable metric histories with current, average
  and peak values, warning and critical thresholds and a persistent list
  splitter.
- `StatusBar`: one-line footer with left and right slots for hints, counts and
  readouts.
- `TreeView` and `TreeNode`: hierarchical outliner with keyboard
  expand/collapse and stable keys.
- `NumberInput::mixed()`: shows an em dash when selected items differ; the
  first edit becomes the new value.
- `primitives::reset_to_default` and `reset_to_default_if`: reset buttons for
  inspector rows that stay in place and disable when the value is default.
- Success and warning colour roles (`Palette::success`, `success_soft`,
  `success_text`, `on_success`, `warning`, `warning_soft`, `warning_text`,
  `on_warning`), `BadgeTone::Success`, `BadgeTone::Warning`,
  `BadgeTone::Info`, `BannerTone::Success` and `BannerTone::Warning`.
- OpenEmber is now a first-class Rust accent preset, with the same accessible
  colour values used by the DOM web package.
- Browser renderers: compile the same egui app to WebAssembly with Eframe
  WebRunner, or use the framework-free DOM package for native HTML controls
  and responsive editor layouts. CI tests the DOM package and builds a
  self-contained WASM playground artifact.
- DOM web package `@opencodepers/ui-web`: semantic CSS tokens, responsive
  editor layouts, controls, inspector rows, tabs, tables, status bars and
  optional keyboard and pointer behaviours for command palettes, asset
  browsers, node canvases, timelines, table sorting and filtering, curve
  editors, colour ramps, toasts, splitters, tabs and mobile panel switching.
  Includes an optional Primer compatibility bridge, a live browser demo and
  Node smoke tests.
- Native/browser target-specific eframe features to keep X11 and Wayland out
  of WebAssembly builds.
- Guides for the browser build, browser adoption, the design language and
  workspace examples, including platform service adapters and reuse across
  Grove, Stream, Muslin and OpenEmber.

### Changed

- Neutral palette values are retuned in dark and light modes, and control
  and overlay corner radii are now 6 and 8 points (were 4 and 4).
- Neutral and secondary buttons rest on the panel surface with stronger
  outlines, and section headers are flat with a bottom divider instead of a
  rounded box.
- The showcase components page is now a browser: a grouped sidebar, one
  component per page with its variants, the three densities, controls and code.
- All three densities are tighter, closer to Blender. Compact controls are
  22 points high with 12.5 point text (were 26 and 14).
- Scroll bar handles use the control colour instead of the text colour.
- Interface font is now Inter (was Source Sans 3), hinted vertically only
  with sub-pixel positioning, for even spacing and cleaner small text.
- The web playground no longer renders below one device pixel per point, so
  a zoomed-out browser cannot shrink text into mush.

### Fixed

- `Scroll::vertical()` scrolled sideways instead of down.

## 0.2.0 — 2026-12-26

The kit grows from 10 to 23 components, and every built-in accent now meets
WCAG AA contrast for body text, large text and control outlines.

### Added — 13 components

- `Checkbox`: square on/off control with a label.
- `Radio` and `RadioGroup`: one choice from a small set; arrow keys move and
  wrap, disabled options are skipped.
- `Segmented`: two to five exclusive options in one bar, one Tab stop.
- `Badge` and `BadgeTone`: read-only status, count or version labels.
- `ProgressBar`: determinate bar with label and percentage.
- `Spinner`: indeterminate activity arc; still when `reduced_motion` is set.
- `Banner`, `BannerTone`, `BannerOutcome`: inline status with an optional
  action and dismiss button.
- `Modal` and `ModalResponse`: centred dialog over a dimmed backdrop; Escape,
  the backdrop and the close button ask the app to close it.
- `ContextMenu` and `MenuItem`: right-click menu with icons, shortcut hints,
  danger rows, disabled rows and check marks.
- `ListRow`: selectable list/tree row with icon, detail and indent.
- `Scroll`: styled scroll area (slim solid bar, optional frame, max size,
  forced offset).
- `Splitter`, `SplitterAxis` and `SplitterResponse`: draggable two-pane split
  with arrow-key resize and double-click reset.
- `AccentPicker`: swatch row for accent presets, with arrow-key movement.

Every new component has hover, pressed, focused and disabled states, an
accessibility role and name, a `docs/components.md` entry and a showcase
gallery section.

### Changed — contrast

- Dark palette: `text_faint` 0x9C9C9C, `border_strong` 0x808080.
- Light palette: `text_faint` 0x6E6E6E, `border_strong` 0x7A7A7A,
  `accent_text` darkened 18 %, danger 0xC9252D (hover 0xB81F27, active
  0xA81A22).
- Accent `on_dark` values raised for CORE, GROVE, STREAM and MUSLIN.
- New `Palette::danger_text()` for error messages (dark mode mixes the danger
  fill with white so text stays legible on panels).
- `TextInput` rest outline now uses `border_strong`; error outline uses
  `danger_text()`.
- The theme test computes WCAG ratios for every accent in both modes and
  fails below 4.5:1 for body text or 3:1 for large text and control outlines.

### Changed — other

- `Theme::apply` styles scroll bars from the palette (solid, slim, minimum
  handle length).
- `primitives::step_enabled` helper for arrow keys that skip disabled items.
- The showcase is now also a library (`showcase::app`), and `xtask/shots`
  renders headless screenshots with egui_kittest's wgpu backend.
- CI also runs on version tags (`v*`).

### Docs

- New [adoption guide](docs/ADOPTION.md).
- New [component reference](docs/components.md) entries and
  [theming notes](docs/theming.md) on contrast.
- Showcase screenshots in `docs/shots/showcase/` at 1440x900 and 1280x800.

### Tests

54 tests: 10 unit, 10 widget interaction, 10 new-component interaction
(accessibility tree) and 24 doctests.

### Compatibility

The public API of 0.1.0 is unchanged. `Icon::Edit` does not exist; nothing was
renamed or removed.

## 0.1.0

Initial release: 10 components (button, icon button, text input, number input,
slider, toggle, dropdown, tabs, section header, tooltip), four accents (CORE,
GROVE, STREAM, MUSLIN), three densities, dark and light modes, and the
showcase app.
