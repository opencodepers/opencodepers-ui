# Changelog

## Unreleased

### Added

- OpenEmber is now a first-class Rust accent preset, with the same accessible
  colour values used by the DOM web package.
- Browser renderers: compile the same egui app to WebAssembly with Eframe
  WebRunner, or use the framework-free DOM package for native HTML controls
  and responsive editor layouts. CI tests the DOM package and builds a
  self-contained WASM playground artifact.
- Native/browser target-specific eframe features to keep X11 and Wayland out
  of WebAssembly builds.
- A browser integration guide covering platform service adapters, browser
  constraints and reuse across Grove, Stream, Muslin and OpenEmber.

### Changed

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
