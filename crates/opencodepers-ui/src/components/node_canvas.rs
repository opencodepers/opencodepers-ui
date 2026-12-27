//! Node-graph canvas primitives for procedural editors.
//!
//! The canvas owns interaction, navigation and graph connections. The app
//! owns node evaluation, node creation and command registration.
//!
//! Example:
//! let mut nodes = vec![
//!     GraphNode::new("mesh", "Mesh", [40.0, 80.0])
//!         .output(GraphPort::new("geometry", "Geometry").kind(GraphPortKind::Geometry)),
//!     GraphNode::new("transform", "Transform", [360.0, 80.0])
//!         .input(GraphPort::new("geometry", "Geometry").kind(GraphPortKind::Geometry))
//!         .output(GraphPort::new("geometry", "Geometry").kind(GraphPortKind::Geometry)),
//! ];
//! let mut connections = Vec::new();
//! let mut selected = None;
//! let mut pending = None;
//! let mut view = GraphCanvasView::default();
//! let out = NodeCanvas::new(
//!     &mut nodes, &mut connections, &mut selected, &mut pending, &mut view,
//! ).show(ui);

use crate::fonts;
use crate::primitives::{focus_ring, key};
use crate::theme::ThemeExt;
use crate::tokens::radius;
use egui::{
    Align2, Key, PointerButton, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, pos2, vec2,
};

/// Socket data types. Any can connect to every type.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GraphPortKind {
    #[default]
    Any,
    Geometry,
    Scalar,
    Vector,
    Color,
    Boolean,
    Field,
}

impl GraphPortKind {
    fn compatible(self, other: Self) -> bool {
        self == Self::Any || other == Self::Any || self == other
    }

    fn color(self, palette: &crate::tokens::Palette) -> egui::Color32 {
        match self {
            Self::Any | Self::Geometry => palette.text_muted,
            Self::Scalar => palette.accent_text,
            Self::Vector => palette.success_text,
            Self::Color => palette.warning_text,
            Self::Boolean => palette.danger_active,
            Self::Field => palette.text,
        }
    }
}

/// An input or output socket on a node.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphPort {
    pub key: String,
    pub label: String,
    pub kind: GraphPortKind,
}

impl GraphPort {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            kind: GraphPortKind::Any,
        }
    }

    pub fn kind(mut self, kind: GraphPortKind) -> Self {
        self.kind = kind;
        self
    }
}

/// One node in the canvas. Position is stored in graph/world coordinates.
#[derive(Clone, Debug, PartialEq)]
pub struct GraphNode {
    pub key: String,
    pub title: String,
    pub position: [f32; 2],
    pub inputs: Vec<GraphPort>,
    pub outputs: Vec<GraphPort>,
}

impl GraphNode {
    pub fn new(key: impl Into<String>, title: impl Into<String>, position: [f32; 2]) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            position,
            inputs: Vec::new(),
            outputs: Vec::new(),
        }
    }

    pub fn input(mut self, port: GraphPort) -> Self {
        self.inputs.push(port);
        self
    }

    pub fn output(mut self, port: GraphPort) -> Self {
        self.outputs.push(port);
        self
    }
}

/// Direction of a pending socket connection.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GraphPortDirection {
    Input,
    Output,
}

/// An endpoint selected while the user is making a connection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphEndpoint {
    pub node: String,
    pub port: String,
    pub direction: GraphPortDirection,
    pub kind: GraphPortKind,
}

/// A directed output-to-input wire between two nodes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphConnection {
    pub from_node: String,
    pub from_port: String,
    pub to_node: String,
    pub to_port: String,
}

impl GraphConnection {
    fn new(output: &GraphEndpoint, input: &GraphEndpoint) -> Self {
        Self {
            from_node: output.node.clone(),
            from_port: output.port.clone(),
            to_node: input.node.clone(),
            to_port: input.port.clone(),
        }
    }
}

/// User-owned pan and zoom state. Store this alongside the graph between frames.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GraphCanvasView {
    pub pan: [f32; 2],
    pub zoom: f32,
}

