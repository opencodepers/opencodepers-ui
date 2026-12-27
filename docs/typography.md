# Typography

**Inter** for the interface and values, **Source Code Pro** for code,
paths and shortcuts. Both are open source families (SIL OFL 1.1). Inter is
drawn for screens and is the font Blender's interface uses.

Use a role, not a size: `ui.theme().font(TextRole::Title)`.

| Role | Weight | Comfortable / Compact / Dense | For |
|---|---|---|---|
| Heading | Semibold | 19.5 / 18.5 / 18 | dialog titles, empty states |
| Title | Semibold | 13.5 / 12.5 / 12 | panel headings |
| Body | Regular | 13.5 / 12.5 / 12 | text and values |
| Label | Semibold | 13.5 / 12.5 / 12 | buttons, tabs |
| Detail | Regular | 12 / 11.5 / 11 | help, status |
| Code | Source Code Pro | 11 / 10.5 / 10 | numbers in logs, paths, shortcuts |

Glyphs are hinted vertically only, with sub-pixel horizontal positioning, so
baselines stay sharp and spacing stays even. Straight icon strokes snap to
whole pixels. Below one device pixel per point (a zoomed-out browser) any UI
text gets rough; the web playground refuses to draw that small.

Sentence case everywhere. No all-caps headings.
