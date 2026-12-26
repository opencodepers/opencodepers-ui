# Theming and density

A `Theme` is an `Accent` (app identity), a `Mode` (dark or light) and a
`Density`. `install` applies it to the whole app; `theme::scope` applies one to
part of the UI.

## Built-in accents

`CORE` (Adobe blue), `GROVE` (green), `STREAM` (indigo), `MUSLIN` (magenta).
Greys are neutral and shared by every app.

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
| Body text on canvas, surface, panel, well and overlay; control and hover fills; placeholder; error text; `on_accent` and `on_danger` | 4.5:1 |
| Large text (headings) and accent text on its wash; control outlines (`border_strong`), focus rings and error outlines (`accent_text`, `danger_text()`) | 3:1 |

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
| `text` | 0xE8E8E8 | 0x1C1C1C |
| `text_faint` (was 0x8A8A8A dark / 0x8E8E8E light) | 0x9C9C9C | 0x6E6E6E |
| `border_strong` (was 0x6E6E6E / 0x8E8E8E) | 0x808080 | 0x7A7A7A |
| `accent_text` (light mode) | `on_dark` | accent mixed 18 % towards black |
| `danger` / `danger_hover` / `danger_active` (light mode) | unchanged | 0xC9252D / 0xB81F27 / 0xA81A22 |
| `on_dark` CORE / GROVE / STREAM / MUSLIN | 0x94C8FF / 0x7CDDB4 / 0xC0C0FF / 0xFFB0D4 | same |

When you add an accent, run the contrast test and add it to the list in
`theme.rs`.

## Density

| | Comfortable | Compact | Dense |
|---|---|---|---|
| Control height | 32 | 26 | 22 |
| Horizontal padding | 12 | 9 | 7 |
| Gap | 8 | 5 | 3 |
| Tab height | 36 | 30 | 25 |
| Label column | 112 | 100 | 90 |
| Text | 15 | 14 | 13 |

All values are in `Metrics::new`. Size your own panels from
`ui.theme().metrics` so layouts follow density.

## Motion

Hover takes 80 ms and state changes 140 ms. Set `theme.reduced_motion = true`
to turn both off.