impl Default for GraphCanvasView {
    fn default() -> Self {
        Self {
            pan: [0.0, 0.0],
            zoom: 1.0,
        }
    }
}

/// Events produced by the node canvas.
pub struct NodeCanvasResponse {
    pub response: Response,
    pub selection_changed: bool,
    pub multi_selection_changed: bool,
    pub selected_nodes: Vec<String>,
    pub node_moved: bool,
    pub node_removed: Option<String>,
    pub nodes_removed: Vec<String>,
    pub connection_added: Option<GraphConnection>,
    pub connection_selected: Option<GraphConnection>,
    pub connection_removed: Option<GraphConnection>,
    pub connection_pending: bool,
    pub view_changed: bool,
}

/// A pan/zoom node editor canvas with movable nodes and typed sockets.
pub struct NodeCanvas<'a> {
    nodes: &'a mut Vec<GraphNode>,
    connections: &'a mut Vec<GraphConnection>,
    selected: &'a mut Option<String>,
    multi_selected: Option<&'a mut Vec<String>>,
    pending: &'a mut Option<GraphEndpoint>,
    view: &'a mut GraphCanvasView,
    height: f32,
    zoom_range: (f32, f32),
    grid_size: f32,
    minimap: bool,
}

impl<'a> NodeCanvas<'a> {
    pub fn new(
        nodes: &'a mut Vec<GraphNode>,
        connections: &'a mut Vec<GraphConnection>,
        selected: &'a mut Option<String>,
        pending: &'a mut Option<GraphEndpoint>,
        view: &'a mut GraphCanvasView,
    ) -> Self {
        Self {
            nodes,
            connections,
            selected,
            multi_selected: None,
            pending,
            view,
            height: 520.0,
            zoom_range: (0.35, 2.5),
            grid_size: 32.0,
            minimap: true,
        }
    }

    /// Enable Shift-click and marquee multi-selection with app-owned state.
    pub fn multi_selection(mut self, selected: &'a mut Vec<String>) -> Self {
        self.multi_selected = Some(selected);
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(160.0);
        self
    }

    pub fn zoom_range(mut self, min: f32, max: f32) -> Self {
        self.zoom_range = (min.max(0.1), max.max(min.max(0.1)));
        self
    }

    pub fn grid_size(mut self, size: f32) -> Self {
        self.grid_size = size.max(8.0);
        self
    }

    /// Show a clickable overview of the whole graph in the canvas corner.
    pub fn minimap(mut self, visible: bool) -> Self {
        self.minimap = visible;
        self
    }

