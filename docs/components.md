# Components

The library currently exposes **42 reusable component families**. Widgets are added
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

### Command palette

    let commands = [
        CommandItem::new("file.save", "Save project")
            .category("File")
            .shortcut("Ctrl+S"),
        CommandItem::new("viewport.grid", "Toggle ground grid")
            .category("Viewport")
            .shortcut("Shift+H"),
    ];

    if let Some(command_key) =
        CommandPalette::new(&commands, &mut query, &mut selected)
            .show(ctx, &mut palette_open)
    {
        run_command(&command_key);
    }

CommandItem supports a stable key, label, description, category, icon,
shortcut and enabled state. Search matches labels, keys, descriptions and
categories. The palette filters immediately, skips disabled entries during
keyboard navigation, returns the chosen key to the app and closes on Escape,
outside click or selection. The app owns the command registry, open flag and
actual effects; keep the registry stable and do not rebuild it from transient
selection state.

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

### RangeInput

    ui.add(
        RangeInput::new(&mut min_density, &mut max_density, 0.0..=1.0)
            .label("Density")
            .step(0.01)
            .decimals(2),
    );

A dual-ended range for thresholds, clipping bands, density intervals, time
windows and other bounded pairs. Each endpoint can be typed or scrubbed with
NumberInput behaviour; dragging the track moves the nearest handle, and the
minimum cannot cross the maximum. The focused track can be stepped with the
arrow keys. The app owns the meaning of the selected interval.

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

### EditorTabBar

    let mut editors = vec![
        EditorTab::new("viewport", "Viewport").icon(Icon::Cube),
        EditorTab::new("outliner", "Outliner").icon(Icon::Layers),
        EditorTab::new("shader", "Shader Editor").icon(Icon::Grid),
    ];
    let mut active = Some("viewport".to_owned());

    let result = EditorTabBar::new(&mut editors, &mut active).show(ui);
    if result.add_clicked {
        open_editor_picker();
    }
    if let Some(key) = result.closed {
        close_editor(&key);
    }

A draggable editor tab strip with active state, optional icons, close buttons
and an app-owned add action. Drag tabs to reorder them; close returns the
stable editor key so the app can dispose of the correct editor instance. The
plus button only signals the request to add an editor; the app owns the picker,
panel content, editor lifecycle and workspace persistence. Tabs without
.closable(false) can be kept pinned.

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

### NodeCanvas

    let mut nodes = vec![
        GraphNode::new("mesh", "Mesh Input", [40.0, 80.0])
            .output(GraphPort::new("geometry", "Geometry").kind(GraphPortKind::Geometry)),
        GraphNode::new("transform", "Transform", [360.0, 80.0])
            .input(GraphPort::new("geometry", "Geometry").kind(GraphPortKind::Geometry))
            .output(GraphPort::new("geometry", "Geometry").kind(GraphPortKind::Geometry)),
    ];
    let mut connections = Vec::new();
    let mut selected = None;
    let mut selected_nodes = Vec::new();
    let mut pending = None;
    let mut view = GraphCanvasView::default();

    let result = NodeCanvas::new(
        &mut nodes,
        &mut connections,
        &mut selected,
        &mut pending,
        &mut view,
    )
    .multi_selection(&mut selected_nodes)
    .minimap(true)
    .height(520.0)
    .show(ui);

GraphCanvas supports typed input/output sockets, cubic wire rendering, node
selection and dragging, middle-button panning, pointer-centred wheel zoom and
Escape to cancel a pending wire. Click an output socket and then a compatible
input socket to create a connection. Delete removes the focused node and its
connections. The canvas also returns single- and multi-selection, movement, deletion,
connection and viewport-change information. Shift-click adds or removes a
node from the multi-selection; drag on empty canvas to marquee-select nodes.
Click an empty area to clear selection, press Home to fit all nodes, and press
F to centre the selected node. Delete removes the focused node or the selected
group and all wires connected to those nodes. Click a wire to select it and
press Delete to remove only that connection. The minimap is visible by default;
click or drag inside it to recenter the main view. Disable it with
.minimap(false) for a less obstructed canvas.

