//! Nested split and tabbed editor workspace layout.
//!
//! DockNode stores the workspace tree. The application owns panel content and
//! should persist the tree alongside the project or workspace preferences.
//! Use the EditorTabBar inside each stack to switch, close and reorder panels.
//!
//! Example:
//! let mut layout = DockNode::split(
//!     DockAxis::Horizontal,
//!     0.22,
//!     DockNode::stack(vec![EditorTab::new("outliner", "Outliner")]),
//!     DockNode::split(
//!         DockAxis::Vertical,
//!         0.72,
//!         DockNode::stack(vec![EditorTab::new("viewport", "Viewport")]),
//!         DockNode::stack(vec![EditorTab::new("timeline", "Timeline")]),
//!     ),
//! );
//! let result = DockSpace::new(&mut layout).show(ui, |panel, ui| {
//!     match panel {
//!         "outliner" => show_outliner(ui),
//!         "viewport" => show_viewport(ui),
//!         "timeline" => show_timeline(ui),
//!         _ => {}
//!     }
//! });

use crate::theme::ThemeExt;
use crate::tokens::radius;
use crate::{EditorTab, EditorTabBar, Splitter, SplitterResponse};
use egui::{Align, Layout, Response, Sense, Stroke, StrokeKind, Ui, UiBuilder, vec2};
use std::cell::RefCell;

/// Direction of a split between two dock regions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DockAxis {
    /// Side-by-side regions; the first region is on the left.
    #[default]
    Horizontal,
    /// Stacked regions; the first region is above the second.
    Vertical,
}

/// A tabbed editor region.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DockStack {
    pub tabs: Vec<EditorTab>,
    pub active: Option<String>,
}

impl DockStack {
    pub fn new(tabs: Vec<EditorTab>) -> Self {
        let active = tabs.first().map(|tab| tab.key.clone());
        Self { tabs, active }
    }

    pub fn active(mut self, key: impl Into<String>) -> Self {
        self.active = Some(key.into());
        self
    }
}

/// One leaf or split in a persisted dock workspace.
#[derive(Clone, Debug, PartialEq)]
pub enum DockNode {
    Stack(DockStack),
    Split {
        axis: DockAxis,
        ratio: f32,
        first: Box<DockNode>,
        second: Box<DockNode>,
    },
}

impl DockNode {
    pub fn stack(tabs: Vec<EditorTab>) -> Self {
        Self::Stack(DockStack::new(tabs))
    }

    pub fn split(
        axis: DockAxis,
        ratio: f32,
        first: DockNode,
        second: DockNode,
    ) -> Self {
        Self::Split {
            axis,
            ratio: ratio.clamp(0.1, 0.9),
            first: Box::new(first),
            second: Box::new(second),
        }
    }
}

/// Events collected from every stack and split in one workspace.
pub struct DockSpaceResponse {
    pub response: Response,
    pub active_panels: Vec<String>,
    pub closed_panels: Vec<String>,
    pub add_clicked: bool,
    pub reordered: bool,
}

#[derive(Default)]
struct DockEvents {
    response: Option<Response>,
    active_panels: Vec<String>,
    closed_panels: Vec<String>,
    add_clicked: bool,
    reordered: bool,
}

impl DockEvents {
    fn merge(&mut self, mut other: Self) {
        if let Some(response) = other.response.take() {
            self.response = Some(match self.response.take() {
                Some(current) => current.union(response),
                None => response,
            });
        }
        self.active_panels.append(&mut other.active_panels);
        self.closed_panels.append(&mut other.closed_panels);
        self.add_clicked |= other.add_clicked;
        self.reordered |= other.reordered;
    }

    fn add_response(&mut self, response: Response) {
        self.response = Some(match self.response.take() {
            Some(current) => current.union(response),
            None => response,
        });
    }
}

/// Renders a saved nested workspace tree. Panel drawing remains app-owned.
pub struct DockSpace<'a> {
    layout: &'a mut DockNode,
    height: f32,
    min_panel_size: f32,
}

impl<'a> DockSpace<'a> {
    pub fn new(layout: &'a mut DockNode) -> Self {
        Self {
            layout,
            height: 520.0,
            min_panel_size: 112.0,
        }
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(180.0);
        self
    }

    pub fn min_panel_size(mut self, size: f32) -> Self {
        self.min_panel_size = size.max(64.0);
        self
    }

