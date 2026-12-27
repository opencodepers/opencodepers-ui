# Components

All components are `egui::Widget`s (use `ui.add`), except `SectionHeader`,
`Banner`, `Modal`, `ContextMenu`, `Splitter` and `Scroll` (use `show`).
`ListRow` and `MenuItem` work both ways (`ui.add(row)` or `row.show(ui)`).
Every one follows the theme's density, has hover, pressed, focused and
disabled states, and greys out inside `ui.add_enabled(false, ..)` or
`ui.add_enabled_ui(false, ..)`. Tab moves between controls.

24 components in 0.2.0: button, icon button, text input, number input,
slider, toggle, dropdown, tabs, section header, tooltip, checkbox, radio /
radio group, segmented, badge, progress bar, spinner, banner, modal, context
menu, list row, tree view, scroll area, splitter, accent picker.

`property_row(ui, "Height", |ui| ..)` from `primitives` gives the aligned
label column, and names the control inside it for screen readers. Outside a
row, pass `.label("..")` to inputs, sliders and dropdowns.

## Button
```rust
ui.add(Button::primary("Generate").shortcut("Ctrl+G"));
ui.add(Button::new("Save").icon(Icon::Check));      // secondary
ui.add(Button::subtle("Cancel"));
ui.add(Button::destructive("Delete").full_width());
```
Keyboard: Enter or Space. `shortcut` only displays the hint; your app binds it.

## Icon button
```rust
ui.add(IconButton::new(Icon::Grid, "Ground grid").selected(grid).shortcut("H"));
ui.add(IconButton::new(Icon::Plus, "Add").variant(ButtonVariant::Secondary));
```
The label is required: it is the tooltip and accessible name.

## Text input
```rust
ui.add(TextInput::new(&mut path).error(path.is_empty()));
ui.add(TextInput::search(&mut query).hint("Filter layers"));
let renamed = ui.add(TextInput::editable(&mut name)).changed();
```
Search: Escape or the clear button empties it. Editable: double-click, Enter
or F2 to edit; Enter or clicking away commits; Escape cancels.

## Number input
```rust
ui.add(NumberInput::new(&mut height).inline("Height").range(1.0..=14.0)
    .step(0.1).decimals(2).unit("m").default_value(8.0));
```
A Blender-style value field: drag, click to type, arrows on hover. See the
[UX guide](ux.md) for the full key list. `join(Join::Top)` with
`primitives::stack` joins fields into one block.

## Slider
```rust
ui.add(Slider::new(&mut droop, -0.4..=0.6).inline("Droop").step(0.01).decimals(2));
```
The same field with a fill bar for bounded values. Dragging the full width
covers the full range.

## Toggle
```rust
ui.add(Toggle::new(&mut wind).label("Wind"));              // switch
ui.add(Toggle::new(&mut wind).label("Wind").checkbox());   // in property panels
```
Click, Space or Enter. Exposed to assistive technology as a switch.

## Dropdown
```rust
ui.add(Dropdown::new("species", &mut index, &["Oak", "Birch"]).searchable());
```
`index` is the selected position. Enter, Space or Down opens; Up/Down move;
Enter picks; Escape or a click outside closes. The first argument must be
unique within the panel.

## Tabs
```rust
ui.add(Tabs::new(&mut tab, &[Tab::new("Shape").icon(Icon::Cube), Tab::new("Export").enabled(false)]));
```
Add `.vertical()` for a Blender-style icon column (Up/Down move).
The strip is one Tab stop. Left/Right and Home/End move, skipping disabled tabs.

## Section header
```rust
SectionHeader::new("Trunk")
    .actions(|ui| { ui.add(IconButton::new(Icon::Undo, "Reset")); })
    .show(ui, |ui| { /* properties */ });
SectionHeader::new("Outliner").fixed().show(ui, |ui| {});
```
Click, Enter or Space toggles; Left collapses, Right expands. Open state is
remembered per title; use `ui.push_id` if two sections share one.

## Tooltip
```rust
ui.add(button).tooltip("Bake");
ui.add(button).tooltip_keys("Duplicate", "Ctrl+D");
ui.add(button).tooltip_with(Tooltip::new("Bake").description("Writes the cache to disk."));
```
Shows on hover, and on keyboard focus when no pointer is present. Works on
disabled controls, so it can say why.

