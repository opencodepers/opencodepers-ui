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