    pub fn show(
        self,
        ui: &mut Ui,
        draw_panel: impl FnMut(&str, &mut Ui),
    ) -> DockSpaceResponse {
        let width = ui.available_width().max(1.0);
        let (rect, background) =
            ui.allocate_exact_size(vec2(width, self.height), Sense::hover());
        let mut child = ui.new_child(
            UiBuilder::new()
                .max_rect(rect)
                .layout(Layout::top_down(Align::Min)),
        );
        let draw_panel = RefCell::new(draw_panel);
        let mut events = render_node(self.layout, &mut child, &draw_panel, self.min_panel_size);
        events.add_response(background);
        DockSpaceResponse {
            response: events.response.unwrap_or(background),
            active_panels: events.active_panels,
            closed_panels: events.closed_panels,
            add_clicked: events.add_clicked,
            reordered: events.reordered,
        }
    }
}

fn render_node(
    node: &mut DockNode,
    ui: &mut Ui,
    draw_panel: &RefCell<impl FnMut(&str, &mut Ui)>,
    min_panel_size: f32,
) -> DockEvents {
    match node {
        DockNode::Stack(stack) => render_stack(stack, ui, draw_panel),
        DockNode::Split {
            axis,
            ratio,
            first,
            second,
        } => {
            let total = match axis {
                DockAxis::Horizontal => ui.available_width(),
                DockAxis::Vertical => ui.available_height(),
            }
            .max(1.0);
            let min_first = min_panel_size;
            let max_first = (total - min_panel_size - 16.0).max(min_first);
            let mut size = (total * *ratio).clamp(min_first.min(max_first), max_first);
            let default_size = size;
            let split: SplitterResponse<DockEvents, DockEvents> = match axis {
                DockAxis::Horizontal => {
                    Splitter::horizontal(&mut size, min_first.min(max_first)..=max_first)
                        .default_size(default_size)
                        .label("Resize dock panels")
                        .show(
                            ui,
                            |ui| render_node(first, ui, draw_panel, min_panel_size),
                            |ui| render_node(second, ui, draw_panel, min_panel_size),
                        )
                }
                DockAxis::Vertical => {
                    Splitter::vertical(&mut size, min_first.min(max_first)..=max_first)
                        .default_size(default_size)
                        .label("Resize dock panels")
                        .show(
                            ui,
                            |ui| render_node(first, ui, draw_panel, min_panel_size),
                            |ui| render_node(second, ui, draw_panel, min_panel_size),
                        )
                }
            };
            *ratio = (size / total).clamp(0.1, 0.9);
            let mut events = split.first;
            events.merge(split.second);
            events.add_response(split.response);
            events
        }
    }
}

fn render_stack(
    stack: &mut DockStack,
    ui: &mut Ui,
    draw_panel: &RefCell<impl FnMut(&str, &mut Ui)>,
) -> DockEvents {
    let theme = ui.theme();
    let palette = theme.palette;
    let rect = ui.available_rect_before_wrap();
    ui.painter().rect(
        rect,
        radius::CONTROL,
        palette.surface,
        Stroke::new(1.0, palette.border),
        StrokeKind::Inside,
    );

    let tabs = EditorTabBar::new(&mut stack.tabs, &mut stack.active).show(ui);
    let mut events = DockEvents {
        response: Some(tabs.response),
        active_panels: tabs.active_key.iter().cloned().collect(),
        closed_panels: tabs.closed.into_iter().collect(),
        add_clicked: tabs.add_clicked,
        reordered: tabs.reordered,
    };

    ui.separator();
    let available = ui.available_size();
    let body = ui.allocate_ui_with_layout(available, Layout::top_down(Align::Min), |ui| {
        if let Some(active) = stack.active.as_deref() {
            let mut draw = draw_panel.borrow_mut();
            (*draw)(active, ui);
        } else {
            ui.centered_and_justified(|ui| {
                ui.label(
                    egui::RichText::new("No editor open")
                        .font(ui.theme().font(crate::TextRole::Detail))
                        .color(ui.theme().palette.text_muted),
                );
            });
        }
    });
    events.add_response(body.response);
    events
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_ratios_are_clamped_to_usable_bounds() {
        let node = DockNode::split(
            DockAxis::Horizontal,
            4.0,
            DockNode::stack(vec![EditorTab::new("left", "Left")]),
            DockNode::stack(vec![EditorTab::new("right", "Right")]),
        );
        match node {
            DockNode::Split { ratio, .. } => assert_eq!(ratio, 0.9),
            DockNode::Stack(_) => panic!("expected split node"),
        }
    }

    #[test]
    fn stack_defaults_to_its_first_tab() {
        let stack = DockStack::new(vec![
            EditorTab::new("viewport", "Viewport"),
            EditorTab::new("timeline", "Timeline"),
        ]);
        assert_eq!(stack.active.as_deref(), Some("viewport"));
    }
}
