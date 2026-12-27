# Components

The library currently exposes **30 reusable components**. Widgets are added
with ui.add(...); composite components such as Toolbar, StatusBar,
SectionHeader, Banner, Modal, ContextMenu, Splitter, Popover, Scroll, TreeView and
DataTable use .show(...) where documented.

All components read semantic theme tokens and follow Comfortable, Compact
and Dense metrics. Interactive controls expose clear keyboard focus,
disabled states and accessible names.

property_row(ui, "Height", |ui| ..) from primitives gives the aligned
inspector label column. Prefer this over hand-positioning labels and inputs.

## Buttons and toolbars

### Button

    ui.add(Button::primary("Generate").shortcut("Ctrl+G"));
    ui.add(Button::new("Save").icon(Icon::Check));
    ui.add(Button::subtle("Cancel"));
    ui.add(Button::destructive("Delete").full_width());

### Icon button

    ui.add(IconButton::new(Icon::Grid, "Ground grid").selected(grid).shortcut("H"));
    ui.add(IconButton::new(Icon::Plus, "Add").variant(ButtonVariant::Secondary));

The label is required: it is the tooltip and accessible name.

### Toolbar

    Toolbar::new()
        .group(|ui| {
            ui.add(IconButton::new(Icon::Cursor, "Select"));
            ui.add(IconButton::new(Icon::Move, "Move"));
            ui.add(IconButton::new(Icon::Rotate, "Rotate"));
        })
        .separator()
        .group(|ui| {
            ui.add(IconButton::new(Icon::Grid, "Grid"));
            ui.add(IconButton::new(Icon::Cube, "Wireframe"));
        })
        .overflow_after(1)
        .show(ui);

A toolbar groups related editor commands and separates groups with a hairline.
Use subtle icon buttons for frequent tools and reserve primary buttons for
the most important operation. Tool labels must remain available as tooltips.
overflow_after(n) keeps the first n groups inline and moves the rest to a More
menu. The cutoff is explicit; width-aware adaptive overflow and drag-customised
tool shelves are not included yet.

### Popover

    let trigger = ui.add(IconButton::new(Icon::Sliders, "Viewport options"));
    Popover::new(&trigger)
        .title("Viewport options")
        .width(260.0)
        .show(ui, |ui| {
            ui.add(Toggle::new(&mut overlays).label("Overlays"));
        });

A floating panel anchored to its trigger. It automatically chooses an alignment
that fits the available screen space, closes on Escape or an outside click,
and remains open while interacting with its contents. Use it for secondary
settings and contextual controls; use Modal for blocking decisions.

## Numeric and text inputs

### Text input

    ui.add(TextInput::new(&mut path).error(path.is_empty()));
    ui.add(TextInput::search(&mut query).hint("Filter layers"));
    ui.add(TextInput::editable(&mut name).label("Object name"));

Search: Escape or the clear button empties it. Editable: double-click, Enter
or F2 to edit; Enter or clicking away commits; Escape cancels.

### Number input

    ui.add(
        NumberInput::new(&mut height)
            .inline("Height")
            .range(1.0..=14.0)
            .step(0.1)
            .decimals(2)
            .unit("m")
            .default_value(8.0),
    );

A Blender-style value field: drag to scrub, click to type, and use the arrow
keys to step. Shift gives finer adjustment; Ctrl/Cmd snaps. Backspace resets
when a default is supplied. join(Join::Top) and primitives::stack join
related values into a compact block.

For multi-selection inspectors, use .mixed_value(true) to show an em dash when
the selected objects have different values. On the first valid typed edit,
the widget marks the response changed, even when the entered number matches
the representative value. Apply that value to every selected object in the
app and recompute the mixed state for the next frame.

### Vector input

    ui.add(
        VectorInput::new(&mut location)
            .label("Location")
            .unit("m")
            .range(-10000.0..=10000.0)
            .step(0.01)
            .decimals(3)
            .default_value([0.0, 0.0, 0.0]),
    );