## Checkbox
```rust
ui.add(Checkbox::new(&mut snap).label("Snap to grid"));
```
Click, Space or Enter toggles. Box, check mark and label grey out when
disabled. Use `Toggle` when the choice takes effect at once; use `Checkbox`
for form-like settings.

## Radio and radio group
```rust
ui.add(Radio::new(&mut quality, 1, "Final")); // one row in your own layout
ui.add(RadioGroup::new(&mut quality, &["Draft", "Final", "Archive"]).label("Quality"));
ui.add(RadioGroup::new(&mut units, &["Meters", "Feet"]).horizontal().label("Units"));
```
Click, Space or Enter selects. Up/Down and Left/Right move and wrap; Home and
End were not added to radios (use the arrow keys). Disabled groups grey out.

## Segmented control
```rust
ui.add(Segmented::new(&mut view, &[
    Segment::new("List").icon(Icon::Grid),
    Segment::new("Grid"),
    Segment::new("Tree").enabled(false),
]).label("View"));
```
Two to five exclusive options in one bar, one Tab stop. Left/Right and
Home/End move, skipping disabled segments. Add `.full_width()` to stretch.
The selected option carries the accent wash and accent text, never colour
alone.

## Badge
```rust
ui.add(Badge::new("v0.2.0"));
ui.add(Badge::new("Saved").tone(BadgeTone::Accent).icon(Icon::Check));
ui.add(Badge::new("2 errors").tone(BadgeTone::Danger).icon(Icon::Alert));
```
Read-only status labels, never clickable. `BadgeTone` is `Neutral`,
`Accent` or `Danger`; icons are optional. Inside `add_enabled(false, ..)` the
badge keeps its shape and greys out.

## Progress bar
```rust
ui.add(ProgressBar::new(done).label("Exporting mesh").show_value(true));
ui.add(ProgressBar::new(0.3).width(160.0));
```
`done` runs 0.0 to 1.0 and is clamped; NaN counts as 0. The percentage is
shown as text when `show_value` is set, so state is never colour alone. The
value is exposed to assistive technology as a progress indicator.

## Spinner
```rust
ui.add(Spinner::new().label("Baking simulation"));
ui.add(Spinner::new().size(14.0));
```
An indeterminate arc with an optional label (also its accessible name).
`Theme::reduced_motion = true` keeps the arc still and stops repainting.

## Banner
```rust
let out = Banner::new("Mesh exported to exports/oak_01")
    .title("Export complete")
    .tone(BannerTone::Accent)
    .action("Show in folder")
    .dismissible(true)
    .show(ui);
if out.action_clicked { /* open the folder */ }
if out.dismissed { /* hide the banner */ }
```
`BannerTone` is `Neutral` (panel wash), `Accent` (accent wash) or `Danger`
(on the danger fill). Each carries an icon and text, never colour alone. The
banner is inline: the app decides when to remove it; a stacked toast host is
not included.

## Modal
```rust
let out = Modal::new("Rename layer")
    .id(("rename", window_id)) // only needed when two dialogs share a title
    .width(360.0)
    .show(ui.ctx(), |ui| {
        ui.label("Give the layer a new name.");
        ui.add(TextInput::new(&mut name).label("Name"));
    });
if out.should_close { self.open = false; }
```
A centred dialog over a dimmed backdrop, with a heading and a close button.
`should_close` is true for Escape, a backdrop click, the close button or a
call to `ui.close()`; the app owns the open flag. `.dismissible(false)` hides
the close button. The content closure's value is `out.inner`.

## Context menu
```rust
let row = ui.add(ListRow::new("Bark material").icon(Icon::Layers));
ContextMenu::new(&row).show(|ui| {
    if ui.add(MenuItem::new("Rename").icon(Icon::Cursor).shortcut("F2")).clicked() {
        rename();
    }
    ui.add(MenuItem::new("Paste").enabled(false));
    ui.add(MenuItem::new("Delete").icon(Icon::Trash).danger().shortcut("Del"));
});
```
Right-click the attached control to open. `MenuItem` has `.icon`, `.shortcut`
(a hint only; your app binds the key), `.danger()`, `.enabled(bool)` and
`.checked(bool)` for toggle rows. A click on an enabled row closes the menu;
disabled rows do nothing. Items are accessible as menu items, so Enter or
Space runs a focused row.

