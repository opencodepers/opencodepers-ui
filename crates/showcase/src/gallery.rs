//! Component browser: pick one on the left, see its variants, the three
//! densities, its controls and the code.

use eframe::egui::{self, Align, Layout, Panel, Sense, vec2};
use opencodepers_ui::primitives::{self, Join};
use opencodepers_ui::*;

struct Page {
    name: &'static str,
    icon: Icon,
    about: &'static str,
    keys: &'static [(&'static str, &'static str)],
    code: &'static str,
}

const PAGES: [Page; 43] = [
    Page {
        name: "Button",
        icon: Icon::Play,
        about: "Runs a command. Use one primary button per view.",
        keys: &[("Enter, Space", "Press")],
        code: "ui.add(Button::primary(\"Grow tree\").shortcut(\"Ctrl+G\"));\nui.add(Button::destructive(\"Delete\").icon(Icon::Trash));",
    },
    Page {
        name: "Icon button",
        icon: Icon::Settings,
        about: "A compact command or toggle. The label becomes its tooltip.",
        keys: &[("Enter, Space", "Press")],
        code: "ui.add(IconButton::new(Icon::Grid, \"Ground grid\").selected(grid));",
    },
    Page {
        name: "Context menu",
        icon: Icon::Sliders,
        about: "Commands for the thing you right-click.",
        keys: &[
            ("Right-click", "Open"),
            ("Enter, Space", "Run a focused item"),
            ("Esc", "Close"),
        ],
        code: r#"ContextMenu::new(&row).show(|ui| {
    ui.add(MenuItem::new("Rename").shortcut("F2"));
    ui.add(MenuItem::new("Delete").danger());
});"#,
    },
    Page {
        name: "Command palette",
        icon: Icon::Search,
        about: "A searchable launcher for actions, tools and workspace commands.",
        keys: &[
            ("Ctrl+P", "Open from the app"),
            ("Type", "Filter commands"),
            ("Up, Down", "Navigate results"),
            ("Enter", "Run selected command"),
            ("Esc", "Close"),
        ],
        code: r#"let commands = [
    CommandItem::new("file.save", "Save project")
        .category("File")
        .shortcut("Ctrl+S"),
    CommandItem::new("viewport.grid", "Toggle ground grid")
        .category("Viewport")
        .shortcut("Shift+H"),
];
if let Some(key) = CommandPalette::new(&commands, &mut query, &mut selected)
    .show(ctx, &mut open)
{
    run_command(&key);
}"#,
    },
    Page {
        name: "Popover",
        icon: Icon::Sliders,
        about: "A floating panel anchored to its trigger for secondary settings and contextual controls.",
        keys: &[
            ("Enter, Space", "Open from the trigger"),
            ("Esc, click outside", "Close"),
        ],
        code: r#"let trigger = ui.add(IconButton::new(Icon::Sliders, "Viewport options"));
Popover::new(&trigger)
    .title("Viewport options")
    .width(260.0)
    .show(|ui| {
        ui.add(Toggle::new(&mut overlays).label("Overlays"));
    });"#,
    },
    Page {
        name: "Toolbar",
        icon: Icon::Sliders,
        about: "Compact, grouped actions for editor headers and tool shelves.",
        keys: &[
            ("Hover", "Read tooltips"),
            ("Click", "Run or toggle a tool"),
        ],
        code: r#"Toolbar::new()
    .group(|ui| {
        ui.add(IconButton::new(Icon::Cursor, "Select"));
        ui.add(IconButton::new(Icon::Move, "Move"));
    })
    .separator()
    .group(|ui| {
        ui.add(IconButton::new(Icon::Grid, "Grid"));
    })
    .show(ui);"#,
    },
    Page {
        name: "Text input",
        icon: Icon::Cursor,
        about: "Standard, searchable and rename-in-place fields.",
        keys: &[
            ("Esc", "Clear a search, or cancel a rename"),
            ("F2, double-click", "Rename"),
            ("Enter", "Commit"),
        ],
        code: "ui.add(TextInput::search(&mut query).hint(\"Search assets\"));\nui.add(TextInput::editable(&mut name));",
    },
    Page {
        name: "Number input",
        icon: Icon::Sliders,
        about: "Drag to change, click to type. Fields can be joined into a stack.",
        keys: &[
            ("Drag", "Change"),
            ("Shift / Ctrl + drag", "Precise / snap"),
            ("Esc, right-click", "Cancel a drag"),
            ("Backspace", "Reset"),
        ],
        code: "ui.add(NumberInput::new(&mut height).inline(\"Height\")\n    .range(0.0..=20.0).step(0.1).decimals(2).unit(\"m\"));",
    },
    Page {
        name: "Vector input",
        icon: Icon::Move,
        about: "Three aligned X/Y/Z values for location, rotation, scale and directions.",
        keys: &[
            ("Drag", "Scrub each axis"),
            ("Click / Enter", "Type a value"),
            ("Backspace", "Reset an axis"),
        ],
        code: "ui.add(VectorInput::new(&mut location).label(\"Location\")\n    .unit(\"m\").step(0.01).decimals(3));",
    },
    Page {
        name: "Slider",
        icon: Icon::Sliders,
        about: "A bounded value field with a fill that shows where you are.",
        keys: &[
            ("Drag", "Change"),
            ("Arrows, Page keys", "Step"),
            ("Home, End", "Range ends"),
            ("Backspace", "Reset"),
        ],
        code: "ui.add(Slider::new(&mut spread, 0.0..=90.0).inline(\"Spread\").unit(\"\u{b0}\"));",
    },
    Page {
        name: "Range input",
        icon: Icon::Sliders,
        about: "A two-ended range with directly editable endpoints and a draggable shared track.",
        keys: &[
            ("Drag a handle", "Move one endpoint"),
            ("Click a value", "Type a precise endpoint"),
            ("Left / Right", "Step the focused endpoint"),
            ("Shift", "Fine adjustment"),
        ],
        code: r#"ui.add(
    RangeInput::new(&mut low, &mut high, 0.0..=1.0)
        .label("Density")
        .step(0.01)
        .decimals(2),
);"#,
    },
    Page {
        name: "Dropdown",
        icon: Icon::ChevronDown,
        about: "One choice from a list, with optional search.",
        keys: &[
            ("Enter, Down", "Open"),
            ("Up, Down", "Move"),
            ("Enter", "Choose"),
            ("Esc", "Close"),
        ],
        code: "ui.add(Dropdown::new(\"noise\", &mut index, &options).searchable());",
    },
    Page {
        name: "Toggle",
        icon: Icon::Check,
        about: "On or off. Use the checkbox form inside property panels.",
        keys: &[("Space, Enter", "Flip")],
        code: "ui.add(Toggle::new(&mut wind).label(\"Animate\").checkbox());",
    },
    Page {
        name: "Checkbox",
        icon: Icon::Check,
        about: "A setting that is on or off, applied with the rest of a form.",
        keys: &[("Space, Enter", "Flip")],
        code: r#"ui.add(Checkbox::new(&mut snap).label("Snap to grid"));"#,
    },
    Page {
        name: "Radio group",
        icon: Icon::Check,
        about: "One choice from a small set, with every option visible.",
        keys: &[("Arrows", "Move and wrap"), ("Space, Enter", "Select")],
        code: r#"ui.add(RadioGroup::new(&mut quality, &["Draft", "Final"]).label("Quality"));"#,
    },
    Page {
        name: "Segmented",
        icon: Icon::Grid,
        about: "Two to five exclusive options in one bar.",
        keys: &[("Left, Right", "Move"), ("Home, End", "First, last")],
        code: r#"ui.add(Segmented::new(&mut view, &[Segment::new("List"), Segment::new("Grid")]).label("View"));"#,
    },
    Page {
        name: "Accent picker",
        icon: Icon::Leaf,
        about: "Swatches for the accent presets of each app.",
        keys: &[("Arrows", "Move"), ("Home, End", "First, last")],
        code: r#"ui.add(AccentPicker::new(&mut index, &[CORE, GROVE, STREAM, MUSLIN, OPENEMBER]).names(true));"#,
    },
    Page {
        name: "Color input",
        icon: Icon::Leaf,
        about: "A colour swatch and RGBA editor for material, light and simulation properties.",
        keys: &[("Click", "Open colour editor"), ("Esc", "Close popup")],
        code: "ui.add(ColorInput::new(&mut base_color).label(\"Base colour\"));",
    },
    Page {
        name: "Colour ramp",
        icon: Icon::Leaf,
        about: "An editable colour ramp for procedural materials, textures, fields and simulation channels.",
        keys: &[
            ("Double-click", "Add a colour stop"),
            ("Drag", "Move a stop"),
            ("Arrow keys", "Nudge the selected stop"),
            ("Delete", "Remove a stop"),
        ],
        code: r#"let out = ColorRampEditor::new(&mut stops, &mut selected)
    .interpolation(ColorRampInterpolation::Rgb)
    .show(ui);
if out.stops_changed {
    update_material_ramp(&stops);
}"#,
    },
    Page {
        name: "Profiler panel",
        icon: Icon::Alert,
        about: "A selectable performance dashboard with live metric histories, averages, peaks and warning thresholds.",
        keys: &[
            ("Click a metric", "Inspect its sample history"),
            ("Drag the divider", "Resize the metric list"),
            ("Thresholds", "Show warning and critical states"),
        ],
        code: r#"let metrics = [
    ProfileMetric::new("frame", "Frame time", "ms", &frame_ms)
        .warning_at(16.7)
        .critical_at(33.3),
    ProfileMetric::new("gpu", "GPU time", "ms", &gpu_ms)
        .warning_at(14.0)
        .critical_at(25.0),
];
ProfilerPanel::new(&metrics, &mut selected)
    .height(320.0)
    .show(ui);"#,
    },
    Page {
        name: "Dock space",
        icon: Icon::Grid,
        about: "A nested editor workspace with resizable splits and tabbed regions, designed for multi-panel creative applications.",
        keys: &[
            ("Drag split handles", "Resize editor regions"),
            ("Click a tab", "Switch the active editor"),
            ("Drag a tab", "Reorder tabs in its region"),
            ("Close", "Request app-owned panel removal"),
        ],
        code: r#"let mut layout = DockNode::split(
    DockAxis::Horizontal,
    0.22,
    DockNode::stack(vec![EditorTab::new("outliner", "Outliner")]),
    DockNode::split(
        DockAxis::Vertical,
        0.72,
        DockNode::stack(vec![EditorTab::new("viewport", "Viewport")]),
        DockNode::stack(vec![EditorTab::new("timeline", "Timeline")]),
    ),
);
let result = DockSpace::new(&mut layout).show(ui, |panel, ui| {
    draw_editor(panel, ui);
});"#,
    },
    Page {
        name: "Editor tabs",
        icon: Icon::Layers,
        about: "Closable, draggable editor tabs for multi-panel creative workspaces.",
        keys: &[
            ("Click", "Activate an editor"),
            ("Drag", "Reorder tabs"),
            ("Close icon", "Request the app to close a tab"),
            ("Plus", "Request a new editor"),
        ],
        code: r#"let result = EditorTabBar::new(&mut editors, &mut active).show(ui);
if result.add_clicked {
    open_editor_picker();
}
if let Some(key) = result.closed {
    close_editor(&key);
}"#,
    },
    Page {
        name: "Tabs",
        icon: Icon::Layers,
        about: "Switches views. Horizontal, or an icon column for properties.",
        keys: &[
            ("Left, Right", "Move"),
            ("Up, Down", "Move in a column"),
            ("Home, End", "First, last"),
        ],
        code: "ui.add(Tabs::new(&mut tab, &[Tab::new(\"Shape\"), Tab::new(\"Export\")]));",
    },
    Page {
        name: "Section header",
        icon: Icon::ChevronRight,
        about: "Groups properties into collapsible boxes.",
        keys: &[
            ("Enter, Space", "Open or close"),
            ("Left, Right", "Close, open"),
        ],
        code: "SectionHeader::new(\"Trunk\").show(ui, |ui| { /* properties */ });",
    },
    Page {
        name: "List row",
        icon: Icon::Layers,
        about: "A selectable row for outliners and simple tables.",
        keys: &[("Enter, Space", "Select")],
        code: r#"ui.add(ListRow::new("Trunk").icon(Icon::Cube).detail("12 branches").selected(on));"#,
    },
    Page {
        name: "Tree view",
        icon: Icon::ChevronRight,
        about: "A hierarchical outliner with remembered disclosure and keyboard navigation.",
        keys: &[
            ("Click", "Select a row"),
            ("Left, Right", "Collapse or expand"),
            ("Up, Down", "Move focus"),
        ],
        code: r#"let nodes = [
    TreeNode::new("oak", "English oak").icon(Icon::Leaf).expanded(true),
    TreeNode::new("trunk", "Trunk").icon(Icon::Cube).parent("oak"),
    TreeNode::new("canopy", "Canopy").icon(Icon::Leaf).parent("oak"),
];
TreeView::new(&nodes, &mut selected).show(ui);"#,
    },
    Page {
        name: "Data table",
        icon: Icon::Grid,
        about: "Sortable columns, selectable rows and virtualised scrolling for large technical lists.",
        keys: &[
            ("Type", "Filter all cell values"),
            ("Right-click row", "Open row actions"),
            ("Click column", "Set primary sort"),
            ("Shift-click", "Add a secondary sort column"),
            ("Column config", "Hide optional columns"),
            ("Click row", "Select"),
        ],
        code: r#"let columns = [
    TableColumn::new("Name").width(180.0),
    TableColumn::new("Vertices").align(egui::Align::Max),
];
let rows = [
    TableRow::new("oak", &["Oak mesh", "12,480"]),
    TableRow::new("pine", &["Pine mesh", "8,120"]),
];
DataTable::new(&columns, &rows, &mut selected).show(ui);"#,
    },
    Page {
        name: "Asset browser",
        icon: Icon::Cube,
        about: "Searchable mesh, material, texture, node, fabric and cache browser with list and thumbnail-grid modes.",
        keys: &[
            ("Type", "Filter by name, type or metadata"),
            ("List / Grid", "Change presentation"),
            ("Click", "Select an asset"),
        ],
        code: r#"let items = [
    AssetItem::new("oak_mesh", "English Oak", "Mesh")
        .detail("12,480 vertices")
        .icon(Icon::Cube),
    AssetItem::new("oak_bark", "Oak Bark", "Material")
        .detail("2K · PBR")
        .icon(Icon::Leaf),
];
AssetBrowser::new(&items, &mut query, &mut selected, &mut view)
    .sort_by(AssetSort::Name)
    .columns(4)
    .show(ui);"#,
    },
    Page {
        name: "Scroll area",
        icon: Icon::ChevronDown,
        about: "A scroll area with a slim bar and an optional frame.",
        keys: &[("Wheel, drag bar", "Scroll")],
        code: r#"Scroll::vertical().id_salt("outliner").max_height(180.0).framed(true)
    .show(ui, |ui| { /* rows */ });"#,
    },
    Page {
        name: "Splitter",
        icon: Icon::Grid,
        about: "Two panes with a handle that resizes them.",
        keys: &[
            ("Drag", "Resize"),
            ("Arrows", "Move 8 points (Shift: 2)"),
            ("Home, double-click", "Reset"),
        ],
        code: r#"Splitter::horizontal(&mut width, 120.0..=420.0)
    .show(ui, |ui| { /* left */ }, |ui| { /* right */ });"#,
    },
    Page {
        name: "Timeline tracks",
        icon: Icon::Play,
        about: "Named property lanes with selectable, movable and removable keyframes.",
        keys: &[
            ("Double-click a lane", "Add a keyframe"),
            ("Drag a key", "Move it to another frame"),
            ("Click a key", "Select and move the playhead"),
            ("Delete", "Remove the focused key"),
        ],
        code: r#"let result = TimelineTrackEditor::new(
    &mut tracks,
    &mut current_frame,
    &mut selected_key,
    1..=240,
)
.show(ui);

