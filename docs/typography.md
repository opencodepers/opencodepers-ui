# Typography

**Inter** for the interface and values, **Source Code Pro** for code,
paths and shortcuts. Both are open source families (SIL OFL 1.1). Inter is
drawn for screens and is the font Blender's interface uses.

Use a role, not a size: `ui.theme().font(TextRole::Title)`.

| Role | Weight | Comfortable / Compact / Dense | For |
|---|---|---|---|
| Heading | Semibold | 21 / 20 / 19 | dialog titles, empty states |
| Title | Semibold | 15 / 14 / 13 | panel headings |
| Body | Regular | 15 / 14 / 13 | text and values |
| Label | Semibold | 15 / 14 / 13 | buttons, tabs |
| Detail | Regular | 13 / 12.5 / 12 | help, status |
| Code | Source Code Pro | 12 / 11.5 / 11 | numbers in logs, paths, shortcuts |

Glyphs are hinted vertically only, with sub-pixel horizontal positioning, so
baselines stay sharp and spacing stays even. Straight icon strokes snap to
whole pixels. Below one device pixel per point (a zoomed-out browser) any UI
text gets rough; the web playground refuses to draw that small.

Sentence case everywhere. No all-caps headings.