GraphNode positions and GraphCanvasView are app-owned and should be saved with
the graph document. The library does not evaluate nodes, create nodes, run
commands, persist graph files or manage undo; those remain application logic.
Socket compatibility accepts identical types and GraphPortKind::Any.

Current node layouts show labelled sockets only. Collapsed nodes, socket
collections, reroute nodes, minimaps, box selection and connection editing are
future extensions.

### DataTable

    let columns = [
        TableColumn::new("Object").width(180.0),
        TableColumn::new("Type").width(100.0),
        TableColumn::new("Vertices").align(egui::Align::Max),
        TableColumn::new("State").sortable(false),
        TableColumn::new("Debug ID").visible(false),
    ];
    let oak_cells = [
        TableCell::text("Oak mesh"),
        TableCell::text("Mesh"),
        TableCell::formatted_number(12_480.0, "12,480"),
        TableCell::badge("Ready", BadgeTone::Success),
    ];
    let pine_cells = [
        TableCell::text("Pine mesh"),
        TableCell::text("Mesh"),
        TableCell::number(8_120.0),
        TableCell::boolean(true),
    ];
    let rows = [
        TableRow::typed("oak", &oak_cells),
        TableRow::typed("pine", &pine_cells),
    ];
    let mut query = String::new();
    let mut row_menu = |key: &str, ui: &mut egui::Ui| {
        if ui.add(MenuItem::new("Inspect")).clicked() {
            inspect_row(key);
        }
        if ui.add(MenuItem::new("Delete").danger()).clicked() {
            delete_row(key);
        }
    };

    DataTable::new(&columns, &rows, &mut selected)
        .row_context_menu(&mut row_menu)
        .filter(&mut query)
        .max_height(260.0)
        .row_height(24.0)
        .empty_label("No scene objects")
        .show(ui);

A sortable, selectable table with row virtualisation. An optional
.row_context_menu(callback) opens an app-owned context menu on right-click and
passes the row's stable key to the callback. Use it for Inspect, Reveal,
Duplicate and Delete actions; the table does not execute domain operations.
Fixed-width columns use
.width(points); unspecified columns share remaining width. Mark a column
.visible(false) to omit it from the current view without altering the row's
cell data or the order of other cells. .filter(&mut query) adds a search field
that matches text, displayed numeric values, booleans and badge labels across
all cells. Click a header to set the primary sort; Shift-click additional
headers to add or toggle secondary sort keys. Small rank numbers show sort
priority. Typed
numbers use their numeric values, booleans sort
false before true, and text/badge labels sort case-insensitively. Use stable
unique row keys. Up/Down moves selection while a visible row has keyboard focus.

TableRow::new remains available for existing string-only rows. TableRow::typed
accepts TableCell values: Text, Number (optionally with a formatted display
string), Boolean and Badge. Number cells should use egui::Align::Max for
right-aligned technical values. Badge cells use the shared semantic tones.
The table owns presentation and sorting; the app owns cell meaning and actions.

### AssetBrowser

    let assets = [
        AssetItem::new("oak_mesh", "English Oak", "Mesh")
            .detail("12,480 vertices")
            .icon(Icon::Cube),
        AssetItem::new("oak_bark", "Oak Bark", "Material")
            .detail("2K · PBR")
            .icon(Icon::Leaf),
    ];
    let out = AssetBrowser::new(
        &assets,
        &mut query,
        &mut selected,
        &mut view,
    )
    .sort_by(AssetSort::Name)
    .columns(4)
    .max_height(320.0)
    .show(ui);

AssetItem uses a stable key, display name, kind, optional detail, icon and
optional app-owned egui TextureHandle. AssetBrowser filters across name, kind,
key and detail; sorts by name or kind; and supports selectable list and
thumbnail-grid modes. The app owns texture loading, import actions, drag/drop
and the meaning of the selected asset. Keep asset keys stable across refreshes.

Use grid mode for visual assets such as meshes, materials, textures, fabrics
and presets. Use list mode for dense technical collections and caches.

