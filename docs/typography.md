# Typography

**Source Sans 3** for the interface and values, **Source Code Pro** for code,
paths and shortcuts. Both are Adobe's open source families (SIL OFL 1.1).

Use a role, not a size: `ui.theme().font(TextRole::Title)`.

| Role | Weight | Comfortable / Compact / Dense | For |
|---|---|---|---|
| Heading | Semibold | 21 / 20 / 19 | dialog titles, empty states |
| Title | Semibold | 15 / 14 / 13 | panel headings |
| Body | Regular | 15 / 14 / 13 | text and values |
| Label | Semibold | 15 / 14 / 13 | buttons, tabs |
| Detail | Regular | 13 / 12.5 / 12 | help, status |
| Code | Source Code Pro | 12 / 11.5 / 11 | numbers in logs, paths, shortcuts |

Crisp by default: glyphs are hinted to the pixel grid with no sub-pixel positioning, and
straight icon strokes snap to whole pixels.

Sentence case everywhere. No all-caps headings.
