# Typography

The kit uses **Inter** for interface text and values, and **Source Code Pro**
for code, paths, numeric diagnostics and shortcuts. Both are bundled open
families under SIL OFL 1.1. Keep the type system deliberately small: the
hierarchy comes from weight, spacing and placement before it comes from size.

Use a semantic role, not a hard-coded size:
`ui.theme().font(TextRole::Title)`.

| Role | Weight | Comfortable / Compact / Dense | Use |
|---|---|---|---|
| Heading | Semibold | 20 / 19 / 18 | Dialog titles and major empty states |
| Title | Semibold | 14 / 13 / 12 | Editor and inspector section titles |
| Body | Regular | 14 / 13 / 12 | Interface text and values |
| Label | Semibold | 14 / 13 / 12 | Buttons, tabs and field labels |
| Detail | Regular | 12 / 11.5 / 11 | Help, metadata and status |
| Code | Regular | 11 / 10.5 / 10 | Paths, shortcuts and technical values |

## Rules

- Use sentence case. Avoid all-caps labels and unnecessary letter spacing.
- Keep numeric values and units visually grouped.
- Use the code face only when monospaced alignment or technical context helps.
- Do not use tiny text to make a panel fit. Prefer a denser layout or scrolling.
- Reserve semibold for hierarchy and control labels; do not bold every row.
- Keep line height comfortable for reading, even in Dense mode.

Glyphs are hinted vertically with sub-pixel horizontal positioning. The browser
playground keeps text at a readable device-pixel size rather than shrinking
the whole interface below legibility.
