//! A realistic creative-tool layout assembled only from library components.

use crate::tree::{self, Look, TreeParams};
use eframe::egui::{
    self, Align, Align2, Color32, Key, KeyboardShortcut, Layout, Modifiers, Panel, Sense, Stroke,
    pos2, vec2,
};
use opencodepers_ui::primitives::{self, Join, property_row};
use opencodepers_ui::tokens::mix;
use opencodepers_ui::*;
use opencodepers_ui::{TreeNode, TreeView};

struct Node {
    key: String,
    parent: Option<&'static str>,
    name: String,
    icon: Icon,
    visible: bool,
}

pub struct Workspace {
    tree: TreeParams,
    nodes: Vec<Node>,
    selected: usize,
    filter: String,
    tool: usize,
    inspector_tab: usize,
    species: usize,
    bark: usize,
    lod: usize,
    location: [f64; 3],
    rotation: [f64; 3],
    scale: [f64; 3],
    leaf_color: Color32,
    preset: String,
    path: String,
    grid: bool,
    wireframe: bool,
    playing: bool,
    frame: f64,
    pub status: String,
    committed: TreeParams,
    undo: Vec<TreeParams>,
    redo: Vec<TreeParams>,
}

impl Default for Workspace {
    fn default() -> Self {
        let node = |key: &str, parent: Option<&'static str>, name: &str, icon| Node {
            key: key.to_owned(),
            parent,
            name: name.into(),
            icon,
            visible: true,
        };
        Self {
            tree: TreeParams::default(),
            nodes: vec![
                node("oak", None, "English Oak", Icon::Leaf),
                node("trunk", Some("oak"), "Trunk", Icon::Cube),
                node("branches", Some("oak"), "Primary branches", Icon::Layers),
                node("twigs", Some("branches"), "Twigs", Icon::Layers),
                node("leaf-cards", Some("branches"), "Leaf cards", Icon::Leaf),
                node("ground-scatter", Some("oak"), "Ground scatter", Icon::Grid),
                node("wind-field", Some("oak"), "Wind field", Icon::Sliders),
            ],
            selected: 0,
            filter: String::new(),
            tool: 0,
            inspector_tab: 0,
            species: 0,
            bark: 1,
            lod: 0,
            location: [0.0, 0.0, 0.0],
            rotation: [0.0, 0.0, 0.0],
            scale: [1.0, 1.0, 1.0],
            leaf_color: Color32::from_rgb(0x6F, 0x94, 0x55),
            preset: "Autumn hedgerow".into(),
            path: "exports/oak_01".into(),
            grid: true,
            wireframe: false,
            playing: false,
            frame: 1.0,
            status: "Ready".into(),
            committed: TreeParams::default(),
            undo: Vec::new(),
            redo: Vec::new(),
        }
    }
}

const SPECIES: [&str; 8] = [
    "English Oak",
    "Silver Birch",
    "Scots Pine",
    "Weeping Willow",
    "Field Maple",
    "Common Ash",
    "Hornbeam",
    "Rowan",
];