### SectionHeader

    SectionHeader::new("Trunk")
        .actions(|ui| { ui.add(IconButton::new(Icon::Undo, "Reset")); })
        .show(ui, |ui| { /* aligned properties */ });
    SectionHeader::new("Outliner").fixed().show(ui, |ui| {});

Collapsible inspector groups use compact headings and subtle separators rather
than nested decorative cards. Click, Enter or Space toggles; Left collapses,
Right expands. State is remembered per title; use ui.push_id if two
sections share one title.

### DockSpace

    let mut layout = DockNode::split(
        DockAxis::Horizontal,
        0.22,
        DockNode::stack(vec![
            EditorTab::new("outliner", "Outliner"),
            EditorTab::new("assets", "Assets"),
        ]),
        DockNode::split(
            DockAxis::Vertical,
            0.72,
            DockNode::stack(vec![EditorTab::new("viewport", "Viewport")]),
            DockNode::stack(vec![EditorTab::new("timeline", "Timeline")]),
        ),
    );

    let result = DockSpace::new(&mut layout)
        .height(620.0)
        .min_panel_size(112.0)
        .show(ui, |panel_key, ui| {
            draw_editor_panel(panel_key, ui);
        });

    for panel_key in result.closed_panels {
        close_editor_panel(&panel_key);
    }

DockNode is a tree of tabbed DockStack leaves and horizontal/vertical splits.
Each split stores a ratio; its Splitter handle lets users resize regions.
Every leaf uses EditorTabBar for switching, closing and reordering panels.
The add button is app-owned: respond to result.add_clicked by opening your
editor picker and adding an EditorTab to the desired DockStack. Panel drawing
is also app-owned and is routed by the stable panel key.

DockSpace returns active panel keys, close requests, reorder/add events and a
combined egui Response. Store the DockNode tree in workspace preferences to
restore the layout. The component does not create editors, move tabs between
stacks, float panels into separate windows, or own panel-specific state.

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

### CurveEditor

    let mut points = vec![
        CurvePoint::new(0.0, 0.0),
        CurvePoint::new(0.35, 0.8),
        CurvePoint::new(1.0, 1.0),
    ];
    let mut selected = None;

    let out = CurveEditor::new(&mut points, &mut selected)
        .x_range(0.0..=1.0)
        .y_range(0.0..=1.0)
        .interpolation(CurveInterpolation::Smooth)
        .show(ui);

    if out.points_changed {
        update_procedural_response(&points);
    }

An editable graph for procedural responses, animation and simulation curves.
Double-click the graph to add a point, drag points to move them, use arrow
keys for fine edits and Delete to remove the selected point. Points stay
ordered along X. Interpolation modes are Linear, Smooth (smoothstep) and
Step. The component edits the data; evaluating the curve and applying it to
the app's simulation or animation system remains the app's responsibility.
At least two points are retained.

### TimelineTrackEditor

    let mut tracks = vec![
        TimelineTrack::new("wind", "Wind strength")
            .keyframe(TimelineKeyframe::new(1, 1))
            .keyframe(
                TimelineKeyframe::new(2, 48)
                    .interpolation(KeyframeInterpolation::Bezier),
            ),
    ];
    let mut frame = 48;
    let mut selected = None;

    let result = TimelineTrackEditor::new(
        &mut tracks,
        &mut frame,
        &mut selected,
        1..=240,
    )
    .show(ui);

    if result.changed {
        mark_animation_dirty();
    }

TimelineTrackEditor renders named property lanes over a shared frame range.
Double-click an empty lane to add a keyframe, drag a key to move it, click to
select it and move the playhead, and press Delete to remove a focused key.
Each keyframe has a stable ID and Constant, Linear or Bezier interpolation
metadata. The app owns evaluation, value editing, undo and playback timing.
Keyframe IDs must be unique within each track.

### Timeline

    let markers = [
        TimelineMarker::new(1, "Start"),
        TimelineMarker::new(48, "Branch bend"),
        TimelineMarker::new(120, "End"),
    ];
    let out = Timeline::new(&mut frame, &mut playing, 1..=120)
        .fps(24)
        .markers(&markers)
        .show(ui);

    if out.frame_changed {
        update_preview(frame);
    }
    if out.play_toggled {
        update_playback_clock(playing);
    }