if result.changed {
    mark_animation_dirty();
}
for (track, key_id) in result.added_keys {
    register_new_key(track, key_id);
}"#,
    },
    Page {
        name: "Timeline",
        icon: Icon::Play,
        about: "Frame transport, numeric scrubbing, key markers and a draggable ruler for animation and simulation.",
        keys: &[
            ("Click / drag", "Scrub the playhead"),
            ("Previous / Next", "Step one frame"),
            ("Play / Pause", "Toggle app playback"),
        ],
        code: r#"let markers = [
    TimelineMarker::new(1, "Start"),
    TimelineMarker::new(48, "Branch bend"),
    TimelineMarker::new(120, "End"),
];
let out = Timeline::new(&mut frame, &mut playing, 1..=120)
    .fps(24)
    .markers(&markers)
    .show(ui);
if out.play_toggled { update_playback(); }"#,
    },
    Page {
        name: "Node canvas",
        icon: Icon::Layers,
        about: "A pan/zoom procedural graph canvas with movable nodes, typed sockets and editable connections.",
        keys: &[
            ("Middle-drag", "Pan the canvas"),
            ("Mouse wheel", "Zoom around the pointer"),
            ("Drag a node", "Move it"),
            ("Shift-click", "Add or remove a node from selection"),
            ("Drag empty canvas", "Marquee-select nodes"),
            ("Output then input", "Create a connection"),
            ("Click a wire", "Select the connection"),
            ("Delete", "Remove selected nodes or wire"),
            ("Home", "Fit all nodes"),
            ("F", "Focus the selected node"),
            ("Minimap", "Click or drag to navigate"),
            ("Esc", "Cancel a pending wire"),
        ],
        code: r#"let out = NodeCanvas::new(
    &mut nodes,
    &mut connections,
    &mut selected,
    &mut pending,
    &mut view,
)
.show(ui);

if out.node_moved || out.connection_added.is_some() {
    mark_graph_dirty();
}"#,
    },
    Page {
        name: "Curve editor",
        icon: Icon::Sliders,
        about: "An editable graph for procedural responses, simulation curves and animation values.",
        keys: &[
            ("Double-click", "Add a point"),
            ("Drag", "Move a point"),
            ("Arrow keys", "Nudge a selected point"),
            ("Delete", "Remove a point"),
        ],
        code: r#"let out = CurveEditor::new(&mut points, &mut selected)
    .x_range(0.0..=1.0)
    .y_range(0.0..=1.0)
    .interpolation(CurveInterpolation::Smooth)
    .show(ui);
if out.points_changed {
    update_procedural_response(&points);
}"#,
    },
    Page {
        name: "Tooltip",
        icon: Icon::Alert,
        about: "Names a control, explains it and shows its shortcut.",
        keys: &[("Hover or focus", "Show")],
        code: "ui.add(button).tooltip_keys(\"Duplicate\", \"Ctrl+D\");",
    },
    Page {
        name: "Badge",
        icon: Icon::Alert,
        about: "A read-only status, count or version label.",
        keys: &[],
        code: r#"ui.add(Badge::new("Saved").tone(BadgeTone::Accent).icon(Icon::Check));"#,
    },
    Page {
        name: "Progress bar",
        icon: Icon::Export,
        about: "How far along a task with a known length is.",
        keys: &[],
        code: r#"ui.add(ProgressBar::new(done).label("Exporting mesh").show_value(true));"#,
    },
    Page {
        name: "Spinner",
        icon: Icon::Redo,
        about: "Work of unknown length. Still when reduced motion is set.",
        keys: &[],
        code: r#"ui.add(Spinner::new().label("Baking simulation"));"#,
    },
    Page {
        name: "Banner",
        icon: Icon::Alert,
        about: "A status, tip or error shown inline, with an optional action.",
        keys: &[],
        code: r#"let out = Banner::new("Mesh exported to exports/oak_01")
    .tone(BannerTone::Accent)
    .action("Show in folder")
    .dismissible(true)
    .show(ui);"#,
    },
    Page {
        name: "Modal",
        icon: Icon::Cube,
        about: "A dialog over a dimmed backdrop. The app owns the open flag.",
        keys: &[("Esc, click outside", "Close")],
        code: r#"let out = Modal::new("Rename layer").show(ui.ctx(), |ui| {
    ui.add(TextInput::new(&mut name).label("Name"));
});
if out.should_close { open = false; }"#,
    },
    Page {
        name: "Status bar",
        icon: Icon::Alert,
        about: "A low-profile strip for contextual help, selection, playback and performance details.",
        keys: &[],
        code: r#"StatusBar::new()
    .left(|ui| { ui.label("Move tool  ·  G"); })
    .right(|ui| { ui.label("12,480 vertices"); })
    .show(ui);"#,
    },
    Page {
        name: "Toast host",
        icon: Icon::Alert,
        about: "Non-blocking notifications for exports, bakes, autosaves and background simulation jobs.",
        keys: &[
            ("Dismiss", "Remove a notification"),
            ("Timeout", "Auto-dismiss timed messages"),
            ("Persistent", "Stay until dismissed"),
        ],
        code: r#"toasts.push(
    ToastMessage::new(1, "Export complete", "Oak.glb was written to exports/")
        .tone(ToastTone::Success),
);
ToastHost::new()
    .placement(ToastPlacement::BottomRight)
    .max_visible(4)
    .show(ctx, &mut toasts);"#,
    },
    Page {
        name: "Typography",
        icon: Icon::Cursor,
        about: "Inter for the interface, Source Code Pro for code. Pick a role, not a size.",
        keys: &[],
        code: "RichText::new(\"Trunk\").font(ui.theme().font(TextRole::Title));",
    },
];

/// Sidebar headings, each with how many of `PAGES` it covers.
const GROUPS: [(&str, usize); 7] = [
    ("Actions", 6),
    ("Inputs", 6),
    ("Selection", 5),
    ("Appearance", 2),
    ("Layout", 15),
    ("Feedback", 8),
    ("Foundations", 1),
];