impl Workspace {
    pub fn show(&mut self, ui: &mut egui::Ui) {
        let theme = ui.theme();
        let (p, m) = (theme.palette, theme.metrics);
        // Each area is its own rounded region with a dark gutter around it.
        let frame = |margin: i8| {
            egui::Frame::new()
                .fill(p.surface)
                .stroke(Stroke::new(1.0, p.border))
                .inner_margin(egui::Margin::same(margin))
                .outer_margin(egui::Margin::same(1))
                .corner_radius(2)
        };

        if ui.input_mut(|i| i.consume_shortcut(&KeyboardShortcut::new(Modifiers::COMMAND, Key::G)))
        {
            self.regrow();
        }
        // Tool shortcuts, ignored while a field is being typed into.
        if !ui.egui_wants_keyboard_input() {
            for (i, key) in [Key::V, Key::G, Key::R, Key::S].into_iter().enumerate() {
                if ui.input_mut(|input| input.consume_key(Modifiers::NONE, key)) {
                    self.tool = i;
                }
            }
        }
        let command_shift = Modifiers::COMMAND | Modifiers::SHIFT;
        if ui.input_mut(|i| i.consume_shortcut(&KeyboardShortcut::new(command_shift, Key::Z))) {
            self.redo();
        }
        if ui.input_mut(|i| i.consume_shortcut(&KeyboardShortcut::new(Modifiers::COMMAND, Key::Z)))
        {
            self.undo();
        }
        if self.playing {
            self.frame = (self.frame + f64::from(ui.input(|i| i.stable_dt)) * 24.0 - 1.0)
                .rem_euclid(240.0)
                + 1.0;
            ui.ctx().request_repaint();
        }

        Panel::top("workspace-toolbar")
            .show_separator_line(false)
            .frame(
                egui::Frame::new()
                    .fill(p.surface)
                    .inner_margin(egui::Margin::symmetric(8, 3)),
            )
            .show(ui, |ui| {
                Toolbar::new()
                    .group(|ui| {
                        ui.label(
                            egui::RichText::new("Forest generator")
                                .font(fonts::semibold(m.font))
                                .color(p.text),
                        );
                        ui.separator();
                        ui.label(
                            egui::RichText::new(format!(
                                "{} / {}",
                                self.preset, SPECIES[self.species]
                            ))
                            .font(fonts::regular(m.font_small))
                            .color(p.text_muted),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.add(Badge::new("Live preview").tone(BadgeTone::Success));
                            if ui
                                .add(IconButton::new(Icon::Grid, "Ground grid").selected(self.grid))
                                .clicked()
                            {
                                self.grid = !self.grid;
                            }
                            if ui
                                .add(
                                    IconButton::new(Icon::Cube, "Wireframe")
                                        .selected(self.wireframe),
                                )
                                .clicked()
                            {
                                self.wireframe = !self.wireframe;
                            }
                            ui.separator();
                            if ui
                                .add_enabled(self.can_redo(), IconButton::new(Icon::Redo, "Redo"))
                                .clicked()
                            {
                                self.redo();
                            }
                            if ui
                                .add_enabled(self.can_undo(), IconButton::new(Icon::Undo, "Undo"))
                                .clicked()
                            {
                                self.undo();
                            }
                            ui.separator();
                            if ui
                                .add(
                                    Button::primary("Grow tree")
                                        .icon(Icon::Play)
                                        .shortcut("Ctrl+G"),
                                )
                                .clicked()
                            {
                                self.regrow();
                            }
                        });
                    })
                    .show(ui);
            });