Timeline provides previous/play/next transport, a direct frame value field,
a draggable ruler and labelled marker ticks. It clamps the current frame to
the supplied inclusive range. Markers are clickable jump targets; the ruler
supports Arrow Left/Right and Space toggles the play flag while it is focused.
Playback scheduling is deliberately owned by the app; the component only
changes the play flag and reports frame/play changes. Use it in animation,
simulation, compositing and procedural preview editors.

## Appearance

### ColorRampEditor

    let mut stops = vec![
        ColorRampStop::new(0.0, egui::Color32::BLACK),
        ColorRampStop::new(0.5, egui::Color32::from_rgb(40, 160, 130)),
        ColorRampStop::new(1.0, egui::Color32::WHITE),
    ];
    let mut selected = Some(1);

    let out = ColorRampEditor::new(&mut stops, &mut selected)
        .interpolation(ColorRampInterpolation::Rgb)
        .show(ui);

    if out.stops_changed {
        update_material_ramp(&stops);
    }

ColorRampEditor draws a ramp with an alpha checkerboard, draggable stop
markers, a selected-stop colour editor and an optional numeric position field.
Double-click the strip to add a stop; drag a marker or use the arrow keys to
move it; Delete removes the selected stop while retaining at least two stops.
The editor supports RGB interpolation and constant segments, and caps the ramp
at 64 stops. Stop data and the rendering/evaluation of the ramp stay app-owned.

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

### ProfilerPanel

    let metrics = [
        ProfileMetric::new("frame", "Frame time", "ms", &frame_ms)
            .warning_at(16.7)
            .critical_at(33.3),
        ProfileMetric::new("gpu", "GPU time", "ms", &gpu_ms)
            .warning_at(14.0)
            .critical_at(25.0),
        ProfileMetric::new("memory", "Memory", "GB", &memory_gb)
            .warning_at(8.0)
            .critical_at(12.0),
    ];

    let mut metric_list_width = 176.0;
    let result = ProfilerPanel::new(&metrics, &mut selected_metric)
        .persistent_list_width(&mut metric_list_width)
        .height(320.0)
        .show(ui);

ProfileMetric wraps an app-owned sample buffer and optional warning/critical
thresholds. The panel renders a selectable metric list, a history graph, and
current/average/peak values. Non-finite samples are ignored when calculating
statistics. Supply persistent_list_width with a mutable app-owned f32 to retain
the splitter position across frames and workspace restores. The application
remains responsible for collecting samples,
choosing units and thresholds, and retaining history between frames.

### ToastHost

    let mut toasts = Vec::new();
    toasts.push(
        ToastMessage::new(1, "Export complete", "Oak.glb was written to exports/")
            .tone(ToastTone::Success),
    );
    ToastHost::new()
        .placement(ToastPlacement::BottomRight)
        .max_visible(4)
        .show(ctx, &mut toasts);

ToastMessage is app-owned state with an ID, title, message, semantic tone and
optional lifetime. Timed messages default to five seconds; use .duration(8.0)
for a longer notice or .persistent() for a message that stays until dismissed.
ToastHost positions a stack over the workspace, shows the newest messages,
and removes expired or dismissed items from the supplied vector. It returns
the dismissed and expired IDs so the app can record or react to them. Call
show every frame while the app is running.

BannerTone now includes Neutral, Accent, Success, Warning and Danger, so
inline banners and floating notifications use the same semantic status roles.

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
- CommandPalette is a searchable launcher; the app owns command registration,
  shortcut binding and execution.
- Timeline exposes scrub/transport state; the app owns playback timing and
  keyframe data.
- ToastHost provides timed/dismissed notifications but does not persist
  notifications across app restarts.
- Mixed-value edit propagation across multiple scene objects belongs to the app.
- AssetBrowser does not own import, drag/drop or thumbnail generation; the
  application owns asset loading and handoff.
- TreeView is a compact outliner, not a full virtualised scene graph.
- Context menus do not have nested submenus.
- Banner is inline; a stacked toast host is not included yet.
- Screen-reader output has been tested through egui's accessibility tree,
  not with a real screen reader.
