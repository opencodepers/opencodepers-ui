# Components

All components are `egui::Widget`s (use `ui.add`), except `SectionHeader`
(`show`). Every one follows the theme's density, has hover, pressed and focus
states, and greys out inside `ui.add_enabled(false, ..)` or
`ui.add_enabled_ui(false, ..)`. Tab moves between controls.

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

## Known limits

- Disclosure animation: section bodies open instantly.
- Stepper buttons and the search clear button repeat only on separate clicks.
- Screen-reader output has been tested through egui's accessibility tree, not
  with a real screen reader.