        Panel::bottom("timeline")
            .show_separator_line(false)
            .frame(frame(4))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (icon, label) = if self.playing {
                        (Icon::Pause, "Pause")
                    } else {
                        (Icon::Play, "Play")
                    };
                    if ui.add(IconButton::new(icon, label)).clicked() {
                        self.playing = !self.playing;
                    }
                    let mut f = self.frame.round();
                    if ui
                        .add(
                            NumberInput::new(&mut f)
                                .range(1.0..=240.0)
                                .label("Frame")
                                .width(m.label_col),
                        )
                        .changed()
                    {
                        self.frame = f;
                    }
                    ui.add(
                        Slider::new(&mut self.frame, 1.0..=240.0)
                            .label("Timeline")
                            .width(ui.available_width()),
                    );
                });
            });

        Panel::left("tools")
            .resizable(false)
            .exact_size(m.control + 8.0)
            .show_separator_line(false)
            .frame(frame(3))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                let tools = [
                    (Icon::Cursor, "Select", "V"),
                    (Icon::Move, "Move", "G"),
                    (Icon::Rotate, "Rotate", "R"),
                    (Icon::Scale, "Scale", "S"),
                ];
                for (i, (icon, label, key)) in tools.into_iter().enumerate() {
                    if ui
                        .add(
                            IconButton::new(icon, label)
                                .selected(self.tool == i)
                                .shortcut(key),
                        )
                        .clicked()
                    {
                        self.tool = i;
                    }
                }
            });

        let side = (m.label_col * 2.2).round();
        Panel::left("outliner")
            .default_size(side)
            .size_range(160.0..=360.0)
            .show_separator_line(false)
            .frame(frame(1))
            .show(ui, |ui| self.outliner(ui));
        let inspector = (m.label_col * 3.2).round();
        Panel::right("inspector")
            .default_size(inspector)
            .size_range(260.0..=480.0)
            .show_separator_line(false)
            .frame(frame(0))
            .show(ui, |ui| self.inspector(ui));
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(p.well)
                    .stroke(Stroke::new(1.0, p.border))
                    .outer_margin(egui::Margin::same(1)),
            )
            .show(ui, |ui| self.viewport(ui));
        self.record(ui);
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
    pub fn undo(&mut self) {
        if let Some(previous) = self.undo.pop() {
            self.redo.push(std::mem::replace(&mut self.tree, previous));
            self.committed = self.tree.clone();
            self.status = "Undo".into();
        }
    }
    pub fn redo(&mut self) {
        if let Some(next) = self.redo.pop() {
            self.undo.push(std::mem::replace(&mut self.tree, next));
            self.committed = self.tree.clone();
            self.status = "Redo".into();
        }
    }
    pub fn toggle_grid(&mut self) {
        self.grid = !self.grid;
    }
    pub fn toggle_wireframe(&mut self) {
        self.wireframe = !self.wireframe;
    }

    /// One drag is one undo step: record only once the pointer is released.
    fn record(&mut self, ui: &egui::Ui) {
        if self.tree != self.committed && !ui.input(|i| i.pointer.any_down()) {
            self.undo
                .push(std::mem::replace(&mut self.committed, self.tree.clone()));
            self.redo.clear();
        }
    }

    pub fn regrow(&mut self) {
        self.tree.seed = (self.tree.seed * 31.0 + 17.0) % 9973.0;
        self.status = format!("Grew seed {}", self.tree.seed);
    }

    fn matches_filter(nodes: &[Node], index: usize, query: &str) -> bool {
        if query.is_empty() || nodes[index].name.to_lowercase().contains(query) {
            return true;
        }
        nodes.iter().any(|candidate| {
            if !candidate.name.to_lowercase().contains(query) {
                return false;
            }
            let mut parent = candidate.parent;
            let mut depth = 0;
            while let Some(key) = parent {
                if key == nodes[index].key.as_str() {
                    return true;
                }
                parent = nodes
                    .iter()
                    .find(|node| node.key == key)
                    .and_then(|node| node.parent);
                depth += 1;
                if depth > nodes.len() {
                    break;
                }
            }
            false
        })
    }

    fn outliner(&mut self, ui: &mut egui::Ui) {
        let theme = ui.theme();
        let (p, m) = (theme.palette, theme.metrics);
        let mut add = false;
        SectionHeader::new("Outliner")
            .fixed()
            .actions(|ui| add = ui.add(IconButton::new(Icon::Plus, "Add layer")).clicked())
            .show(ui, |ui| {
                ui.add(TextInput::search(&mut self.filter).hint("Filter layers"));
                let query = self.filter.to_lowercase();
                let mut selected_key = self
                    .nodes
                    .get(self.selected)
                    .map(|node| node.key.to_owned());
                let tree_nodes: Vec<TreeNode<'_>> = self
                    .nodes
                    .iter()
                    .enumerate()
                    .filter(|(index, _)| Self::matches_filter(&self.nodes, *index, &query))
                    .map(|(index, node)| {
                        let item = TreeNode::new(&node.key, &node.name)
                            .icon(node.icon)
                            .detail(if index == 0 { "Species" } else { "Layer" });
                        if let Some(parent) = node.parent {
                            item.parent(parent)
                        } else {
                            item.expanded(true)
                        }
                    })
                    .collect();
                TreeView::new(&tree_nodes, &mut selected_key).show(ui);
                drop(tree_nodes);

                if let Some(key) = selected_key {
                    if let Some(index) = self.nodes.iter().position(|node| node.key == key) {
                        self.selected = index;
                    }
                }

                if let Some(node) = self.nodes.get_mut(self.selected) {
                    ui.add(Toggle::new(&mut node.visible).label("Visible").checkbox());
                    property_row(ui, "Name", |ui| ui.add(TextInput::editable(&mut node.name)));
                }
                ui.add_space(m.gap);
                ui.label(
                    egui::RichText::new(format!("{} scene items", self.nodes.len()))
                        .size(m.font_small)
                        .color(p.text_muted),
                );
            });
        if add {
            let next = self.nodes.len();
            let key = format!("layer-{next:02}");
            self.nodes.push(Node {
                key,
                parent: Some("oak"),
                name: format!("Layer {next}"),
                icon: Icon::Layers,
                visible: true,
            });
            self.selected = self.nodes.len() - 1;
        }
        SectionHeader::new("Preset")
            .default_open(true)
            .show(ui, |ui| {
                ui.add(TextInput::new(&mut self.preset).label("Preset name"));
                ui.horizontal(|ui| {
                    if ui.add(Button::new("Save").icon(Icon::Check)).clicked() {
                        self.status = format!("Saved “{}”", self.preset);
                    }
                    let can_delete = self.selected > 0 && self.selected < self.nodes.len();
                    if ui
                        .add_enabled(can_delete, Button::destructive("Delete").icon(Icon::Trash))
                        .tooltip_with(Tooltip::new("Delete layer").description(
                            "Removes the selected layer. The species root cannot be deleted.",
                        ))
                        .clicked()
                    {
                        self.status = format!("Deleted {}", self.nodes.remove(self.selected).name);
                        self.selected = 0;
                    }
                });
            });
    }

    fn inspector(&mut self, ui: &mut egui::Ui) {
        let theme = ui.theme();
        let (p, m) = (theme.palette, theme.metrics);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            // Blender's property tab column.
            egui::Frame::new()
                .fill(p.canvas)
                .inner_margin(egui::Margin::same(2))
                .show(ui, |ui| {
                    ui.set_min_height(ui.available_height());
                    let tabs = [
                        Tab::new("Shape").icon(Icon::Cube),
                        Tab::new("Foliage").icon(Icon::Leaf),
                        Tab::new("Transform").icon(Icon::Move),
                        Tab::new("Export").icon(Icon::Export),
                    ];
                    ui.add(Tabs::new(&mut self.inspector_tab, &tabs).vertical());
                });
            ui.vertical(|ui| {
                ui.add_space(3.0);
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = m.gap;
                        match self.inspector_tab {
                            0 => self.shape(ui),
                            1 => self.foliage(ui),
                            2 => self.transform(ui),
                            _ => self.export(ui),
                        }
                    });
            });
        });
    }

    fn transform(&mut self, ui: &mut egui::Ui) {
        let mut reset = false;
        SectionHeader::new("Transform")
            .actions(|ui| {
                reset = ui
                    .add(IconButton::new(Icon::Undo, "Reset transform"))
                    .clicked();
            })
            .show(ui, |ui| {
                ui.add(
                    VectorInput::new(&mut self.location)
                        .label("Location")
                        .unit("m")
                        .range(-10000.0..=10000.0)
                        .step(0.01)
                        .decimals(3)
                        .default_value([0.0, 0.0, 0.0]),
                );
                ui.add(
                    VectorInput::new(&mut self.rotation)
                        .label("Rotation")
                        .unit("°")
                        .range(-360.0..=360.0)
                        .step(1.0)
                        .decimals(1)
                        .default_value([0.0, 0.0, 0.0]),
                );
                ui.add(
                    VectorInput::new(&mut self.scale)
                        .label("Scale")
                        .range(0.001..=1000.0)
                        .step(0.01)
                        .decimals(3)
                        .default_value([1.0, 1.0, 1.0]),
                );
            });
        if reset {
            self.location = [0.0, 0.0, 0.0];
            self.rotation = [0.0, 0.0, 0.0];
            self.scale = [1.0, 1.0, 1.0];
        }
        SectionHeader::new("Transform options").show(ui, |ui| {
            ui.add(
                Toggle::new(&mut self.tree.wind)
                    .label("Inherit wind settings")
                    .checkbox(),
            );
            primitives::field_message(
                ui,
                "Transform values use direct numeric entry and drag scrubbing.",
                false,
            );
        });
    }

    fn shape(&mut self, ui: &mut egui::Ui) {
        let t = &mut self.tree;
        let d = TreeParams::default();
        let mut reset = false;
        SectionHeader::new("Species").show(ui, |ui| {
            ui.add(
                Dropdown::new("species", &mut self.species, &SPECIES)
                    .searchable()
                    .label("Species"),
            );
            ui.horizontal(|ui| {
                let w =
                    ui.available_width() - ui.theme().metrics.control - ui.spacing().item_spacing.x;
                ui.add(
                    NumberInput::new(&mut t.seed)
                        .inline("Seed")
                        .range(0.0..=9999.0)
                        .width(w),
                );
                if ui
                    .add(
                        IconButton::new(Icon::Shuffle, "New seed")
                            .variant(ButtonVariant::Secondary),
                    )
                    .clicked()
                {
                    t.seed = (t.seed * 31.0 + 17.0) % 9973.0;
                }
            });
        });
        SectionHeader::new("Trunk")
            .actions(|ui| reset = ui.add(IconButton::new(Icon::Undo, "Reset trunk")).clicked())
            .show(ui, |ui| {
                primitives::stack(ui, |ui| {
                    ui.add(
                        NumberInput::new(&mut t.height)
                            .inline("Height")
                            .range(1.0..=14.0)
                            .step(0.1)
                            .decimals(2)
                            .unit("m")
                            .default_value(d.height)
                            .join(Join::Top),
                    );
                    ui.add(
                        NumberInput::new(&mut t.radius)
                            .inline("Radius")
                            .range(0.05..=1.2)
                            .step(0.01)
                            .decimals(2)
                            .unit("m")
                            .default_value(d.radius)
                            .join(Join::Bottom),
                    );
                });
                property_row(ui, "Bark", |ui| {
                    ui.add(Dropdown::new(
                        "bark",
                        &mut self.bark,
                        &["Smooth", "Furrowed", "Peeling"],
                    ))
                });
            });
        if reset {
            (t.height, t.radius) = (d.height, d.radius);
        }
        SectionHeader::new("Branching").show(ui, |ui| {
            primitives::stack(ui, |ui| {
                ui.add(
                    Slider::new(&mut t.levels, 2.0..=7.0)
                        .inline("Levels")
                        .default_value(d.levels)
                        .join(Join::Top),
                );
                ui.add(
                    Slider::new(&mut t.children, 1.0..=3.0)
                        .inline("Children")
                        .default_value(d.children)
                        .join(Join::Middle),
                );
                ui.add(
                    Slider::new(&mut t.spread, 5.0..=80.0)
                        .inline("Spread")
                        .unit("\u{b0}")
                        .default_value(d.spread)
                        .join(Join::Middle),
                );
                ui.add(
                    Slider::new(&mut t.gravity, -0.4..=0.6)
                        .inline("Droop")
                        .step(0.01)
                        .decimals(2)
                        .default_value(d.gravity)
                        .join(Join::Bottom),
                );
            });
        });
        SectionHeader::new("Wind").show(ui, |ui| {
            ui.add(Toggle::new(&mut t.wind).label("Animate").checkbox());
            ui.add_enabled_ui(t.wind, |ui| {
                ui.add(
                    Slider::new(&mut t.wind_strength, 0.0..=1.0)
                        .inline("Strength")
                        .step(0.01)
                        .decimals(2)
                        .default_value(d.wind_strength),
                );
            });
        });
    }

    fn foliage(&mut self, ui: &mut egui::Ui) {
        let t = &mut self.tree;
        let d = TreeParams::default();
        SectionHeader::new("Leaves").show(ui, |ui| {
            ui.add(Toggle::new(&mut t.leaves).label("Show leaves").checkbox());
            ui.add_enabled_ui(t.leaves, |ui| {
                primitives::stack(ui, |ui| {
                    ui.add(
                        Slider::new(&mut t.leaf_size, 0.2..=2.5)
                            .inline("Size")
                            .step(0.05)
                            .decimals(2)
                            .default_value(d.leaf_size)
                            .join(Join::Top),
                    );
                    ui.add(
                        Slider::new(&mut t.leaf_density, 0.0..=1.0)
                            .inline("Density")
                            .step(0.01)
                            .decimals(2)
                            .default_value(d.leaf_density)
                            .join(Join::Bottom),
                    );
                });
            });
        });
        SectionHeader::new("Colour").show(ui, |ui| {
            ui.add(ColorInput::new(&mut self.leaf_color).label("Leaf colour"));
        });
        SectionHeader::new("Level of detail").show(ui, |ui| {
            property_row(ui, "Active LOD", |ui| {
                ui.add(Dropdown::new(
                    "lod",
                    &mut self.lod,
                    &["LOD0 (full)", "LOD1", "LOD2", "Billboard"],
                ))
            });
        });
    }

    fn export(&mut self, ui: &mut egui::Ui) {
        SectionHeader::new("Destination").show(ui, |ui| {
            let bad = self.path.trim().is_empty() || self.path.contains(' ');
            property_row(ui, "Path", |ui| {
                ui.add(TextInput::new(&mut self.path).error(bad))
            });
            if bad {
                primitives::field_message(ui, "Enter a path without spaces.", true);
            } else {
                primitives::field_message(ui, "Relative to the project folder.", false);
            }
            ui.add_enabled_ui(!bad, |ui| {
                if ui
                    .add(
                        Button::primary("Export mesh")
                            .icon(Icon::Export)
                            .full_width(),
                    )
                    .clicked()
                {
                    self.status = format!("Exported to {}", self.path);
                }
            });
        });
    }

    fn viewport(&mut self, ui: &mut egui::Ui) {
        let theme = ui.theme();
        let (p, m) = (theme.palette, theme.metrics);
        let rect = ui.available_rect_before_wrap();
        ui.allocate_rect(rect, Sense::hover());
        let painter = ui.painter_at(rect);
        if self.grid {
            let horizon = rect.bottom() - rect.height() * 0.22;
            let base = rect.bottom() - rect.height() * 0.08;
            let line = Stroke::new(1.0, mix(p.well, p.border_strong, 0.35));
            for k in -8..=8 {
                let k = k as f32;
                painter.line_segment(
                    [
                        pos2(rect.center().x + k * 26.0, horizon),
                        pos2(rect.center().x + k * 90.0, rect.bottom()),
                    ],
                    line,
                );
            }
            for t in [0.0, 0.14, 0.33, 0.6, 1.0] {
                painter.hline(rect.x_range(), egui::lerp(horizon..=rect.bottom(), t), line);
            }
            painter.hline(rect.x_range(), base, Stroke::new(1.0, p.border_strong));
        }
        let green = self.leaf_color;
        let look = Look {
            bark: mix(p.text_muted, Color32::from_rgb(0x7A, 0x5C, 0x46), 0.7),
            leaf: [
                mix(green, p.canvas, 0.25),
                green,
                mix(green, Color32::from_rgb(0xC9, 0xD9, 0x8B), 0.45),
            ],
            wireframe: self.wireframe,
        };
        let time = ui.input(|i| i.time) as f32 + self.frame as f32 / 24.0;
        let stats = if self.nodes.first().is_some_and(|n| n.visible) {
            tree::draw(&painter, rect, &self.tree, &look, time)
        } else {
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                "Species layer is hidden",
                fonts::regular(m.font),
                p.text_muted,
            );
            tree::Stats {
                branches: 0,
                leaves: 0,
            }
        };
        if self.tree.wind {
            ui.ctx().request_repaint();
        }
        let info = format!(
            "{}\n{} branches\n{} leaves\nseed {}",
            SPECIES[self.species], stats.branches, stats.leaves, self.tree.seed
        );
        let info_rect = egui::Rect::from_min_size(rect.min + vec2(10.0, 10.0), vec2(174.0, 68.0));
        painter.rect(
            info_rect,
            4,
            p.surface,
            Stroke::new(1.0, p.border),
            egui::StrokeKind::Inside,
        );
        painter.text(
            info_rect.min + vec2(8.0, 7.0),
            Align2::LEFT_TOP,
            info,
            fonts::mono(m.font_small),
            p.text_muted,
        );
    }
}
