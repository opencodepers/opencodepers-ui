# Theming and density

A Theme is an Accent (app identity), a Mode (dark or light) and a Density.
The Palette also exposes semantic success, warning and danger roles. install
applies a theme to the whole egui app; theme::scope applies one to part of the UI.
The companion DOM package maps the same roles to CSS custom properties.

## Built-in accents

`CORE` (Adobe blue), `GROVE` (green), `STREAM` (indigo), `MUSLIN` (magenta).
Greys are neutral and shared by every app.

## Web mapping

Set data-op-mode, data-op-accent and data-op-density on the DOM app root.
These correspond directly to Mode, Accent and Density. Components should use
semantic variables such as --op-surface and --op-accent-text rather than
hard-coded values. See docs/web-adoption.md.

## A new app

```rust
pub const TERRANE: Accent = Accent {
    name: "Terrane",
    fill: 0x8A6116,    // filled controls; white text must reach 4.5:1
    on_dark: 0xF0B84A, // accent lines and text on dark panels
};
```

The test in `theme.rs` checks contrast; add your accent to its list.

## Contrast

Every built-in accent (CORE, GROVE, STREAM, MUSLIN) meets WCAG AA in both
modes:

| Pair | Minimum |
|---|---|
| Body text on canvas, surface, panel, well and overlay; control and hover fills; placeholder; error text; `on_accent`, `on_success`, `on_warning` and `on_danger` | 4.5:1 |
| Large text (headings) and accent/status text on its wash; control outlines (`border_strong`), focus rings and error outlines (`accent_text`, `danger_text()`) | 3:1 |

`cargo test -p opencodepers-ui theme::tests::text_contrast` computes the ratios
from the palette and fails if any pair drops below its line.

Notes:

- An accent fill (`accent`, used behind `on_accent` text) is not required to
  reach 3:1 against the dark surface: the fill must be dark enough for white
  text to reach 4.5:1, which puts it below 3:1 against the dark canvas. This
  is the documented tradeoff. Controls that sit on a surface use
  `accent_text` outlines and the accent wash (`accent_soft`) instead.
- The subtle `border` token is decorative (separators between same-colour
  panels). Where a boundary carries meaning, components use `border_strong`
  or `accent_text`.
- `Palette::danger_text()` returns the error text colour: in dark mode it is
  the danger fill mixed 45 % towards white so it reaches 4.5:1 on dark
  surfaces; in light mode it is the danger fill.

| Token | Dark | Light |
|---|---|---|
| `text` | 0xF5F5F5 | 0x202020 |
| `text_faint` | 0xA0A0A0 | 0x6A6A6A |
| `border_strong` | 0x858585 | 0x767676 |
| `accent_text` (light mode) | `on_dark` | accent mixed 18 % towards black |
| `danger` / `danger_hover` / `danger_active` (light mode) | unchanged | 0xC9252D / 0xB81F27 / 0xA81A22 |
| `on_dark` CORE / GROVE / STREAM / MUSLIN / OPENEMBER | 0x94C8FF / 0x7CDDB4 / 0xC0C0FF / 0xFFB0D4 / 0xFFB38A | same |

When you add an accent, run the contrast test and add it to the preset list
in `tokens.rs` and the browser parity test.


### Semantic status roles

Use these roles for meaning, not decoration:

| Role | Use |
|---|---|
| Accent | Current product selection or active operation |
| Success | Saved, baked, ready or completed |
| Warning | Needs attention, degraded quality or pending action |
| Danger | Failed operation or destructive state |
| Neutral | Counts, versions and passive metadata |

| Token | Dark | Light |
|---|---|---|
| success / on_success | 0x176B4D / white | 0x1A684E / white |
| success_text / success_soft | 0x7CDDB4 / 0x243B33 | 0x15543F / 0xDDE7E4 |
| warning / on_warning | 0x805600 / white | 0x805100 / white |
| warning_text / warning_soft | 0xF2C36D / 0x41361E | 0x704600 / 0xEAE4DA |

BadgeTone exposes Neutral, Accent, Info, Success, Warning and Danger. Use
text and iconography as well as colour to communicate status.

## Density

| | Comfortable | Compact | Dense |
|---|---|---|---|
| Control height | 32 | 26 | 22 |
| Horizontal padding | 12 | 10 | 8 |
| Gap | 8 | 5 | 3 |
| Tab height | 34 | 28 | 24 |
| Label column | 112 | 96 | 88 |
| Text | 14 | 13 | 12 |

All values are in `Metrics::new`. Size your own panels from
`ui.theme().metrics` so layouts follow density.

## Shape and motion

Controls use a 6-point radius and floating overlays use an 8-point radius.
Keep docked editor boundaries square or lightly softened; save larger corners
for transient overlays. Motion durations remain functional rather than decorative.


Hover takes 80 ms and state changes 140 ms. Set `theme.reduced_motion = true`
to turn both off.