Three aligned X/Y/Z scrub fields backed by NumberInput. Use it for transforms,
directions, dimensions and other triplets. Each axis supports direct entry and
drag scrubbing. The array is updated in place. Use .mixed_value([true, false,
true]) to display mixed state independently for each axis. The parent app
must propagate edits to the selected objects and update the mixed flags.

Reset any value beside its inspector field with the shared helper:

    primitives::reset_to_default(ui, &mut height, &8.0, "Reset height");

For multi-selection, tell the helper when any selected object needs a reset,
even when the representative value is already at its default:

    primitives::reset_to_default_if(
        ui,
        &mut height,
        &8.0,
        "Reset selected heights",
        any_selected_value_is_modified,
    );

The helpers keep a disabled reset affordance in place when no reset is needed
and return true after restoring the representative value. The app should then
propagate the reset to every selected object.

### Slider

    ui.add(Slider::new(&mut spread, 0.0..=90.0).inline("Spread").unit("°"));

A bounded value field with a fill bar. Dragging the full width covers the range.

## Selection and hierarchy

### Dropdown

    ui.add(Dropdown::new("species", &mut index, &["Oak", "Birch"]).searchable());

The index is the selected position. Enter, Space or Down opens; Up/Down move;
Enter picks; Escape or click outside closes. The ID must be unique in its panel.

### Toggle and checkbox

    ui.add(Toggle::new(&mut wind).label("Animate"));
    ui.add(Toggle::new(&mut snap).label("Snap to grid").checkbox());
    ui.add(Checkbox::new(&mut apply).label("Apply to children"));

Use Toggle for a setting that takes effect immediately and Checkbox for
form-like options.

### Radio and segmented

    ui.add(RadioGroup::new(&mut quality, &["Draft", "Final", "Archive"]).label("Quality"));
    ui.add(
        Segmented::new(&mut view, &[Segment::new("List"), Segment::new("Grid")])
            .label("View"),
    );

Use radio groups for visible choices and Segmented for compact mutually
exclusive modes.

### Tabs

    ui.add(Tabs::new(&mut tab, &[
        Tab::new("Shape").icon(Icon::Cube),
        Tab::new("Foliage").icon(Icon::Leaf),
        Tab::new("Export").icon(Icon::Export),
    ]));
    ui.add(Tabs::new(&mut inspector_tab, &tabs).vertical());

The vertical form creates a Blender-style icon tab rail. The selected tab is
the only Tab stop; arrow keys move between tabs.

### List row and TreeView

    ui.add(ListRow::new("Trunk").icon(Icon::Cube).detail("12 branches").selected(on));

    let nodes = [
        TreeNode::new("scene", "Scene").icon(Icon::Cube).expanded(true),
        TreeNode::new("oak", "English oak").icon(Icon::Leaf).parent("scene").expanded(true),
        TreeNode::new("trunk", "Trunk").icon(Icon::Cube).parent("oak").detail("6.2 m"),
    ];
    let mut selected = Some("oak".to_owned());
    TreeView::new(&nodes, &mut selected).show(ui);

Tree nodes are supplied in display order with stable unique keys. Use
.parent(key) to nest a row. Disclosure state is stored per widget.
Up/Down moves focus; Left/Right collapses or expands groups. Missing parents
and parent cycles are kept hidden rather than panicking.

## Data and layout

### DataTable

    let columns = [
        TableColumn::new("Object").width(180.0),
        TableColumn::new("Type").width(100.0),
        TableColumn::new("Vertices").align(egui::Align::Max),
        TableColumn::new("State").sortable(false),
    ];
    let rows = [
        TableRow::new("oak", &["Oak mesh", "Mesh", "12,480", "Ready"]),
        TableRow::new("pine", &["Pine mesh", "Mesh", "8,120", "Ready"]),
    ];
    DataTable::new(&columns, &rows, &mut selected)
        .max_height(260.0)
        .row_height(24.0)
        .empty_label("No scene objects")
        .show(ui);

A sortable, selectable table with row virtualisation. Fixed-width columns use
.width(points); unspecified columns share remaining width. Header clicks
sort ascending/descending, numeric-looking cell values sort numerically, and
text sorts case-insensitively. Use stable unique row keys. Up/Down moves
selection while a visible row has keyboard focus. The first version uses
string cells; richer typed cell renderers are a future extension.