## List row
```rust
if ui.add(ListRow::new("Trunk").icon(Icon::Cube).detail("12 branches").selected(selected)).clicked() {
    select(0);
}
ui.add(ListRow::new("Twigs").indent(12.0).selected(false));
```
A selectable row for outliners and simple tables: optional icon, label,
right-aligned muted detail and left indent. Selected rows use the accent wash
and accent icon. A click returns `clicked()`; Enter and Space select a
focused row. There is no built-in expand/collapse or virtualisation.

## Tree view
```rust
let mut nodes = [
    TreeNode::new("oak", "English oak").icon(Icon::Leaf).expanded(true),
    TreeNode::new("trunk", "Trunk").icon(Icon::Cube).parent("oak")
        .detail("6.2 m").visibility(&mut trunk_visible),
    TreeNode::new("canopy", "Canopy").icon(Icon::Leaf).parent("oak"),
];
let mut selected = Some("oak".to_owned());
TreeView::new(&mut nodes, &mut selected).show(ui);
```

Nodes are supplied in display order with stable unique keys. Use `.parent(key)`
to nest a row. Disclosure state is remembered by egui. Up/Down moves keyboard
focus; Left/Right collapses or expands a group. An optional `.visibility(&mut
visible)` adds an eye control to the row. Selection is returned as the selected
key. Missing parents and parent cycles are kept hidden rather than panicking.

## Scroll
```rust
Scroll::vertical()
    .id_salt("outliner")
    .max_height(180.0)
    .framed(true)
    .show(ui, |ui| {
        for row in &rows { ui.label(row); }
    });
```
`Scroll::vertical()`, `Scroll::horizontal()` or `Scroll::both()`. The scroll
bar itself is styled by the theme (solid, slim, minimum handle length), so
plain `egui::ScrollArea` matches too. `.id_salt(..)` keeps scroll position per
panel; `.max_width(..)` and `.auto_shrink([w, h])` size the area;
`.framed(true)` draws a well with a 3:1 outline; `.scroll_offset(vec2(..))`
forces a position for that frame (jump-to-row, screenshots). `show` returns
`ScrollOut { inner, id, state, content_size, inner_rect }`.

## Splitter
```rust
ui.allocate_ui_with_layout(
    egui::vec2(ui.available_width(), 120.0),
    egui::Layout::top_down(egui::Align::Min),
    |ui| {
        Splitter::horizontal(&mut width, 120.0..=420.0)
            .default_size(220.0)
            .label("Outliner split")
            .show(ui, |ui| { /* first pane */ }, |ui| { /* second pane */ });
    },
);
```
`Splitter::horizontal` splits left/right (`size` is the first pane's width);
`Splitter::vertical` splits top/bottom (first pane's height). The splitter
uses the available rect, so give it a bounded area. Drag the handle; when
focused, arrows move 8 points (Shift: 2), Home restores `default_size`, and a
double-click on the handle also restores it. The size is clamped to the
range. `SplitterResponse { first, second, response }` returns both closures'
values and the handle response (`changed()` when the size moved).

## Accent picker
```rust
const ACCENTS: [Accent; 4] = [CORE, GROVE, STREAM, MUSLIN];
ui.add(AccentPicker::new(&mut index, &ACCENTS).label("App accent").names(true));
```
A row of swatches for accent presets. Click, or use Left/Right/Up/Down and
Home/End when focused. The chosen swatch gets a check mark and an accent
outline, and its name is shown when `.names(true)`. Disabled pickers grey
the swatches and keep the selection readable. Apply the choice with
`install(ctx, &Theme::new(ACCENTS[index], mode, density))`.

## Known limits

- Disclosure animation: section bodies open instantly.
- Stepper buttons and the search clear button repeat only on separate clicks.
- Context menus open on right-click; there is no submenu.
- List rows are flat: no expand/collapse, no sorting and no virtualisation.
- Banner is inline; a toast stack host is left to the app.
- Radio buttons move with arrows, not Home/End.
- Screen-reader output has been tested through egui's accessibility tree, not
  with a real screen reader.