pub struct Gallery {
    page: usize,
    text: String,
    search: String,
    name: String,
    number: f64,
    other: f64,
    slider: f64,
    on: bool,
    choice: usize,
    tab: usize,
    side: usize,
    checked: bool,
    radio: usize,
    segment: usize,
    accent: usize,
    split: f32,
    row: usize,
    progress: f32,
    last_action: Option<&'static str>,
    modal_open: bool,
    layer: String,
    banner_open: bool,
    /// Jump the page to this scroll offset, for screenshots and deep links.
    pub scroll: Option<egui::Vec2>,
    tree_selected: Option<String>,
    vector: [f64; 3],
    color: egui::Color32,
    table_selected: Option<String>,
    table_query: String,
    table_show_state: bool,
    table_action: String,
    number_mixed: bool,
    vector_mixed: [bool; 3],
    popover_grid: bool,
    popover_gizmo: bool,
    palette_open: bool,
    palette_query: String,
    palette_selected: Option<String>,
    last_command: String,
    range_min: f64,
    range_max: f64,
    timeline_frame: i32,
    timeline_playing: bool,
    timeline_tracks: Vec<TimelineTrack>,
    timeline_key_selection: Option<TimelineKeySelection>,
    toasts: Vec<ToastMessage>,
    next_toast_id: u64,
    asset_query: String,
    asset_selected: Option<String>,
    asset_view: AssetView,
    editor_tabs: Vec<EditorTab>,
    editor_active: Option<String>,
    next_editor_tab_id: u64,
    ramp_stops: Vec<ColorRampStop>,
    ramp_selected: Option<usize>,
    curve_points: Vec<CurvePoint>,
    curve_selected: Option<usize>,
    graph_nodes: Vec<GraphNode>,
    graph_connections: Vec<GraphConnection>,
    graph_selected: Option<String>,
    graph_multi_selected: Vec<String>,
    graph_pending: Option<GraphEndpoint>,
    graph_view: GraphCanvasView,
    dock_layout: DockNode,
    profiler_selected: Option<String>,
    profiler_frame_ms: Vec<f32>,
    profiler_gpu_ms: Vec<f32>,
    profiler_memory_gb: Vec<f32>,
    profiler_list_width: f32,
}

impl Default for Gallery {
    fn default() -> Self {
        Self {
            page: 0,
            text: "oak_bark".into(),
            search: String::new(),
            name: "Double-click to rename".into(),
            number: 2.4,
            other: 0.32,
            slider: 0.6,
            on: true,
            choice: 0,
            tab: 0,
            side: 0,
            checked: true,
            radio: 1,
            segment: 0,
            accent: 0,
            split: 180.0,
            row: 0,
            progress: 0.62,
            last_action: None,
            modal_open: false,
            layer: "Primary branches".into(),
            banner_open: true,
            scroll: None,
            tree_selected: Some("oak".into()),
            vector: [1.25, 0.0, -2.5],
            color: egui::Color32::from_rgb(0x6F, 0x94, 0x55),
            table_selected: Some("oak".into()),
            table_query: String::new(),
            table_show_state: true,
            table_action: String::new(),
            number_mixed: true,
            vector_mixed: [true, true, false],
            popover_grid: true,
            popover_gizmo: true,
            palette_open: false,
            palette_query: String::new(),
            palette_selected: None,
            last_command: String::new(),
            range_min: 0.2,
            range_max: 0.85,
            timeline_frame: 48,
            timeline_playing: false,
            timeline_tracks: vec![
                TimelineTrack::new("wind", "Wind strength")
                    .color(egui::Color32::from_rgb(0x6D, 0xA5, 0xD8))
                    .keyframe(TimelineKeyframe::new(1, 1))
                    .keyframe(
                        TimelineKeyframe::new(2, 48).interpolation(KeyframeInterpolation::Bezier),
                    )
                    .keyframe(TimelineKeyframe::new(3, 120)),
                TimelineTrack::new("growth", "Growth")
                    .color(egui::Color32::from_rgb(0x83, 0xB8, 0x72))
                    .keyframe(TimelineKeyframe::new(1, 1))
                    .keyframe(TimelineKeyframe::new(2, 80))
                    .keyframe(TimelineKeyframe::new(3, 180)),
                TimelineTrack::new("rotation", "Branch rotation")
                    .color(egui::Color32::from_rgb(0xD6, 0xA7, 0x5F))
                    .keyframe(TimelineKeyframe::new(1, 24))
                    .keyframe(TimelineKeyframe::new(2, 96))
                    .keyframe(TimelineKeyframe::new(3, 160)),
            ],
            timeline_key_selection: Some(TimelineKeySelection {
                track_key: "wind".into(),
                keyframe_id: 2,
            }),
            toasts: Vec::new(),
            next_toast_id: 1,
            asset_query: String::new(),
            asset_selected: Some("oak_mesh".into()),
            asset_view: AssetView::Grid,
            editor_tabs: vec![
                EditorTab::new("viewport", "Viewport").icon(Icon::Cube),
                EditorTab::new("outliner", "Outliner").icon(Icon::Layers),
                EditorTab::new("shader", "Shader Editor").icon(Icon::Grid),
            ],
            editor_active: Some("viewport".into()),
            next_editor_tab_id: 1,
            ramp_stops: vec![
                ColorRampStop::new(0.0, egui::Color32::from_rgb(0x20, 0x35, 0x63)),
                ColorRampStop::new(0.42, egui::Color32::from_rgb(0x3A, 0xB8, 0xA3)),
                ColorRampStop::new(0.76, egui::Color32::from_rgb(0xF1, 0xB8, 0x52)),
                ColorRampStop::new(1.0, egui::Color32::from_rgb(0xD8, 0x64, 0x55)),
            ],
            ramp_selected: Some(1),
            curve_points: vec![
                CurvePoint::new(0.0, 0.08),
                CurvePoint::new(0.28, 0.72),
                CurvePoint::new(0.62, 0.48),
                CurvePoint::new(1.0, 0.92),
            ],
            curve_selected: Some(1),
            graph_nodes: vec![
                GraphNode::new("input", "Mesh Input", [36.0, 52.0])
                    .output(GraphPort::new("geometry", "Geometry").kind(GraphPortKind::Geometry)),
                GraphNode::new("subdivide", "Subdivide", [350.0, 32.0])
                    .input(GraphPort::new("geometry", "Geometry").kind(GraphPortKind::Geometry))
                    .output(GraphPort::new("geometry", "Geometry").kind(GraphPortKind::Geometry)),
                GraphNode::new("wind", "Wind Field", [350.0, 230.0])
                    .output(GraphPort::new("field", "Field").kind(GraphPortKind::Field)),
                GraphNode::new("output", "Scene Output", [690.0, 112.0])
                    .input(GraphPort::new("geometry", "Geometry").kind(GraphPortKind::Geometry))
                    .input(GraphPort::new("wind", "Wind").kind(GraphPortKind::Field)),
            ],
            graph_connections: vec![
                GraphConnection {
                    from_node: "input".into(),
                    from_port: "geometry".into(),
                    to_node: "subdivide".into(),
                    to_port: "geometry".into(),
                },
                GraphConnection {
                    from_node: "subdivide".into(),
                    from_port: "geometry".into(),
                    to_node: "output".into(),
                    to_port: "geometry".into(),
                },
                GraphConnection {
                    from_node: "wind".into(),
                    from_port: "field".into(),
                    to_node: "output".into(),
                    to_port: "wind".into(),
                },
            ],
            graph_selected: Some("subdivide".into()),
            graph_multi_selected: vec!["subdivide".into()],
            graph_pending: None,
            graph_view: GraphCanvasView::default(),
            profiler_selected: Some("frame".into()),
            profiler_frame_ms: vec![
                8.4, 8.2, 8.7, 9.1, 8.9, 9.4, 10.2, 9.5, 8.8, 9.0, 9.3, 10.1, 11.2, 9.8, 10.4,
                12.6, 10.8, 9.4, 8.9, 9.6, 10.1, 18.2, 12.4, 9.7, 8.8, 9.2, 10.0, 9.1, 8.7, 9.4,
                10.2, 11.0,
            ],
            profiler_gpu_ms: vec![
                7.2, 7.4, 7.6, 7.5, 7.9, 8.2, 8.1, 8.4, 8.0, 8.7, 9.1, 8.6, 10.2, 9.8, 10.4, 14.2,
                11.1, 9.5, 8.7, 8.5, 9.0, 12.2, 10.5, 8.8, 8.4, 8.9, 9.1, 8.6, 8.2, 8.8, 9.3, 9.0,
            ],
            profiler_memory_gb: vec![
                3.1, 3.1, 3.2, 3.2, 3.3, 3.4, 3.4, 3.5, 3.5, 3.6, 3.6, 3.7, 3.8, 3.8, 3.9, 4.0,
                4.0, 4.1, 4.1, 4.2, 4.2, 4.3, 4.4, 4.4, 4.5, 4.5, 4.6, 4.6, 4.7, 4.8, 4.8, 4.9,
            ],
            profiler_list_width: 176.0,
            dock_layout: DockNode::split(
                DockAxis::Horizontal,
                0.2,
                DockNode::stack(vec![
                    EditorTab::new("outliner", "Outliner").icon(Icon::Layers),
                    EditorTab::new("assets", "Assets").icon(Icon::Cube),
                ]),
                DockNode::split(
                    DockAxis::Horizontal,
                    0.74,
                    DockNode::split(
                        DockAxis::Vertical,
                        0.72,
                        DockNode::stack(vec![
                            EditorTab::new("viewport", "Viewport").icon(Icon::Cube),
                            EditorTab::new("graph", "Node Graph").icon(Icon::Layers),
                        ]),
                        DockNode::stack(vec![
                            EditorTab::new("timeline", "Timeline").icon(Icon::Play),
                            EditorTab::new("console", "Console"),
                        ]),
                    ),
                    DockNode::stack(vec![
                        EditorTab::new("inspector", "Inspector").icon(Icon::Sliders),
                        EditorTab::new("materials", "Materials").icon(Icon::Leaf),
                    ]),
                ),
            ),
        }
    }
}

/// A labelled row of examples.
fn row(ui: &mut egui::Ui, label: &str, add: impl FnOnce(&mut egui::Ui)) {
    let t = ui.theme();
    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(
            vec2(t.metrics.label_col, t.metrics.control),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.set_min_width(t.metrics.label_col);
                ui.label(egui::RichText::new(label).color(t.palette.text_muted));
            },
        );
        ui.vertical(|ui| {
            ui.set_max_width(ui.available_width().min(320.0));
            ui.horizontal_wrapped(add);
        });
    });
}

/// One line of the controls table.
fn row_keys(ui: &mut egui::Ui, keys: &str, action: &str) {
    let t = ui.theme();
    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(
            vec2(160.0, t.metrics.control * 0.8),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.set_min_width(160.0);
                opencodepers_ui::components::tooltip::keycap(ui, keys);
            },
        );
        ui.label(egui::RichText::new(action).color(t.palette.text));
    });
}

fn card(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    SectionHeader::new(title).fixed().show(ui, add);
    ui.add_space(6.0);
}