### SectionHeader

    SectionHeader::new("Trunk")
        .actions(|ui| { ui.add(IconButton::new(Icon::Undo, "Reset")); })
        .show(ui, |ui| { /* aligned properties */ });
    SectionHeader::new("Outliner").fixed().show(ui, |ui| {});

Collapsible inspector groups use compact headings and subtle separators rather
than nested decorative cards. Click, Enter or Space toggles; Left collapses,
Right expands. State is remembered per title; use ui.push_id if two
sections share one title.

### Splitter and Scroll

    Splitter::horizontal(&mut width, 120.0..=420.0)
        .default_size(220.0)
        .label("Outliner split")
        .show(ui, |ui| { /* outliner */ }, |ui| { /* viewport */ });

    Scroll::vertical()
        .id_salt("outliner")
        .max_height(260.0)
        .show(ui, |ui| { /* rows */ });

Splitters resize editor regions. Scroll provides the themed egui scroll area.

## Appearance

### ColorInput

    ui.add(ColorInput::new(&mut base_color).label("Base colour"));

A colour swatch with an editable RGBA popup. Use for materials, lights,
vertex colours and simulation parameters. The editor retains egui's alpha
support.

### AccentPicker

    const ACCENTS: [Accent; 4] = [CORE, GROVE, STREAM, MUSLIN];
    ui.add(AccentPicker::new(&mut index, &ACCENTS).label("App accent").names(true));

## Feedback and status

### Badge

    ui.add(Badge::new("Saved").tone(BadgeTone::Success).icon(Icon::Check));
    ui.add(Badge::new("Needs review").tone(BadgeTone::Warning).icon(Icon::Alert));
    ui.add(Badge::new("2 errors").tone(BadgeTone::Danger).icon(Icon::Alert));

Badges are read-only status labels. Tones are Neutral, Accent, Info, Success,
Warning and Danger. State is expressed with both text and colour.

### ProgressBar, Spinner and Banner

    ui.add(ProgressBar::new(done).label("Baking cache").show_value(true));
    ui.add(Spinner::new().label("Loading scene"));
    Banner::new("Mesh exported to exports/oak_01")
        .tone(BannerTone::Accent)
        .show(ui);

### StatusBar

    StatusBar::new()
        .left(|ui| {
            ui.label("Move tool  ·  G");
        })
        .right(|ui| {
            ui.label("12,480 vertices");
            ui.add(Badge::new("GPU ready").tone(BadgeTone::Success));
        })
        .show(ui);

A one-line editor footer with left and right slots. Use it for contextual
shortcut help, selection counts, playback frame, warnings and performance
readouts. Keep it informational; actions belong in the toolbar or inspector.

### Tooltip, Modal and ContextMenu

    ui.add(button).tooltip_keys("Duplicate", "Ctrl+D");
    let out = Modal::new("Rename layer").show(ui.ctx(), |ui| {
        ui.add(TextInput::new(&mut name).label("Name"));
    });
    ContextMenu::new(&row).show(ui, |ui| {
        ui.add(MenuItem::new("Rename").shortcut("F2"));
        ui.add(MenuItem::new("Delete").danger());
    });

Tooltips name and explain controls. Modal owns an overlay interaction while
the app owns its open flag. Context menus attach commands to the item that was
right-clicked.

## Known limits

- Toolbar supports explicit group-count overflow; width-aware adaptive
  overflow and drag-customisation are not included yet.
- DataTable uses string cells and basic numeric/text sorting; typed cells,
  custom delegates and multi-column sorting are future work.
- Popover is an anchored panel, not a dockable or detachable editor.
- Mixed-value edit propagation across multiple scene objects belongs to the app.
- TreeView is a compact outliner, not a full virtualised scene graph.
- Context menus do not have nested submenus.
- Banner is inline; a stacked toast host is not included yet.
- Screen-reader output has been tested through egui's accessibility tree,
  not with a real screen reader.