    pub fn show(mut self, ui: &mut Ui) -> NodeCanvasResponse {
        let before_selected = (*self.selected).clone();
        let before_multi_selected = self.multi_selected.as_deref().cloned();
        let before_view = *self.view;
        let theme = ui.theme();
        let (palette, metrics) = (theme.palette, theme.metrics);
        let width = ui.available_width().max(220.0);
        let (canvas_rect, canvas_response) =
            ui.allocate_exact_size(vec2(width, self.height), Sense::click_and_drag());
        canvas_response.widget_info(|| {
            egui::WidgetInfo::labeled(Role::Group, ui.is_enabled(), "Node graph canvas")
        });
        ui.painter().rect(
            canvas_rect,
            radius::CONTROL,
            palette.canvas,
            Stroke::new(1.0, palette.border),
            StrokeKind::Inside,
        );

        // Middle-drag pans. The wheel zooms around the pointer so the graph
        // point beneath the cursor stays stationary.
        let pointer_inside = ui
            .ctx()
            .pointer_hover_pos()
            .is_some_and(|pointer| canvas_rect.contains(pointer));
        if pointer_inside && ui.input(|input| input.pointer.middle_down()) {
            let delta = ui.input(|input| input.pointer.delta());
            self.view.pan[0] += delta.x;
            self.view.pan[1] += delta.y;
        }
        if pointer_inside {
            let scroll = ui.input(|input| input.smooth_scroll_delta.y);
            if scroll.abs() > f32::EPSILON {
                if let Some(pointer) = ui.ctx().pointer_hover_pos() {
                    let world = [
                        (pointer.x - canvas_rect.left() - self.view.pan[0]) / self.view.zoom,
                        (pointer.y - canvas_rect.top() - self.view.pan[1]) / self.view.zoom,
                    ];
                    let factor = (scroll * 0.0015).exp();
                    self.view.zoom =
                        (self.view.zoom * factor).clamp(self.zoom_range.0, self.zoom_range.1);
                    self.view.pan[0] = pointer.x - canvas_rect.left() - world[0] * self.view.zoom;
                    self.view.pan[1] = pointer.y - canvas_rect.top() - world[1] * self.view.zoom;
                }
            }
        }

        if self.pending.is_some() && key(ui, Key::Escape) {
            *self.pending = None;
        }
        let zoom = self.view.zoom.clamp(self.zoom_range.0, self.zoom_range.1);
        self.view.zoom = zoom;
        let grid = (self.grid_size * zoom).max(6.0);
        let origin = pos2(
            canvas_rect.left() + self.view.pan[0],
            canvas_rect.top() + self.view.pan[1],
        );
        let first_x = canvas_rect.left() + (origin.x - canvas_rect.left()).rem_euclid(grid);
        let first_y = canvas_rect.top() + (origin.y - canvas_rect.top()).rem_euclid(grid);
        let mut x = first_x;
        while x < canvas_rect.right() {
            ui.painter().vline(
                x,
                canvas_rect.y_range(),
                Stroke::new(1.0, palette.border.gamma_multiply(0.5)),
            );
            x += grid;
        }
        let mut y = first_y;
        while y < canvas_rect.bottom() {
            ui.painter().hline(
                canvas_rect.x_range(),
                y,
                Stroke::new(1.0, palette.border.gamma_multiply(0.5)),
            );
            y += grid;
        }

        let world_to_screen = |position: [f32; 2], pan: [f32; 2]| {
            pos2(
                canvas_rect.left() + pan[0] + position[0] * zoom,
                canvas_rect.top() + pan[1] + position[1] * zoom,
            )
        };
        let node_height = |node: &GraphNode| {
            let rows = node.inputs.len().max(node.outputs.len());
            (42.0 + rows as f32 * 24.0 + 10.0) * zoom
        };
        let node_width = 212.0 * zoom;
        let port_y = |node_rect: Rect, index: usize| {
            node_rect.top() + 42.0 * zoom + (index as f32 + 0.5) * 24.0 * zoom
        };
        let socket_position =
            |node: &GraphNode, direction: GraphPortDirection, key: &str, pan: [f32; 2]| {
                let rect = Rect::from_min_size(
                    world_to_screen(node.position, pan),
                    vec2(node_width, node_height(node)),
                );
                let ports = match direction {
                    GraphPortDirection::Input => &node.inputs,
                    GraphPortDirection::Output => &node.outputs,
                };
                let index = ports.iter().position(|port| port.key == key)?;
                Some(pos2(
                    if direction == GraphPortDirection::Input {
                        rect.left()
                    } else {
                        rect.right()
                    },
                    port_y(rect, index),
                ))
            };

        let selected_wire_id = canvas_response.id.with("selected-wire");
        let mut selected_wire = ui.data(|data| data.get_temp::<GraphConnection>(selected_wire_id));
        let mut wire_clicked = false;
        let mut connection_removed = None;

        // Draw wires before nodes so nodes and sockets sit above their ends.
        for connection in self.connections.iter() {
            let from = self
                .nodes
                .iter()
                .find(|node| node.key == connection.from_node);
            let to = self
                .nodes
                .iter()
                .find(|node| node.key == connection.to_node);
            let (Some(from), Some(to)) = (from, to) else {
                continue;
            };
            let Some(start) = socket_position(
                from,
                GraphPortDirection::Output,
                &connection.from_port,
                self.view.pan,
            ) else {
                continue;
            };
            let Some(end) = socket_position(
                to,
                GraphPortDirection::Input,
                &connection.to_port,
                self.view.pan,
            ) else {
                continue;
            };
            let dx = ((end.x - start.x).abs() * 0.5).max(36.0 * zoom);
            let color = from
                .outputs
                .iter()
                .find(|port| port.key == connection.from_port)
                .map_or(palette.text_muted, |port| port.kind.color(&palette));
            let mut points = Vec::with_capacity(17);
            for step in 0..=16 {
                let t = step as f32 / 16.0;
                let one = 1.0 - t;
                let position = pos2(
                    one.powi(3) * start.x
                        + 3.0 * one.powi(2) * t * (start.x + dx)
                        + 3.0 * one * t.powi(2) * (end.x - dx)
                        + t.powi(3) * end.x,
                    one.powi(3) * start.y
                        + 3.0 * one.powi(2) * t * start.y
                        + 3.0 * one * t.powi(2) * end.y
                        + t.powi(3) * end.y,
                );
                points.push(position);
            }
            for (segment_index, segment) in points.windows(2).enumerate() {
                let hit_rect = Rect::from_two_pos(segment[0], segment[1]).expand(6.0);
                let wire_response = ui.interact(
                    hit_rect,
                    canvas_response.id.with((
                        "wire",
                        connection.from_node.as_str(),
                        connection.from_port.as_str(),
                        connection.to_node.as_str(),
                        connection.to_port.as_str(),
                        segment_index,
                    )),
                    Sense::click(),
                );
                wire_response.widget_info(|| {
                    egui::WidgetInfo::labeled(
                        Role::Button,
                        ui.is_enabled(),
                        format!(
                            "Connection {}.{}.{} to {}.{}",
                            connection.from_node,
                            connection.from_port,
                            connection.to_node,
                            connection.to_port,
                            segment_index
                        ),
                    )
                });
                if wire_response.clicked() {
                    selected_wire = Some(connection.clone());
                    wire_clicked = true;
                    ui.data_mut(|data| data.insert_temp(selected_wire_id, connection.clone()));
                    ui.memory_mut(|memory| memory.request_focus(wire_response.id));
                }
                if wire_response.has_focus() && key(ui, Key::Delete) {
                    connection_removed = Some(connection.clone());
                }
            }
            let is_selected = selected_wire.as_ref() == Some(connection);
            ui.painter().add(egui::Shape::line(
                points,
                Stroke::new(
                    if is_selected { 3.0 } else { 2.0 },
                    if is_selected {
                        palette.accent_text
                    } else {
                        color
                    },
                ),
            ));
        }

        let mut node_moved = false;
        let mut node_clicked = false;
        let mut node_focused = false;
        let mut node_removed = None;
        let mut nodes_removed = Vec::new();
        let mut connection_added = None;
        for node in self.nodes.iter_mut() {
            let position = world_to_screen(node.position, self.view.pan);
            let rect = Rect::from_min_size(position, vec2(node_width, node_height(node)));
            let node_response = ui.interact(
                rect,
                canvas_response.id.with(("node", node.key.as_str())),
                Sense::click_and_drag(),
            );
            if node_response.clicked() {
                node_clicked = true;
                ui.memory_mut(|memory| memory.request_focus(node_response.id));
                if let Some(selected_nodes) = self.multi_selected.as_deref_mut() {
                    let shift = ui.input(|input| input.modifiers.shift);
                    if shift {
                        if let Some(index) = selected_nodes
                            .iter()
                            .position(|selected| selected == &node.key)
                        {
                            selected_nodes.remove(index);
                        } else {
                            selected_nodes.push(node.key.clone());
                        }
                    } else {
                        selected_nodes.clear();
                        selected_nodes.push(node.key.clone());
                    }
                    *self.selected = if selected_nodes.contains(&node.key) {
                        Some(node.key.clone())
                    } else {
                        selected_nodes.last().cloned()
                    };
                } else {
                    *self.selected = Some(node.key.clone());
                }
            }
            if node_response.dragged_by(PointerButton::Primary) {
                let delta = ui.input(|input| input.pointer.delta()) / zoom;
                node.position[0] += delta.x;
                node.position[1] += delta.y;
                node_moved |= delta.length_sq() > 0.0;
            }
            if node_response.has_focus() {
                node_focused = true;
                if key(ui, Key::Delete) {
                    node_removed = Some(node.key.clone());
                    break;
                }
            }

            let selected = self.selected.as_deref() == Some(node.key.as_str())
                || self
                    .multi_selected
                    .as_deref()
                    .is_some_and(|selected_nodes| selected_nodes.contains(&node.key));
            ui.painter().rect(
                rect,
                radius::CONTROL,
                palette.surface,
                Stroke::new(
                    if selected { 1.5 } else { 1.0 },
                    if selected {
                        palette.accent_text
                    } else {
                        palette.border
                    },
                ),
                StrokeKind::Inside,
            );
            let title_rect =
                Rect::from_min_max(rect.min, pos2(rect.right(), rect.top() + 42.0 * zoom));
            ui.painter().rect_filled(
                title_rect,
                radius::CONTROL,
                if selected {
                    palette.control_hover
                } else {
                    palette.control
                },
            );
            ui.painter().text(
                pos2(title_rect.left() + 10.0 * zoom, title_rect.center().y),
                Align2::LEFT_CENTER,
                &node.title,
                fonts::semibold(metrics.font_small * zoom),
                palette.text,
            );

            for (direction, ports) in [
                (GraphPortDirection::Input, &node.inputs),
                (GraphPortDirection::Output, &node.outputs),
            ] {
                for (index, port) in ports.iter().enumerate() {
                    let socket = pos2(
                        if direction == GraphPortDirection::Input {
                            rect.left()
                        } else {
                            rect.right()
                        },
                        port_y(rect, index),
                    );
                    let socket_rect = Rect::from_center_size(socket, vec2(15.0, 15.0) * zoom);
                    let port_response = ui.interact(
                        socket_rect,
                        canvas_response.id.with((
                            "socket",
                            node.key.as_str(),
                            port.key.as_str(),
                            direction,
                        )),
                        Sense::click(),
                    );
                    port_response.widget_info(|| {
                        egui::WidgetInfo::labeled(
                            Role::Button,
                            ui.is_enabled(),
                            format!("{} {}", direction.label(), port.label),
                        )
                    });
                    let port_color = port.kind.color(&palette);
                    ui.painter().circle(
                        socket,
                        5.0 * zoom,
                        palette.surface,
                        Stroke::new(1.8 * zoom, port_color),
                    );
                    let text_position = pos2(
                        if direction == GraphPortDirection::Input {
                            socket.x + 11.0 * zoom
                        } else {
                            socket.x - 11.0 * zoom
                        },
                        socket.y,
                    );
                    ui.painter().text(
                        text_position,
                        if direction == GraphPortDirection::Input {
                            Align2::LEFT_CENTER
                        } else {
                            Align2::RIGHT_CENTER
                        },
                        &port.label,
                        fonts::regular(metrics.font_small * zoom),
                        palette.text_muted,
                    );

                    if port_response.clicked() {
                        let clicked = GraphEndpoint {
                            node: node.key.clone(),
                            port: port.key.clone(),
                            direction,
                            kind: port.kind,
                        };
                        if let Some(existing) = self.pending.take() {
                            if existing.direction != clicked.direction
                                && existing.node != clicked.node
                                && existing.kind.compatible(clicked.kind)
                            {
                                let (output, input) =
                                    if existing.direction == GraphPortDirection::Output {
                                        (&existing, &clicked)
                                    } else {
                                        (&clicked, &existing)
                                    };
                                let connection = GraphConnection::new(output, input);
                                if !self.connections.contains(&connection) {
                                    self.connections.push(connection.clone());
                                    connection_added = Some(connection);
                                }
                            } else {
                                *self.pending = Some(clicked);
                            }
                        } else {
                            *self.pending = Some(clicked);
                        }
                    }
                }
            }
            focus_ring(ui, &node_response, rect.shrink(1.0));
        }

        if canvas_response.clicked() && !node_clicked && !wire_clicked {
            *self.selected = None;
            selected_wire = None;
            ui.data_mut(|data| data.remove::<GraphConnection>(selected_wire_id));
            *self.pending = None;
            if let Some(selected_nodes) = self.multi_selected.as_deref_mut() {
                selected_nodes.clear();
            }
            ui.memory_mut(|memory| memory.request_focus(canvas_response.id));
        }

        // Dragging the empty canvas with the primary button draws a marquee.
        // Nodes are tested in screen space, but their stored coordinates remain
        // in graph space, so selection follows pan and zoom.
        let marquee_id = canvas_response.id.with("marquee-start");
        if canvas_response.drag_started_by(PointerButton::Primary)
            && let Some(pointer) = canvas_response.interact_pointer_pos()
        {
            ui.data_mut(|data| data.insert_temp(marquee_id, pointer));
        }
        if canvas_response.dragged_by(PointerButton::Primary)
            && let (Some(start), Some(pointer)) = (
                ui.data(|data| data.get_temp::<egui::Pos2>(marquee_id)),
                canvas_response.interact_pointer_pos(),
            )
        {
            let marquee = Rect::from_two_pos(start, pointer);
            ui.painter()
                .rect_filled(marquee, 2.0, palette.accent_soft.gamma_multiply(0.45));
            ui.painter().rect_stroke(
                marquee,
                2.0,
                Stroke::new(1.0, palette.accent_text),
                StrokeKind::Inside,
            );
            let hits: Vec<String> = self
                .nodes
                .iter()
                .filter(|node| {
                    let node_rect = Rect::from_min_size(
                        world_to_screen(node.position, self.view.pan),
                        vec2(node_width, node_height(node)),
                    );
                    marquee.intersects(node_rect)
                })
                .map(|node| node.key.clone())
                .collect();
            if let Some(selected_nodes) = self.multi_selected.as_deref_mut() {
                *selected_nodes = hits;
                *self.selected = selected_nodes.last().cloned();
            } else {
                *self.selected = hits.last().cloned();
            }
        }
        if canvas_response.drag_stopped_by(PointerButton::Primary) {
            ui.data_mut(|data| data.remove::<egui::Pos2>(marquee_id));
        }

        if canvas_response.has_focus() || node_focused {
            if key(ui, Key::Home) {
                if self.nodes.is_empty() {
                    self.view.pan = [0.0, 0.0];
                    self.view.zoom = 1.0;
                } else {
                    let mut min_x = f32::INFINITY;
                    let mut min_y = f32::INFINITY;
                    let mut max_x = f32::NEG_INFINITY;
                    let mut max_y = f32::NEG_INFINITY;
                    for node in self.nodes.iter() {
                        min_x = min_x.min(node.position[0]);
                        min_y = min_y.min(node.position[1]);
                        max_x = max_x.max(node.position[0] + 212.0);
                        max_y = max_y.max(
                            node.position[1]
                                + 42.0
                                + node.inputs.len().max(node.outputs.len()) as f32 * 24.0
                                + 10.0,
                        );
                    }
                    let graph_width = (max_x - min_x).max(212.0) + 80.0;
                    let graph_height = (max_y - min_y).max(120.0) + 80.0;
                    self.view.zoom = (canvas_rect.width() / graph_width)
                        .min(canvas_rect.height() / graph_height)
                        .clamp(self.zoom_range.0, self.zoom_range.1);
                    self.view.pan = [
                        (canvas_rect.width() - graph_width * self.view.zoom) * 0.5
                            - (min_x - 40.0) * self.view.zoom,
                        (canvas_rect.height() - graph_height * self.view.zoom) * 0.5
                            - (min_y - 40.0) * self.view.zoom,
                    ];
                }
            } else if key(ui, Key::F)
                && let Some(selected) = self
                    .selected
                    .as_deref()
                    .and_then(|key| self.nodes.iter().find(|node| node.key == key))
            {
                let center = [
                    selected.position[0] + 106.0,
                    selected.position[1]
                        + 21.0
                        + selected.inputs.len().max(selected.outputs.len()) as f32 * 12.0,
                ];
                self.view.pan = [
                    canvas_rect.width() * 0.5 - center[0] * self.view.zoom,
                    canvas_rect.height() * 0.5 - center[1] * self.view.zoom,
                ];
            }
        }

        if let Some(removed_connection) = connection_removed.as_ref() {
            self.connections
                .retain(|connection| connection != removed_connection);
            ui.data_mut(|data| data.remove::<GraphConnection>(selected_wire_id));
            selected_wire = None;
        }

        if let Some(removed) = node_removed.as_deref() {
            nodes_removed = self
                .multi_selected
                .as_deref()
                .filter(|selected_nodes| selected_nodes.iter().any(|key| key == removed))
                .map_or_else(
                    || vec![removed.to_owned()],
                    |selected_nodes| selected_nodes.clone(),
                );
            self.nodes
                .retain(|node| !nodes_removed.iter().any(|key| key == &node.key));
            self.connections.retain(|connection| {
                !nodes_removed
                    .iter()
                    .any(|key| connection.from_node == *key || connection.to_node == *key)
            });
            *self.selected = None;
            if let Some(selected_nodes) = self.multi_selected.as_deref_mut() {
                selected_nodes.retain(|key| !nodes_removed.contains(key));
            }
            *self.pending = None;
        }

        if let Some(pending) = self.pending.as_ref() {
            if let Some(node) = self.nodes.iter().find(|node| node.key == pending.node) {
                if let Some(start) = socket_position(
                    node,
                    pending.direction,
                    pending.port.as_str(),
                    self.view.pan,
                ) {
                    if let Some(pointer) = ui.ctx().pointer_hover_pos() {
                        if canvas_rect.contains(pointer) {
                            ui.painter().line_segment(
                                [start, pointer],
                                Stroke::new(2.0, palette.accent_text),
                            );
                        }
                    }
                }
            }
        }

        if self.minimap && !self.nodes.is_empty() {
            let mini_width = 164.0_f32.min(canvas_rect.width() * 0.42);
            let mini_height = 104.0_f32.min(canvas_rect.height() * 0.34);
            let mini_rect = Rect::from_min_size(
                pos2(
                    canvas_rect.right() - mini_width - 12.0,
                    canvas_rect.bottom() - mini_height - 12.0,
                ),
                vec2(mini_width, mini_height),
            );
            let mut min_x = f32::INFINITY;
            let mut min_y = f32::INFINITY;
            let mut max_x = f32::NEG_INFINITY;
            let mut max_y = f32::NEG_INFINITY;
            for node in self.nodes.iter() {
                min_x = min_x.min(node.position[0]);
                min_y = min_y.min(node.position[1]);
                max_x = max_x.max(node.position[0] + 212.0);
                max_y = max_y.max(
                    node.position[1]
                        + 42.0
                        + node.inputs.len().max(node.outputs.len()) as f32 * 24.0
                        + 10.0,
                );
            }
            let padding = 8.0;
            let graph_width = (max_x - min_x).max(1.0);
            let graph_height = (max_y - min_y).max(1.0);
            let mini_scale = ((mini_rect.width() - padding * 2.0) / graph_width)
                .min((mini_rect.height() - padding * 2.0) / graph_height);
            let world_to_mini = |position: [f32; 2]| {
                pos2(
                    mini_rect.left() + padding + (position[0] - min_x) * mini_scale,
                    mini_rect.top() + padding + (position[1] - min_y) * mini_scale,
                )
            };
            ui.painter().rect(
                mini_rect,
                radius::CONTROL,
                palette.overlay,
                Stroke::new(1.0, palette.border_strong),
                StrokeKind::Inside,
            );
            for node in self.nodes.iter() {
                let node_rect = Rect::from_min_size(
                    world_to_mini(node.position),
                    vec2(
                        212.0 * mini_scale,
                        (42.0 + node.inputs.len().max(node.outputs.len()) as f32 * 24.0 + 10.0)
                            * mini_scale,
                    ),
                );
                let selected = self.selected.as_deref() == Some(node.key.as_str())
                    || self
                        .multi_selected
                        .as_deref()
                        .is_some_and(|keys| keys.contains(&node.key));
                ui.painter().rect_filled(
                    node_rect,
                    1.0,
                    if selected {
                        palette.accent_text
                    } else {
                        palette.text_faint
                    },
                );
            }
            let viewport = Rect::from_min_max(
                world_to_mini([-self.view.pan[0] / zoom, -self.view.pan[1] / zoom]),
                world_to_mini([
                    -self.view.pan[0] / zoom + canvas_rect.width() / zoom,
                    -self.view.pan[1] / zoom + canvas_rect.height() / zoom,
                ]),
            );
            ui.painter().rect_stroke(
                viewport.intersect(mini_rect.shrink(2.0)),
                1.0,
                Stroke::new(1.0, palette.accent_text),
                StrokeKind::Inside,
            );
            let minimap_response = ui.interact(
                mini_rect,
                canvas_response.id.with("graph-minimap"),
                Sense::click_and_drag(),
            );
            let minimap_response =
                minimap_response.on_hover_text("Click or drag to navigate the graph");
            if (minimap_response.clicked() || minimap_response.dragged())
                && let Some(pointer) = minimap_response.interact_pointer_pos()
            {
                let world = [
                    min_x + (pointer.x - mini_rect.left() - padding) / mini_scale,
                    min_y + (pointer.y - mini_rect.top() - padding) / mini_scale,
                ];
                self.view.pan = [
                    canvas_rect.width() * 0.5 - world[0] * zoom,
                    canvas_rect.height() * 0.5 - world[1] * zoom,
                ];
            }
        }

        focus_ring(ui, &canvas_response, canvas_rect.shrink(1.0));
        let selected_nodes = self.multi_selected.as_deref().map_or_else(
            || self.selected.iter().cloned().collect(),
            |selected| selected.clone(),
        );
        let selection_changed = *self.selected != before_selected;
        let multi_selection_changed =
            self.multi_selected.as_deref().cloned() != before_multi_selected;
        let view_changed = *self.view != before_view;
        NodeCanvasResponse {
            response: canvas_response,
            selection_changed,
            multi_selection_changed,
            selected_nodes,
            node_moved,
            node_removed: nodes_removed.first().cloned(),
            nodes_removed,
            connection_added,
            connection_selected: selected_wire,
            connection_removed,
            connection_pending: self.pending.is_some(),
            view_changed,
        }
    }
}

impl GraphPortDirection {
    fn label(self) -> &'static str {
        match self {
            Self::Input => "Input",
            Self::Output => "Output",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn port_types_only_connect_when_compatible() {
        assert!(GraphPortKind::Any.compatible(GraphPortKind::Geometry));
        assert!(GraphPortKind::Scalar.compatible(GraphPortKind::Scalar));
        assert!(!GraphPortKind::Scalar.compatible(GraphPortKind::Vector));
    }

    #[test]
    fn connections_are_directed_output_to_input() {
        let output = GraphEndpoint {
            node: "mesh".into(),
            port: "geometry".into(),
            direction: GraphPortDirection::Output,
            kind: GraphPortKind::Geometry,
        };
        let input = GraphEndpoint {
            node: "transform".into(),
            port: "geometry".into(),
            direction: GraphPortDirection::Input,
            kind: GraphPortKind::Geometry,
        };
        let wire = GraphConnection::new(&output, &input);
        assert_eq!(wire.from_node, "mesh");
        assert_eq!(wire.to_node, "transform");
    }
}