impl Gallery {
    /// Open a component page by its sidebar name.
    pub fn select(&mut self, name: &str) {
        if let Some(i) = PAGES.iter().position(|p| p.name == name) {
            self.page = i;
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui) {
        let theme = ui.theme();
        let p = theme.palette;
        let area = egui::Frame::new()
            .fill(p.surface)
            .outer_margin(egui::Margin::same(1))
            .corner_radius(4);
        Panel::left("components")
            .resizable(false)
            .exact_size(theme.metrics.label_col * 1.8)
            .show_separator_line(false)
            .frame(area.inner_margin(egui::Margin::same(6)))
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("component-list")
                    .auto_shrink([false, false])
                    .show(ui, |ui| self.nav(ui));
            });
        egui::CentralPanel::default().frame(area).show(ui, |ui| {
            let mut scroll = egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .id_salt(self.page);
            if let Some(offset) = self.scroll {
                scroll = scroll.scroll_offset(offset);
            }
            scroll.show(ui, |ui| {
                let width = (ui.available_width() - 32.0).min(1080.0);
                ui.horizontal(|ui| {
                    ui.add_space(16.0);
                    ui.vertical(|ui| {
                        ui.set_width(width);
                        self.content(ui);
                    });
                });
            });
        });
    }

    fn nav(&mut self, ui: &mut egui::Ui) {
        let theme = ui.theme();
        let (p, m) = (theme.palette, theme.metrics);
        ui.spacing_mut().item_spacing.y = 1.0;
        let mut heading_at = 0;
        let mut groups = GROUPS.iter();
        for (i, page) in PAGES.iter().enumerate() {
            if i == heading_at
                && let Some((title, count)) = groups.next()
            {
                heading_at += count;
                if i > 0 {
                    ui.add_space(m.gap * 2.0);
                }
                ui.label(
                    egui::RichText::new(*title)
                        .font(theme.font(TextRole::Detail))
                        .color(p.text_muted),
                );
            }
            let (rect, response) =
                ui.allocate_exact_size(vec2(ui.available_width(), m.control), Sense::click());
            let on = self.page == i;
            response
                .widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, true, on, page.name));
            if response.clicked() {
                self.page = i;
            }
            if on {
                ui.painter().rect_filled(rect, 4, p.accent_soft);
            } else if response.hovered() {
                ui.painter().rect_filled(rect, 4, p.control_hover);
            }
            let x = rect.left() + m.pad;
            page.icon.paint(
                ui.painter(),
                egui::pos2(x + m.icon / 2.0, rect.center().y),
                m.icon,
                p.text_muted,
            );
            ui.painter().text(
                egui::pos2(x + m.icon + m.pad, rect.center().y),
                egui::Align2::LEFT_CENTER,
                page.name,
                theme.font(TextRole::Body),
                p.text,
            );
            primitives::focus_ring(ui, &response, rect);
        }
    }

    fn content(&mut self, ui: &mut egui::Ui) {
        let theme = ui.theme();
        let p = theme.palette;
        let page = &PAGES[self.page];
        ui.add_space(14.0);
        ui.label(
            egui::RichText::new(page.name)
                .font(theme.font(TextRole::Heading))
                .color(p.text),
        );
        ui.label(egui::RichText::new(page.about).color(p.text_muted));
        ui.add_space(12.0);

        card(ui, "Variants and states", |ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            self.variants(ui);
        });

        // A dialog and typography have nothing to compare side by side.
        if matches!(
            page.name,
            "Command palette"
                | "Toast host"
                | "Node canvas"
                | "Dock space"
                | "Profiler panel"
                | "Timeline tracks"
        ) {
            card(ui, "Live example", |ui| self.sample(ui));
        } else if !matches!(page.name, "Modal" | "Typography") {
            card(ui, "Density", |ui| {
                ui.columns(3, |columns| {
                    for (column, density) in columns.iter_mut().zip(Density::ALL) {
                        egui::Frame::new()
                            .fill(p.surface)
                            .corner_radius(4)
                            .inner_margin(egui::Margin::same(10))
                            .show(column, |ui| {
                                ui.set_width(ui.available_width());
                                ui.set_min_height(92.0);
                                ui.label(
                                    egui::RichText::new(density.label())
                                        .font(theme.font(TextRole::Detail))
                                        .color(p.text_muted),
                                );
                                ui.add_space(6.0);
                                ui.push_id(density.label(), |ui| {
                                    theme::scope(ui, theme.with_density(density), |ui| {
                                        self.sample(ui)
                                    });
                                });
                            });
                    }
                });
            });
        }

        if !page.keys.is_empty() {
            card(ui, "Mouse and keyboard", |ui| {
                for (keys, action) in page.keys {
                    row_keys(ui, keys, action);
                }
            });
        }

        card(ui, "Code", |ui| {
            egui::Frame::new()
                .fill(p.well)
                .corner_radius(4)
                .inner_margin(egui::Margin::same(10))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(page.code)
                                .font(theme.font(TextRole::Code))
                                .color(p.text),
                        )
                        .selectable(true)
                        .wrap(),
                    );
                });
        });
        ui.add_space(12.0);
    }

    /// The one example repeated at each density.
    fn sample(&mut self, ui: &mut egui::Ui) {
        let options = ["Perlin", "Simplex", "Worley"];
        match PAGES[self.page].name {
            "Button" => {
                ui.add(Button::primary("Generate").full_width());
                ui.add(Button::new("Cancel").full_width());
            }
            "Command palette" => {
                let commands = [
                    CommandItem::new("file.save", "Save project")
                        .description("Write the current project to disk")
                        .category("File")
                        .shortcut("Ctrl+S")
                        .icon(Icon::Check),
                    CommandItem::new("file.export", "Export scene")
                        .description("Export meshes and scene data")
                        .category("File")
                        .shortcut("Ctrl+Shift+E")
                        .icon(Icon::Export),
                    CommandItem::new("viewport.grid", "Toggle ground grid")
                        .description("Show or hide the viewport grid")
                        .category("Viewport")
                        .shortcut("Shift+H")
                        .icon(Icon::Grid),
                    CommandItem::new("viewport.wireframe", "Toggle wireframe")
                        .category("Viewport")
                        .icon(Icon::Cube),
                    CommandItem::new("object.rename", "Rename selected object")
                        .description("Edit the active object's name")
                        .category("Object")
                        .shortcut("F2")
                        .icon(Icon::Cursor),
                    CommandItem::new("render.start", "Start render")
                        .description("Render the current scene")
                        .category("Render")
                        .shortcut("F12")
                        .icon(Icon::Play),
                    CommandItem::new("render.cancel", "Cancel render")
                        .category("Render")
                        .enabled(false)
                        .icon(Icon::Close),
                ];
                if ui
                    .add(Button::primary("Open command palette").shortcut("Ctrl+P"))
                    .clicked()
                {
                    self.palette_open = true;
                }
                if let Some(command) = CommandPalette::new(
                    &commands,
                    &mut self.palette_query,
                    &mut self.palette_selected,
                )
                .show(ui.ctx(), &mut self.palette_open)
                {
                    self.last_command = command;
                }
                if !self.last_command.is_empty() {
                    ui.label(
                        egui::RichText::new(format!("Last command: {}", self.last_command))
                            .color(ui.theme().palette.text_muted),
                    );
                }
            }
            "Popover" => {
                let trigger = ui.add(Button::new("Viewport options").icon(Icon::Sliders));
                Popover::new(&trigger)
                    .title("Viewport options")
                    .width(260.0)
                    .show(|ui| {
                        ui.add(Toggle::new(&mut self.popover_grid).label("Ground grid"));
                        ui.add(Toggle::new(&mut self.popover_gizmo).label("Transform gizmo"));
                    });
            }
            "Toolbar" => {
                Toolbar::new()
                    .group(|ui| {
                        ui.add(IconButton::new(Icon::Cursor, "Select").selected(self.checked));
                        ui.add(IconButton::new(Icon::Move, "Move"));
                        ui.add(IconButton::new(Icon::Rotate, "Rotate"));
                    })
                    .separator()
                    .group(|ui| {
                        ui.add(IconButton::new(Icon::Grid, "Grid").selected(self.on));
                        ui.add(IconButton::new(Icon::Cube, "Wireframe"));
                    })
                    .overflow_after(1)
                    .show(ui);
            }
            "Icon button" => {
                ui.horizontal(|ui| {
                    ui.add(IconButton::new(Icon::Grid, "Grid").selected(true));
                    ui.add(IconButton::new(Icon::Cube, "Wireframe"));
                    ui.add(
                        IconButton::new(Icon::Trash, "Delete").variant(ButtonVariant::Destructive),
                    );
                });
            }
            "Text input" => {
                ui.add(TextInput::new(&mut self.text).label("Name"));
                ui.add(TextInput::search(&mut self.search).hint("Search"));
            }
            "Number input" => {
                let response = ui.add(
                    NumberInput::new(&mut self.number)
                        .inline("Height")
                        .range(0.0..=20.0)
                        .step(0.1)
                        .decimals(2)
                        .unit("m")
                        .default_value(2.4)
                        .mixed_value(self.number_mixed),
                );
                if response.changed() {
                    self.number_mixed = false;
                }
            }
            "Vector input" => {
                let response = ui.add(
                    VectorInput::new(&mut self.vector)
                        .label("Location")
                        .unit("m")
                        .step(0.01)
                        .decimals(3)
                        .mixed_value(self.vector_mixed),
                );
                if response.changed() {
                    self.vector_mixed = [false; 3];
                }
            }
            "Range input" => {
                let response = ui.add(
                    RangeInput::new(&mut self.range_min, &mut self.range_max, 0.0..=1.0)
                        .label("Density")
                        .step(0.01)
                        .decimals(2),
                );
                if response.changed() {
                    self.last_command =
                        format!("Range {:.2}–{:.2}", self.range_min, self.range_max,);
                }
            }
            "Slider" => {
                ui.add(
                    Slider::new(&mut self.slider, 0.0..=1.0)
                        .inline("Density")
                        .step(0.01)
                        .decimals(2),
                );
            }
            "Toggle" => {
                ui.add(Toggle::new(&mut self.on).label("Animate"));
            }
            "Dropdown" => {
                ui.add(Dropdown::new("sample", &mut self.choice, &options).label("Noise"));
            }
            "Colour ramp" => {
                let out = ColorRampEditor::new(&mut self.ramp_stops, &mut self.ramp_selected)
                    .interpolation(ColorRampInterpolation::Rgb)
                    .show(ui);
                if out.stops_changed {
                    self.last_command = format!("{} colour stops", self.ramp_stops.len());
                }
            }
            "Color input" => {
                ui.add(ColorInput::new(&mut self.color).label("Base colour"));
            }
            "Profiler panel" => {
                let metrics = [
                    ProfileMetric::new("frame", "Frame time", "ms", &self.profiler_frame_ms)
                        .warning_at(16.7)
                        .critical_at(33.3),
                    ProfileMetric::new("gpu", "GPU time", "ms", &self.profiler_gpu_ms)
                        .warning_at(14.0)
                        .critical_at(25.0),
                    ProfileMetric::new("memory", "Memory", "GB", &self.profiler_memory_gb)
                        .warning_at(8.0)
                        .critical_at(12.0),
                ];
                let result = ProfilerPanel::new(&metrics, &mut self.profiler_selected)
                    .persistent_list_width(&mut self.profiler_list_width)
                    .height(340.0)
                    .show(ui);
                if result.selection_changed {
                    self.last_command = format!(
                        "Inspecting {}",
                        result.selected_metric.as_deref().unwrap_or("no metric"),
                    );
                }
            }
            "Dock space" => {
                let result = DockSpace::new(&mut self.dock_layout)
                    .height(520.0)
                    .min_panel_size(112.0)
                    .show(ui, |panel, ui| match panel {
                        "outliner" => {
                            ui.label("SCENE");
                            ui.add(ListRow::new("English Oak").icon(Icon::Leaf).selected(true));
                            ui.add(ListRow::new("Ground").icon(Icon::Grid));
                            ui.add(ListRow::new("Wind").icon(Icon::Sliders));
                        }
                        "assets" => {
                            ui.label("ASSET LIBRARY");
                            ui.add(ListRow::new("Oak Bark").icon(Icon::Leaf).detail("Material"));
                            ui.add(
                                ListRow::new("Leaf Card")
                                    .icon(Icon::Layers)
                                    .detail("Geometry"),
                            );
                        }
                        "viewport" => {
                            ui.centered_and_justified(|ui| {
                                ui.label(
                                    egui::RichText::new("3D VIEWPORT")
                                        .color(ui.theme().palette.text_muted),
                                );
                            });
                        }
                        "graph" => {
                            ui.label("PROCEDURAL GRAPH");
                            ui.add(ListRow::new("Mesh → Subdivide").icon(Icon::Layers));
                            ui.add(ListRow::new("Wind → Scene Output").icon(Icon::Play));
                        }
                        "timeline" => {
                            let markers = [
                                TimelineMarker::new(1, "Start"),
                                TimelineMarker::new(48, "Growth"),
                                TimelineMarker::new(120, "End"),
                            ];
                            Timeline::new(
                                &mut self.timeline_frame,
                                &mut self.timeline_playing,
                                1..=120,
                            )
                            .markers(&markers)
                            .show(ui);
                        }
                        "console" => {
                            ui.label("Build completed · 0 warnings");
                            ui.label("Viewport cache updated");
                        }
                        "inspector" => {
                            ui.label("TRANSFORM");
                            ui.add(
                                VectorInput::new(&mut self.vector)
                                    .label("Location")
                                    .unit("m")
                                    .step(0.01)
                                    .decimals(2),
                            );
                        }
                        "materials" => {
                            ui.label("MATERIALS");
                            ui.add(ColorInput::new(&mut self.color).label("Leaf colour"));
                        }
                        _ => {
                            ui.label("Unknown editor");
                        }
                    });
                if let Some(closed) = result.closed_panels.first() {
                    self.last_command = format!("Closed panel {closed}");
                } else if result.reordered {
                    self.last_command = "Reordered workspace tabs".into();
                } else if result.add_clicked {
                    self.last_command = "Choose an editor to add to this workspace".into();
                }
                ui.horizontal(|ui| {
                    let active_label = format!("{} active editors", result.active_panels.len());
                    ui.add(Badge::new(&active_label));
                    ui.add(Badge::new("Nested split layout").tone(BadgeTone::Accent));
                });
            }
            "Editor tabs" => {
                let result =
                    EditorTabBar::new(&mut self.editor_tabs, &mut self.editor_active).show(ui);
                if let Some(key) = result.closed {
                    self.last_command = format!("Closed editor {key}");
                }
                if result.reordered {
                    self.last_command = "Reordered editor tabs".into();
                }
                if result.add_clicked {
                    let id = self.next_editor_tab_id;
                    self.next_editor_tab_id = self.next_editor_tab_id.saturating_add(1);
                    let key = format!("custom-{id}");
                    self.editor_tabs.push(
                        EditorTab::new(key.clone(), format!("Editor {id}")).icon(Icon::Layers),
                    );
                    self.editor_active = Some(key);
                }
                let active_title = self
                    .editor_tabs
                    .iter()
                    .find(|tab| Some(tab.key.as_str()) == self.editor_active.as_deref())
                    .map_or("No editor open", |tab| tab.title.as_str());
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new(format!("Active editor: {active_title}"))
                        .color(ui.theme().palette.text_muted),
                );
            }
            "Tabs" => {
                ui.add(Tabs::new(
                    &mut self.tab,
                    &[Tab::new("Shape"), Tab::new("Leaf")],
                ));
            }
            "Section header" => {
                SectionHeader::new("Trunk").show(ui, |ui| {
                    ui.label("Properties");
                });
            }
            "Node canvas" => {
                let out = NodeCanvas::new(
                    &mut self.graph_nodes,
                    &mut self.graph_connections,
                    &mut self.graph_selected,
                    &mut self.graph_pending,
                    &mut self.graph_view,
                )
                .multi_selection(&mut self.graph_multi_selected)
                .minimap(true)
                .height(460.0)
                .show(ui);
                if out.connection_added.is_some() {
                    self.last_command =
                        format!("{} graph connections", self.graph_connections.len());
                } else if let Some(removed) = out.node_removed {
                    self.last_command = format!("Removed {removed}");
                }
                ui.horizontal(|ui| {
                    let nodes_label = format!("{} nodes", self.graph_nodes.len());
                    let wires_label = format!("{} wires", self.graph_connections.len());
                    let zoom_label = format!("{:.0}%", self.graph_view.zoom * 100.0);
                    ui.add(Badge::new(&nodes_label));
                    ui.add(Badge::new(&wires_label));
                    ui.add(Badge::new(&zoom_label));
                });
            }
            "Curve editor" => {
                let out = CurveEditor::new(&mut self.curve_points, &mut self.curve_selected)
                    .x_range(0.0..=1.0)
                    .y_range(0.0..=1.0)
                    .interpolation(CurveInterpolation::Smooth)
                    .height(190.0)
                    .show(ui);
                if out.points_changed {
                    self.last_command = format!("{} curve points", self.curve_points.len());
                }
            }
            "Timeline tracks" => {
                let out = TimelineTrackEditor::new(
                    &mut self.timeline_tracks,
                    &mut self.timeline_frame,
                    &mut self.timeline_key_selection,
                    1..=240,
                )
                .max_height(260.0)
                .show(ui);
                if out.changed {
                    self.last_command = format!("{} animated tracks", self.timeline_tracks.len(),);
                }
                if out.frame_changed {
                    self.timeline_playing = false;
                }
            }
            "Timeline" => {
                let markers = [
                    TimelineMarker::new(1, "Start"),
                    TimelineMarker::new(48, "Branch bend"),
                    TimelineMarker::new(120, "Leaf open"),
                    TimelineMarker::new(240, "End"),
                ];
                let out = Timeline::new(
                    &mut self.timeline_frame,
                    &mut self.timeline_playing,
                    1..=240,
                )
                .fps(24)
                .markers(&markers)
                .show(ui);
                if out.frame_changed {
                    self.last_command = format!("Frame {}", self.timeline_frame);
                }
                ui.label(
                    egui::RichText::new(if self.timeline_playing {
                        "Playback requested — timing is owned by the app."
                    } else {
                        "Playback paused."
                    })
                    .color(ui.theme().palette.text_muted),
                );
            }
            "Tooltip" => {
                ui.add(Button::new("Hover me").full_width())
                    .tooltip_keys("Duplicate", "Ctrl+D");
            }
            "Checkbox" => {
                ui.add(Checkbox::new(&mut self.checked).label("Snap to grid"));
                ui.add(Checkbox::new(&mut self.on).label("Cast shadows"));
            }
            "Radio group" => {
                ui.add(RadioGroup::new(&mut self.radio, &["Draft", "Final"]).label("Quality"));
            }
            "Segmented" => {
                ui.add(
                    Segmented::new(
                        &mut self.segment,
                        &[Segment::new("List"), Segment::new("Grid")],
                    )
                    .label("View"),
                );
            }
            "Accent picker" => {
                ui.add(
                    AccentPicker::new(&mut self.accent, &[CORE, GROVE, STREAM, MUSLIN, OPENEMBER])
                        .label("Accent"),
                );
            }
            "Context menu" => self.menu_row(ui),
            "List row" => self.list(ui),
            "Asset browser" => {
                let assets = [
                    AssetItem::new("oak_mesh", "English Oak", "Mesh")
                        .detail("12,480 vertices")
                        .icon(Icon::Cube),
                    AssetItem::new("oak_bark", "Oak Bark", "Material")
                        .detail("2K · PBR")
                        .icon(Icon::Leaf),
                    AssetItem::new("pine_mesh", "Scots Pine", "Mesh")
                        .detail("8,120 vertices")
                        .icon(Icon::Cube),
                    AssetItem::new("wind_field", "Wind Field", "Force")
                        .detail("Simulation")
                        .icon(Icon::Sliders),
                    AssetItem::new("leaf_card", "Leaf Card", "Geometry")
                        .detail("4 variants")
                        .icon(Icon::Layers),
                    AssetItem::new("meadow", "Meadow", "Collection")
                        .detail("128 assets")
                        .icon(Icon::Grid),
                    AssetItem::new("bark_noise", "Bark Noise", "Texture")
                        .detail("Procedural")
                        .icon(Icon::Settings),
                    AssetItem::new("branch_generator", "Branch Generator", "Node")
                        .detail("Geometry")
                        .icon(Icon::Move),
                ];
                let out = AssetBrowser::new(
                    &assets,
                    &mut self.asset_query,
                    &mut self.asset_selected,
                    &mut self.asset_view,
                )
                .sort_by(AssetSort::Name)
                .columns(4)
                .max_height(320.0)
                .show(ui);
                if out.selection_changed {
                    self.last_command = out.selected_key.unwrap_or_default();
                }
            }
            "Tree view" => {
                let nodes = [
                    TreeNode::new("scene", "Scene")
                        .icon(Icon::Cube)
                        .expanded(true),
                    TreeNode::new("oak", "English oak")
                        .icon(Icon::Leaf)
                        .parent("scene")
                        .expanded(true),
                    TreeNode::new("trunk", "Trunk")
                        .icon(Icon::Cube)
                        .parent("oak")
                        .detail("6.2 m"),
                    TreeNode::new("branches", "Branches")
                        .icon(Icon::Layers)
                        .parent("oak")
                        .detail("48"),
                    TreeNode::new("leaves", "Leaves")
                        .icon(Icon::Leaf)
                        .parent("oak"),
                ];
                TreeView::new(&nodes, &mut self.tree_selected).show(ui);
            }
            "Data table" => {
                self.table(ui);
                primitives::field_message(
                    ui,
                    "Click a column heading to sort. Only visible rows are drawn.",
                    false,
                );
            }

            "Toast host" => {
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .add(Button::new("Export complete").icon(Icon::Export))
                        .clicked()
                    {
                        let id = self.next_toast_id;
                        self.next_toast_id = self.next_toast_id.saturating_add(1);
                        self.toasts.push(
                            ToastMessage::new(
                                id,
                                "Export complete",
                                "Oak.glb was written to exports/",
                            )
                            .tone(ToastTone::Success),
                        );
                    }
                    if ui
                        .add(Button::new("Bake warning").icon(Icon::Alert))
                        .clicked()
                    {
                        let id = self.next_toast_id;
                        self.next_toast_id = self.next_toast_id.saturating_add(1);
                        self.toasts.push(
                            ToastMessage::new(
                                id,
                                "Bake needs attention",
                                "Two texture channels use a lower resolution.",
                            )
                            .tone(ToastTone::Warning)
                            .duration(8.0),
                        );
                    }
                    if ui
                        .add(Button::new("Persistent error").icon(Icon::Close))
                        .clicked()
                    {
                        let id = self.next_toast_id;
                        self.next_toast_id = self.next_toast_id.saturating_add(1);
                        self.toasts.push(
                            ToastMessage::new(
                                id,
                                "Simulation failed",
                                "The cache could not be written. Check disk permissions.",
                            )
                            .tone(ToastTone::Danger)
                            .persistent(),
                        );
                    }
                });
                ToastHost::new()
                    .placement(ToastPlacement::TopRight)
                    .max_visible(3)
                    .show(ui.ctx(), &mut self.toasts);
                ui.label(
                    egui::RichText::new(format!("{} notifications active", self.toasts.len()))
                        .color(ui.theme().palette.text_muted),
                );
            }
            "Status bar" => {
                StatusBar::new()
                    .left(|ui| {
                        ui.label("Move tool  ·  G");
                    })
                    .right(|ui| {
                        ui.label("12,480 vertices");
                        ui.separator();
                        ui.add(Badge::new("GPU ready").tone(BadgeTone::Success));
                    })
                    .show(ui);
            }
            "Scroll area" => scrolled_rows(ui),
            "Splitter" => self.split(ui),
            "Badge" => {
                ui.add(Badge::new("v0.3.0"));
                ui.add(
                    Badge::new("Saved")
                        .tone(BadgeTone::Accent)
                        .icon(Icon::Check),
                );
            }
            "Progress bar" => {
                ui.add(ProgressBar::new(self.progress).show_value(true));
            }
            "Spinner" => {
                ui.add(Spinner::new().label("Baking"));
            }
            "Banner" => {
                Banner::new("Exported.").tone(BannerTone::Accent).show(ui);
            }
            _ => {}
        }
    }

    fn table(&mut self, ui: &mut egui::Ui) {
        ui.checkbox(&mut self.table_show_state, "Show status column");
        let columns = [
            TableColumn::new("Object").width(150.0),
            TableColumn::new("Type").width(92.0),
            TableColumn::new("Vertices").align(Align::Max),
            TableColumn::new("State")
                .width(86.0)
                .sortable(false)
                .visible(self.table_show_state),
        ];
        let oak_cells = [
            TableCell::text("English Oak"),
            TableCell::text("Mesh"),
            TableCell::formatted_number(12_480.0, "12,480"),
            TableCell::badge("Ready", BadgeTone::Success),
        ];
        let pine_cells = [
            TableCell::text("Scots Pine"),
            TableCell::text("Mesh"),
            TableCell::formatted_number(8_120.0, "8,120"),
            TableCell::badge("Ready", BadgeTone::Success),
        ];
        let scatter_cells = [
            TableCell::text("Ground Scatter"),
            TableCell::text("Instances"),
            TableCell::number(2_400.0),
            TableCell::badge("Live", BadgeTone::Accent),
        ];
        let wind_cells = [
            TableCell::text("Wind Field"),
            TableCell::text("Force"),
            TableCell::text("—"),
            TableCell::boolean(true),
        ];
        let rows = [
            TableRow::typed("oak", &oak_cells),
            TableRow::typed("pine", &pine_cells),
            TableRow::typed("scatter", &scatter_cells),
            TableRow::typed("wind", &wind_cells),
        ];
        let mut row_action = None;
        let mut row_menu = |key: &str, ui: &mut egui::Ui| {
            if ui
                .add(MenuItem::new("Inspect").icon(Icon::Search))
                .clicked()
            {
                row_action = Some(format!("Inspect {key}"));
            }
            if ui
                .add(MenuItem::new("Duplicate").shortcut("Ctrl+D"))
                .clicked()
            {
                row_action = Some(format!("Duplicate {key}"));
            }
            if ui
                .add(MenuItem::new("Delete").icon(Icon::Trash).danger())
                .clicked()
            {
                row_action = Some(format!("Delete {key}"));
            }
        };
        DataTable::new(&columns, &rows, &mut self.table_selected)
            .row_context_menu(&mut row_menu)
            .filter(&mut self.table_query)
            .max_height(150.0)
            .show(ui);
        if let Some(action) = row_action {
            self.table_action = action;
        }
        if !self.table_action.is_empty() {
            ui.label(
                egui::RichText::new(format!("Last row action: {}", self.table_action))
                    .color(ui.theme().palette.text_muted),
            );
        }
    }

    fn menu_row(&mut self, ui: &mut egui::Ui) {
        let target = ui.add(
            ListRow::new("Bark material")
                .icon(Icon::Layers)
                .detail("Right-click"),
        );
        ContextMenu::new(&target).show(|ui| {
            let items = [
                MenuItem::new("Rename").icon(Icon::Cursor).shortcut("F2"),
                MenuItem::new("Duplicate").shortcut("Ctrl+D"),
                MenuItem::new("Paste").enabled(false),
                MenuItem::new("Delete")
                    .icon(Icon::Trash)
                    .danger()
                    .shortcut("Del"),
            ];
            for (item, name) in items
                .into_iter()
                .zip(["Rename", "Duplicate", "Paste", "Delete"])
            {
                if ui.add(item).clicked() {
                    self.last_action = Some(name);
                }
            }
        });
    }

    fn list(&mut self, ui: &mut egui::Ui) {
        let rows = [
            ("Trunk", Icon::Cube, "12"),
            ("Branches", Icon::Layers, "48"),
            ("Twigs", Icon::Layers, "310"),
        ];
        for (i, (name, icon, detail)) in rows.into_iter().enumerate() {
            let row = ListRow::new(name)
                .icon(icon)
                .detail(detail)
                .selected(self.row == i)
                .indent(if i == 0 { 0.0 } else { 12.0 });
            if ui.add(row).clicked() {
                self.row = i;
            }
        }
    }

    fn split(&mut self, ui: &mut egui::Ui) {
        let p = ui.theme().palette;
        egui::Frame::new()
            .fill(p.well)
            .corner_radius(4)
            .inner_margin(egui::Margin::same(8))
            .show(ui, |ui| {
                let width = ui.available_width();
                let pane = |name: &'static str| {
                    move |ui: &mut egui::Ui| {
                        ui.horizontal(|ui| {
                            ui.add_space(6.0);
                            ui.label(name);
                        });
                    }
                };
                ui.allocate_ui_with_layout(vec2(width, 80.0), Layout::top_down(Align::Min), |ui| {
                    Splitter::horizontal(&mut self.split, 60.0..=(width - 60.0).max(60.0))
                        .default_size(width * 0.4)
                        .label("Outliner split")
                        .show(ui, pane("Outliner"), pane("Viewport"));
                });
            });
    }

    fn modal(&mut self, ui: &mut egui::Ui) {
        if !self.modal_open {
            return;
        }
        let out = Modal::new("Rename layer")
            .width(360.0)
            .show(ui.ctx(), |ui| {
                ui.label("Give the layer a new name.");
                ui.add(TextInput::new(&mut self.layer).label("Name"));
            });
        if out.should_close {
            self.modal_open = false;
        }
    }

    fn stack(&mut self, ui: &mut egui::Ui) {
        primitives::stack(ui, |ui| {
            ui.add(
                NumberInput::new(&mut self.number)
                    .inline("Height")
                    .range(0.0..=20.0)
                    .step(0.1)
                    .decimals(2)
                    .unit("m")
                    .default_value(2.4)
                    .join(Join::Top),
            );
            ui.add(
                NumberInput::new(&mut self.other)
                    .inline("Radius")
                    .range(0.0..=2.0)
                    .step(0.01)
                    .decimals(2)
                    .unit("m")
                    .default_value(0.32)
                    .join(Join::Bottom),
            );
        });
    }

    fn variants(&mut self, ui: &mut egui::Ui) {
        let options = ["Perlin", "Simplex", "Worley", "Value", "Curl"];
        match PAGES[self.page].name {
            "Button" => {
                row(ui, "Primary", |ui| {
                    ui.add(Button::primary("Grow tree"));
                    ui.add_enabled(false, Button::primary("Disabled"));
                });
                row(ui, "Secondary", |ui| {
                    ui.add(Button::new("Save").icon(Icon::Check));
                    ui.add_enabled(false, Button::new("Disabled"));
                });
                row(ui, "Subtle", |ui| {
                    ui.add(Button::subtle("Cancel"));
                    ui.add_enabled(false, Button::subtle("Disabled"));
                });
                row(ui, "Destructive", |ui| {
                    ui.add(Button::destructive("Delete").icon(Icon::Trash));
                    ui.add_enabled(false, Button::destructive("Disabled"));
                });
            }
            "Toolbar" => {
                row(ui, "Groups", |ui| {
                    Toolbar::new()
                        .group(|ui| {
                            ui.add(IconButton::new(Icon::Cursor, "Select").selected(true));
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
                });
                row(ui, "Mixed actions", |ui| {
                    Toolbar::new()
                        .group(|ui| {
                            ui.add(Button::new("Save").icon(Icon::Check));
                            ui.add(IconButton::new(Icon::Undo, "Undo"));
                        })
                        .separator()
                        .group(|ui| {
                            ui.add(Badge::new("3 selected"));
                        })
                        .show(ui);
                });
            }
            "Icon button" => {
                for (name, variant) in [
                    ("Primary", ButtonVariant::Primary),
                    ("Secondary", ButtonVariant::Secondary),
                    ("Subtle", ButtonVariant::Subtle),
                    ("Destructive", ButtonVariant::Destructive),
                ] {
                    row(ui, name, |ui| {
                        ui.push_id(name, |ui| {
                            ui.horizontal(|ui| {
                                let icon = if variant == ButtonVariant::Destructive {
                                    Icon::Trash
                                } else {
                                    Icon::Plus
                                };
                                ui.add(IconButton::new(icon, name).variant(variant));
                                ui.add_enabled(
                                    false,
                                    IconButton::new(icon, "Disabled").variant(variant),
                                );
                            });
                        });
                    });
                }
                row(ui, "Selected", |ui| {
                    ui.add(
                        IconButton::new(Icon::Lock, "Locked")
                            .selected(true)
                            .shortcut("L"),
                    );
                });
            }
            "Text input" => {
                row(ui, "Standard", |ui| {
                    ui.add(TextInput::new(&mut self.text).label("Standard"));
                });
                row(ui, "Search", |ui| {
                    ui.add(TextInput::search(&mut self.search).hint("Search assets"));
                });
                row(ui, "Editable", |ui| {
                    ui.add(TextInput::editable(&mut self.name).label("Editable"));
                });
                row(ui, "Error", |ui| {
                    let mut bad = String::from("oak bark?");
                    ui.vertical(|ui| {
                        ui.add(TextInput::new(&mut bad).error(true).label("Error"));
                        primitives::field_message(
                            ui,
                            "Use letters, numbers and underscores.",
                            true,
                        );
                    });
                });
                row(ui, "Disabled", |ui| {
                    let mut off = String::from("oak_bark");
                    ui.add_enabled(false, TextInput::new(&mut off).label("Disabled"));
                });
            }
            "Number input" => {
                row(ui, "Mixed selection", |ui| {
                    ui.vertical(|ui| {
                        let response = ui.add(
                            NumberInput::new(&mut self.number)
                                .label("Height")
                                .unit("m")
                                .decimals(2)
                                .default_value(2.4)
                                .mixed_value(self.number_mixed),
                        );
                        if response.changed() {
                            self.number_mixed = false;
                        }
                        primitives::field_message(
                            ui,
                            "An em dash means the selected objects have different values.",
                            false,
                        );
                    });
                });
                row(ui, "Stacked", |ui| {
                    ui.vertical(|ui| self.stack(ui));
                });
                row(ui, "Single", |ui| {
                    ui.add(
                        NumberInput::new(&mut self.number)
                            .label("Single")
                            .step(0.1)
                            .decimals(3)
                            .unit("m"),
                    );
                });
                row(ui, "Disabled", |ui| {
                    ui.add_enabled(
                        false,
                        NumberInput::new(&mut self.number.clone())
                            .label("Disabled")
                            .decimals(1)
                            .unit("m"),
                    );
                });
                row(ui, "Reset to default", |ui| {
                    let gap = ui.spacing().item_spacing.x;
                    let control = ui.theme().metrics.control;
                    let width = ui.available_width() - control - gap;
                    ui.horizontal(|ui| {
                        ui.add(
                            NumberInput::new(&mut self.number)
                                .inline("Height")
                                .step(0.1)
                                .decimals(2)
                                .unit("m")
                                .default_value(2.4)
                                .width(width),
                        );
                        primitives::reset_to_default(ui, &mut self.number, &2.4, "Reset height");
                    });
                });
            }
            "Vector input" => {
                row(ui, "Mixed axes", |ui| {
                    ui.vertical(|ui| {
                        let response = ui.add(
                            VectorInput::new(&mut self.vector)
                                .label("Location")
                                .unit("m")
                                .mixed_value(self.vector_mixed),
                        );
                        if response.changed() {
                            self.vector_mixed = [false; 3];
                        }
                        primitives::field_message(
                            ui,
                            "Each axis can be mixed independently.",
                            false,
                        );
                    });
                });
                row(ui, "Location", |ui| {
                    ui.add(
                        VectorInput::new(&mut self.vector)
                            .label("Location")
                            .unit("m")
                            .step(0.01)
                            .decimals(3),
                    );
                });
                row(ui, "Rotation", |ui| {
                    ui.add(
                        VectorInput::new(&mut self.vector)
                            .label("Rotation")
                            .unit("°")
                            .step(1.0)
                            .decimals(1),
                    );
                });
                row(ui, "Reset values", |ui| {
                    ui.add(
                        VectorInput::new(&mut self.vector)
                            .label("Position")
                            .default_value([0.0, 0.0, 0.0])
                            .decimals(2),
                    );
                });
            }

            "Range input" => {
                row(ui, "Density band", |ui| {
                    ui.add(
                        RangeInput::new(&mut self.range_min, &mut self.range_max, 0.0..=1.0)
                            .label("Density")
                            .step(0.01)
                            .decimals(2),
                    );
                });
                row(ui, "Frame range", |ui| {
                    ui.add(
                        RangeInput::new(&mut self.range_min, &mut self.range_max, 1.0..=240.0)
                            .label("Frames")
                            .step(1.0)
                            .decimals(0),
                    );
                });
            }
            "Slider" => {
                row(ui, "Labelled", |ui| {
                    ui.add(
                        Slider::new(&mut self.slider, 0.0..=1.0)
                            .inline("Density")
                            .step(0.01)
                            .decimals(2)
                            .default_value(0.5),
                    );
                });
                row(ui, "Value only", |ui| {
                    ui.add(
                        Slider::new(&mut self.slider, 0.0..=1.0)
                            .label("Value")
                            .step(0.01)
                            .decimals(2),
                    );
                });
                row(ui, "Disabled", |ui| {
                    ui.add_enabled(
                        false,
                        Slider::new(&mut self.slider.clone(), 0.0..=1.0)
                            .inline("Density")
                            .decimals(2),
                    );
                });
            }
            "Colour ramp" => {
                for (name, interpolation) in [
                    ("RGB interpolation", ColorRampInterpolation::Rgb),
                    ("Constant interpolation", ColorRampInterpolation::Constant),
                ] {
                    row(ui, name, |ui| {
                        ColorRampEditor::new(&mut self.ramp_stops, &mut self.ramp_selected)
                            .interpolation(interpolation)
                            .height(64.0)
                            .show(ui);
                    });
                }
            }
            "Color input" => {
                row(ui, "Material", |ui| {
                    ui.add(ColorInput::new(&mut self.color).label("Base colour"));
                });
                row(ui, "Unlabelled", |ui| {
                    ui.add(ColorInput::new(&mut self.color));
                });
                row(ui, "Disabled", |ui| {
                    let mut locked = self.color;
                    ui.add_enabled(false, ColorInput::new(&mut locked).label("Locked colour"));
                });
            }
            "Toggle" => {
                row(ui, "Switch", |ui| {
                    ui.add(Toggle::new(&mut self.on).label("Animate"));
                    ui.add_enabled(false, Toggle::new(&mut true.clone()).label("Disabled"));
                });
            }
            "Dropdown" => {
                row(ui, "Standard", |ui| {
                    ui.add(Dropdown::new("standard", &mut self.choice, &options).label("Noise"));
                });
                row(ui, "Searchable", |ui| {
                    ui.add(
                        Dropdown::new("search", &mut self.choice, &options)
                            .searchable()
                            .label("Noise search"),
                    );
                });
                row(ui, "Disabled", |ui| {
                    ui.add_enabled(
                        false,
                        Dropdown::new("off", &mut self.choice.clone(), &options)
                            .label("Disabled noise"),
                    );
                });
            }
            "Profiler panel" => {
                row(ui, "Metric states", |ui| {
                    ui.add(Badge::new("Normal").tone(BadgeTone::Success));
                    ui.add(Badge::new("Warning").tone(BadgeTone::Warning));
                    ui.add(Badge::new("Critical").tone(BadgeTone::Danger));
                });
                row(ui, "Readouts", |ui| {
                    ui.add(Badge::new("Current"));
                    ui.add(Badge::new("Average"));
                    ui.add(Badge::new("Peak"));
                    ui.add(Badge::new("History"));
                });
            }
            "Dock space" => {
                row(ui, "Workspace structure", |ui| {
                    ui.add(Badge::new("Nested splits"));
                    ui.add(Badge::new("Tabbed regions"));
                    ui.add(Badge::new("Resizable panels").tone(BadgeTone::Accent));
                });
                row(ui, "App-owned content", |ui| {
                    ui.label(
                        "The layout stores panel IDs; each application draws its own editors.",
                    );
                });
            }
            "Editor tabs" => {
                row(ui, "Closable and pinned", |ui| {
                    let open_label = format!("{} open", self.editor_tabs.len());
                    ui.add(Badge::new(&open_label).tone(BadgeTone::Accent));
                    ui.add(Badge::new("Drag to reorder"));
                    ui.add(Badge::new("App-owned content"));
                });
            }
            "Tabs" => {
                row(ui, "Horizontal", |ui| {
                    ui.add(Tabs::new(
                        &mut self.tab,
                        &[
                            Tab::new("Geometry").icon(Icon::Cube),
                            Tab::new("Material"),
                            Tab::new("Locked").enabled(false),
                        ],
                    ));
                });
                row(ui, "Icon column", |ui| {
                    let tabs = [
                        Tab::new("Shape").icon(Icon::Cube),
                        Tab::new("Foliage").icon(Icon::Leaf),
                        Tab::new("Export").icon(Icon::Export),
                    ];
                    ui.add(Tabs::new(&mut self.side, &tabs).vertical());
                });
            }
            "Section header" => {
                SectionHeader::new("Collapsible group")
                    .actions(|ui| {
                        ui.add(IconButton::new(Icon::Undo, "Reset group"));
                    })
                    .show(ui, |ui| self.stack(ui));
                SectionHeader::new("Closed by default")
                    .default_open(false)
                    .show(ui, |ui| {
                        ui.label("Hidden until opened.");
                    });
                SectionHeader::new("Fixed heading").fixed().show(ui, |_| {});
            }
            "Node canvas" => {
                row(ui, "Graph features", |ui| {
                    ui.add(Badge::new("Pan + zoom").tone(BadgeTone::Accent));
                    ui.add(Badge::new("Typed sockets"));
                    ui.add(Badge::new("Movable nodes"));
                    ui.add(Badge::new("Live wires"));
                    ui.add(Badge::new("Minimap"));
                });
                row(ui, "Connection workflow", |ui| {
                    ui.label("Click an output socket, then a compatible input socket.");
                });
            }
            "Curve editor" => {
                for (name, interpolation) in [
                    ("Linear", CurveInterpolation::Linear),
                    ("Smooth", CurveInterpolation::Smooth),
                    ("Step", CurveInterpolation::Step),
                ] {
                    row(ui, name, |ui| {
                        CurveEditor::new(&mut self.curve_points, &mut self.curve_selected)
                            .interpolation(interpolation)
                            .height(112.0)
                            .show(ui);
                    });
                }
            }
            "Timeline tracks" => {
                row(ui, "Key types", |ui| {
                    ui.add(Badge::new("Constant"));
                    ui.add(Badge::new("Linear").tone(BadgeTone::Accent));
                    ui.add(Badge::new("Bezier").tone(BadgeTone::Success));
                });
                row(ui, "Track operations", |ui| {
                    ui.add(Badge::new("Select"));
                    ui.add(Badge::new("Move"));
                    ui.add(Badge::new("Add"));
                    ui.add(Badge::new("Delete"));
                });
            }
            "Timeline" => {
                row(ui, "Transport state", |ui| {
                    ui.add(Badge::new("Frame 048"));
                    ui.add(
                        Badge::new(if self.timeline_playing {
                            "Playing"
                        } else {
                            "Paused"
                        })
                        .tone(if self.timeline_playing {
                            BadgeTone::Success
                        } else {
                            BadgeTone::Neutral
                        }),
                    );
                    ui.add(Badge::new("24 fps").tone(BadgeTone::Accent));
                });
                row(ui, "Markers", |ui| {
                    ui.add(Badge::new("Start"));
                    ui.add(Badge::new("Keyframe 048"));
                    ui.add(Badge::new("End"));
                });
            }
            "Tooltip" => {
                row(ui, "Title", |ui| {
                    ui.add(Button::new("Hover me")).tooltip("Bake");
                });
                row(ui, "Shortcut", |ui| {
                    ui.add(Button::new("Hover me"))
                        .tooltip_keys("Duplicate", "Ctrl+D");
                });
                row(ui, "Description", |ui| {
                    ui.add(Button::new("Hover me")).tooltip_with(
                        Tooltip::new("Bake")
                            .description("Writes the simulation to disk so playback is instant."),
                    );
                });
            }
            "Checkbox" => {
                row(ui, "Standard", |ui| {
                    ui.add(Checkbox::new(&mut self.checked).label("Snap to grid"));
                    ui.add(Checkbox::new(&mut self.on).label("Cast shadows"));
                });
                row(ui, "Disabled", |ui| {
                    ui.add_enabled(false, Checkbox::new(&mut true.clone()).label("Locked"));
                });
            }
            "Radio group" => {
                row(ui, "Column", |ui| {
                    ui.add(
                        RadioGroup::new(&mut self.radio, &["Draft", "Final", "Archive"])
                            .label("Quality"),
                    );
                });
                row(ui, "Row", |ui| {
                    ui.add(
                        RadioGroup::new(&mut self.radio, &["Meters", "Feet"])
                            .horizontal()
                            .label("Units"),
                    );
                });
                row(ui, "Disabled", |ui| {
                    ui.add_enabled(
                        false,
                        RadioGroup::new(&mut self.radio.clone(), &["Auto", "Manual"])
                            .horizontal()
                            .label("Disabled units"),
                    );
                });
            }
            "Segmented" => {
                row(ui, "Standard", |ui| {
                    ui.add(
                        Segmented::new(
                            &mut self.segment,
                            &[
                                Segment::new("List").icon(Icon::Grid),
                                Segment::new("Grid"),
                                Segment::new("Tree").enabled(false),
                            ],
                        )
                        .label("View"),
                    );
                });
                row(ui, "Disabled", |ui| {
                    ui.add_enabled(
                        false,
                        Segmented::new(
                            &mut self.segment.clone(),
                            &[Segment::new("On"), Segment::new("Off")],
                        )
                        .label("Disabled view"),
                    );
                });
            }
            "Accent picker" => {
                row(ui, "With name", |ui| {
                    ui.add(
                        AccentPicker::new(
                            &mut self.accent,
                            &[CORE, GROVE, STREAM, MUSLIN, OPENEMBER],
                        )
                        .label("Accent preview")
                        .names(true),
                    );
                });
                row(ui, "Disabled", |ui| {
                    ui.add_enabled(
                        false,
                        AccentPicker::new(
                            &mut self.accent.clone(),
                            &[CORE, GROVE, STREAM, MUSLIN, OPENEMBER],
                        )
                        .label("Disabled accent"),
                    );
                });
            }
            "Context menu" => {
                self.menu_row(ui);
                let note = match self.last_action {
                    Some(action) => format!("Last action: {action}"),
                    None => "Right-click the row".to_owned(),
                };
                primitives::field_message(ui, &note, false);
            }
            "List row" => {
                self.list(ui);
                ui.add_enabled(false, ListRow::new("Hidden layer").detail("off"));
            }

            "Asset browser" => {
                row(ui, "Presentation", |ui| {
                    ui.add(
                        Badge::new(if self.asset_view == AssetView::Grid {
                            "Grid"
                        } else {
                            "List"
                        })
                        .tone(BadgeTone::Accent),
                    );
                    ui.add(Badge::new("Searchable"));
                    ui.add(Badge::new("Selectable"));
                });
                row(ui, "Sorting", |ui| {
                    ui.add(Badge::new("Name"));
                    ui.add(Badge::new("Type"));
                });
            }
            "Tree view" => {
                let nodes = [
                    TreeNode::new("oak", "English oak")
                        .icon(Icon::Leaf)
                        .expanded(true),
                    TreeNode::new("trunk", "Trunk")
                        .icon(Icon::Cube)
                        .parent("oak")
                        .detail("6.2 m"),
                    TreeNode::new("branches", "Primary branches")
                        .icon(Icon::Layers)
                        .parent("oak")
                        .detail("48"),
                    TreeNode::new("twigs", "Twigs")
                        .icon(Icon::Layers)
                        .parent("branches")
                        .detail("310"),
                    TreeNode::new("canopy", "Canopy")
                        .icon(Icon::Leaf)
                        .parent("oak"),
                ];
                TreeView::new(&nodes, &mut self.tree_selected).show(ui);
                ui.add_space(6.0);
                if let Some(selected) = self.tree_selected.as_deref() {
                    ui.label(
                        egui::RichText::new(format!("Selected: {selected}"))
                            .color(ui.theme().palette.text_muted),
                    );
                }
            }
            "Data table" => {
                row(ui, "Sortable rows", |ui| {
                    self.table(ui);
                });
                row(ui, "Empty state", |ui| {
                    let columns = [
                        TableColumn::new("Object").width(150.0),
                        TableColumn::new("Vertices").align(Align::Max),
                    ];
                    let rows: [TableRow<'_>; 0] = [];
                    DataTable::new(&columns, &rows, &mut self.table_selected)
                        .max_height(76.0)
                        .empty_label("No objects in this collection")
                        .show(ui);
                });
                primitives::field_message(
                    ui,
                    "Column headings sort the current list. Only visible body rows are drawn.",
                    false,
                );
            }
            "Scroll area" => scrolled_rows(ui),
            "Splitter" => self.split(ui),
            "Badge" => {
                row(ui, "Tones", |ui| {
                    ui.add(Badge::new("v0.3.0"));
                    ui.add(
                        Badge::new("Saved")
                            .tone(BadgeTone::Accent)
                            .icon(Icon::Check),
                    );
                    ui.add(
                        Badge::new("Baked")
                            .tone(BadgeTone::Success)
                            .icon(Icon::Check),
                    );
                    ui.add(
                        Badge::new("Needs review")
                            .tone(BadgeTone::Warning)
                            .icon(Icon::Alert),
                    );
                    ui.add(
                        Badge::new("2 errors")
                            .tone(BadgeTone::Danger)
                            .icon(Icon::Alert),
                    );
                });
                row(ui, "Disabled", |ui| {
                    ui.add_enabled(false, Badge::new("Disabled"));
                });
            }
            "Progress bar" => {
                row(ui, "Labelled", |ui| {
                    ui.add(
                        ProgressBar::new(self.progress)
                            .label("Exporting mesh")
                            .show_value(true),
                    );
                });
                row(ui, "Plain", |ui| {
                    ui.add(ProgressBar::new(0.3).width(160.0));
                });
                row(ui, "Disabled", |ui| {
                    ui.add_enabled(false, ProgressBar::new(0.55).show_value(true));
                });
            }
            "Spinner" => {
                row(ui, "Labelled", |ui| {
                    ui.add(Spinner::new().label("Baking simulation"));
                });
                row(ui, "Small", |ui| {
                    ui.add(Spinner::new().size(14.0));
                });
                row(ui, "Disabled", |ui| {
                    ui.add_enabled(false, Spinner::new().label("Stopped"));
                });
            }
            "Banner" => {
                if self.banner_open {
                    let out = Banner::new("Mesh exported to exports/oak_01")
                        .title("Export complete")
                        .tone(BannerTone::Accent)
                        .action("Show in folder")
                        .dismissible(true)
                        .show(ui);
                    self.banner_open = !out.dismissed;
                } else if ui.add(Button::new("Show the banner again")).clicked() {
                    self.banner_open = true;
                }
                Banner::new("Bark texture is wider than 4K and will be downscaled.")
                    .tone(BannerTone::Neutral)
                    .icon(Icon::Alert)
                    .show(ui);
                Banner::new("Could not write exports/oak_01: disk is full.")
                    .title("Export failed")
                    .tone(BannerTone::Danger)
                    .show(ui);
            }
            "Modal" => {
                if ui
                    .add(Button::new("Rename layer...").icon(Icon::Cursor))
                    .clicked()
                {
                    self.modal_open = true;
                }
                self.modal(ui);
            }
            "Command palette" => {
                row(ui, "Search targets", |ui| {
                    ui.add(Badge::new("Actions"));
                    ui.add(Badge::new("Tools"));
                    ui.add(Badge::new("Panels"));
                    ui.add(Badge::new("Files"));
                });
                row(ui, "Disabled action", |ui| {
                    ui.add(
                        ListRow::new("Cancel render")
                            .icon(Icon::Close)
                            .detail("Unavailable"),
                    );
                });
            }
            "Popover" => {
                row(ui, "Anchored settings", |ui| {
                    let trigger = ui.add(IconButton::new(Icon::Sliders, "Quick settings"));
                    Popover::new(&trigger)
                        .title("Viewport settings")
                        .width(280.0)
                        .show(|ui| {
                            ui.add(Toggle::new(&mut self.popover_grid).label("Ground grid"));
                            ui.add(Toggle::new(&mut self.popover_gizmo).label("Transform gizmo"));
                            ui.separator();
                            ui.label("Changes apply immediately.");
                        });
                });
                row(ui, "Compact trigger", |ui| {
                    let trigger = ui.add(Button::subtle("Overlay options"));
                    Popover::new(&trigger).width(220.0).show(|ui| {
                        ui.add(Toggle::new(&mut self.popover_grid).label("Show overlays"));
                    });
                });
            }

            "Toast host" => {
                row(ui, "Semantic states", |ui| {
                    ui.add(Badge::new("Exported").tone(BadgeTone::Success));
                    ui.add(Badge::new("Needs attention").tone(BadgeTone::Warning));
                    ui.add(Badge::new("Failed").tone(BadgeTone::Danger));
                });
                row(ui, "Lifetime", |ui| {
                    ui.add(Badge::new("5 second timeout"));
                    ui.add(Badge::new("Persistent"));
                });
            }
            "Status bar" => {
                row(ui, "Workspace", |ui| {
                    StatusBar::new()
                        .left(|ui| {
                            ui.label("Object mode");
                            ui.separator();
                            ui.label("Move  ·  G");
                        })
                        .right(|ui| {
                            ui.add(Badge::new("3 selected"));
                            ui.label("12,480 vertices");
                        })
                        .show(ui);
                });
                row(ui, "Simulation", |ui| {
                    StatusBar::new()
                        .left(|ui| {
                            ui.label("Frame 024 / 240");
                        })
                        .right(|ui| {
                            ui.add(Badge::new("Baking").tone(BadgeTone::Warning));
                            ui.label("GPU  6.4 ms");
                        })
                        .show(ui);
                });
            }
            _ => {
                for role in TextRole::ALL {
                    row(ui, &format!("{role:?}"), |ui| {
                        let t = ui.theme();
                        ui.label(
                            egui::RichText::new("Grow 1,204 leaves")
                                .font(t.font(role))
                                .color(t.palette.text),
                        );
                    });
                }
            }
        }
    }
}

fn scrolled_rows(ui: &mut egui::Ui) {
    Scroll::vertical()
        .id_salt("rows")
        .max_height(78.0)
        .framed(true)
        .show(ui, |ui| {
            for i in 1..=14 {
                ui.label(format!("Row {i}"));
            }
        });
}
