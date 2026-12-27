//! Hierarchical outliner rows with selection, disclosure and optional visibility controls.
//!
//! Nodes are supplied in display order. Set `.parent("key")` to nest a node;
//! its parent must also exist in the slice. Keys must be unique within a tree.
//!
//! ```no_run
//! # fn f(ui: &mut egui::Ui) {
//! use opencodepers_ui::{Icon, TreeNode, TreeView};
//! let mut nodes = [
//!     TreeNode::new("oak", "English oak").icon(Icon::Leaf).expanded(true),
//!     TreeNode::new("trunk", "Trunk").icon(Icon::Cube).parent("oak"),
//!     TreeNode::new("canopy", "Canopy").icon(Icon::Leaf).parent("oak"),
//! ];
//! let mut selected = Some("oak".to_owned());
//! TreeView::new(&mut nodes, &mut selected).show(ui);
//! # }
//! ```

use crate::primitives::{focus_ring, hint, key, own_arrows, state_fill};
use crate::theme::ThemeExt;
use crate::tokens::radius;
use crate::{Icon, IconButton, fonts};
use egui::{
    Align2, Key, Rect, Response, Role, Sense, Ui, Widget, WidgetInfo, pos2, vec2,
};

/// One row in a tree. Nodes are kept in display order and reference their
/// parent by key, which makes it straightforward to build from app data.
pub struct TreeNode<'a> {
    key: &'a str,
    label: &'a str,
    parent: Option<&'a str>,
    icon: Option<Icon>,
    detail: Option<&'a str>,
    initially_expanded: bool,
    visible: Option<&'a mut bool>,
}

impl<'a> TreeNode<'a> {
    pub fn new(key: &'a str, label: &'a str) -> Self {
        Self {
            key,
            label,
            parent: None,
            icon: None,
            detail: None,
            initially_expanded: false,
            visible: None,
        }
    }

    pub fn parent(mut self, key: &'a str) -> Self {
        self.parent = Some(key);
        self
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn detail(mut self, detail: &'a str) -> Self {
        self.detail = Some(detail);
        self
    }

    /// Initial disclosure state. The user's later changes are remembered.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.initially_expanded = expanded;
        self
    }

    /// Add a visibility toggle at the right edge of this row.
    pub fn visibility(mut self, visible: &'a mut bool) -> Self {
        self.visible = Some(visible);
        self
    }
}

/// An outliner. Selection is returned as the selected node key; disclosure
/// state is stored by egui per tree and survives rebuilds of the node slice.
pub struct TreeView<'nodes, 'data> {
    nodes: &'nodes mut [TreeNode<'data>],
    selected: &'nodes mut Option<String>,
}

impl<'nodes, 'data> TreeView<'nodes, 'data> {
    pub fn new(
        nodes: &'nodes mut [TreeNode<'data>],
        selected: &'nodes mut Option<String>,
    ) -> Self {
        Self { nodes, selected }
    }

    fn expanded(ui: &Ui, node: &TreeNode<'_>) -> bool {
        let id = ui.make_persistent_id(("ocp-tree-expanded", node.key));
        ui.data(|data| data.get_temp::<bool>(id))
            .unwrap_or(node.initially_expanded)
    }

    fn set_expanded(ui: &Ui, key: &str, expanded: bool) {
        let id = ui.make_persistent_id(("ocp-tree-expanded", key));
        ui.data_mut(|data| data.insert_temp(id, expanded));
    }

    fn depth(nodes: &[TreeNode<'_>], index: usize) -> usize {
        let mut parent = nodes[index].parent;
        let mut depth = 0;
        while let Some(key) = parent {
            let Some(parent_node) = nodes.iter().find(|node| node.key == key) else {
                break;
            };
            depth += 1;
            parent = parent_node.parent;
            if depth > nodes.len() {
                break;
            }
        }
        depth
    }

    fn is_visible(ui: &Ui, nodes: &[TreeNode<'_>], index: usize) -> bool {
        let mut parent = nodes[index].parent;
        let mut walked = 0;
        while let Some(key) = parent {
            let Some(parent_node) = nodes.iter().find(|node| node.key == key) else {
                return false;
            };
            if !Self::expanded(ui, parent_node) {
                return false;
            }
            parent = parent_node.parent;
            walked += 1;
            if walked > nodes.len() {
                return false;
            }
        }
        true
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let theme = ui.theme();
        let (p, m) = (theme.palette, theme.metrics);
        let before = self.selected.clone();
        let visible_rows: Vec<usize> = (0..self.nodes.len())
            .filter(|&index| Self::is_visible(ui, self.nodes, index))
            .collect();
        let mut last_response = None;
        let mut focus_target = None;

        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            for (position, &index) in visible_rows.iter().enumerate() {
                let node_key = self.nodes[index].key;
                let label = self.nodes[index].label;
                let icon = self.nodes[index].icon;
                let detail = self.nodes[index].detail;
                let parent = self.nodes[index].parent;
                let has_children = self.nodes.iter().any(|node| node.parent == Some(node_key));
                let expanded = Self::expanded(ui, &self.nodes[index]);
                let depth = Self::depth(self.nodes, index);
                let selected = self.selected.as_deref() == Some(node_key);

                let (rect, _) = ui.allocate_exact_size(
                    vec2(ui.available_width(), m.control),
                    Sense::hover(),
                );
                let row_id = ui.make_persistent_id(("ocp-tree-row", node_key));
                let response = ui.interact(rect, row_id, Sense::click());
                response.widget_info(|| {
                    WidgetInfo::selected(Role::ListBoxOption, ui.is_enabled(), selected, label)
                });
                hint(
                    ui,
                    &response,
                    "Click: select   Left/Right: collapse or expand",
                );
                own_arrows(ui, &response, false);

                let arrow_rect = Rect::from_min_size(
                    pos2(rect.left() + depth as f32 * (m.icon + 5.0), rect.top()),
                    vec2(m.control, m.control),
                );
                let arrow_id = row_id.with("disclosure");
                if has_children {
                    let arrow_response = ui.interact(arrow_rect, arrow_id, Sense::click());
                    let arrow = if expanded {
                        Icon::ChevronDown
                    } else {
                        Icon::ChevronRight
                    };
                    arrow.paint(
                        ui.painter(),
                        arrow_rect.center(),
                        m.icon - 1.0,
                        p.text_muted,
                    );
                    if arrow_response.clicked() {
                        Self::set_expanded(ui, node_key, !expanded);
                    }
                    if response.has_focus() {
                        if key(ui, Key::ArrowRight) && !expanded {
                            Self::set_expanded(ui, node_key, true);
                        } else if key(ui, Key::ArrowLeft) && expanded {
                            Self::set_expanded(ui, node_key, false);
                        }
                    }
                } else if response.has_focus() && key(ui, Key::ArrowLeft) {
                    if let Some(parent_key) = parent {
                        focus_target = Some(ui.make_persistent_id((
                            "ocp-tree-row",
                            parent_key,
                        )));
                    }
                }

                if response.clicked() {
                    *self.selected = Some(node_key.to_owned());
                }

                if ui.is_rect_visible(rect) {
                    let fill = if selected {
                        p.accent_soft
                    } else {
                        state_fill(
                            ui,
                            &response,
                            [
                                egui::Color32::TRANSPARENT,
                                p.control_hover,
                                p.control_active,
                            ],
                        )
                    };
                    ui.painter()
                        .rect_filled(rect.shrink2(vec2(1.0, 1.0)), radius::CONTROL, fill);
                    if selected {
                        ui.painter().rect_filled(
                            Rect::from_min_size(
                                pos2(rect.left(), rect.top() + 4.0),
                                vec2(2.0, rect.height() - 8.0),
                            ),
                            1,
                            p.accent_text,
                        );
                    }
                    // Repaint the disclosure above the row fill.
                    if has_children {
                        let arrow = if expanded {
                            Icon::ChevronDown
                        } else {
                            Icon::ChevronRight
                        };
                        arrow.paint(
                            ui.painter(),
                            arrow_rect.center(),
                            m.icon - 1.0,
                            p.text_muted,
                        );
                    }
                    let mut x = arrow_rect.right() + 2.0;
                    if let Some(icon) = icon {
                        let tint = if selected { p.accent_text } else { p.text_muted };
                        icon.paint(
                            ui.painter(),
                            pos2(x + m.icon / 2.0, rect.center().y),
                            m.icon - 1.0,
                            tint,
                        );
                        x += m.icon + m.gap.max(4.0);
                    }

                    let visibility_width = if self.nodes[index].visible.is_some() {
                        m.control
                    } else {
                        0.0
                    };
                    if let Some(detail) = detail {
                        ui.painter().text(
                            pos2(
                                rect.right() - m.pad - visibility_width,
                                rect.center().y,
                            ),
                            Align2::RIGHT_CENTER,
                            detail,
                            fonts::regular(m.font_small),
                            p.text_muted,
                        );
                    }
                    let text_end = rect.right()
                        - m.pad
                        - visibility_width
                        - if detail.is_some() { m.label_col.min(48.0) } else { 0.0 };
                    let text_rect = Rect::from_min_max(
                        pos2(x, rect.top()),
                        pos2(text_end.max(x), rect.bottom()),
                    );
                    let galley = ui.painter().layout_no_wrap(
                        label.to_owned(),
                        fonts::regular(m.font),
                        if ui.is_enabled() { p.text } else { p.text_faint },
                    );
                    ui.painter().with_clip_rect(text_rect).galley(
                        pos2(x, rect.center().y - galley.size().y / 2.0),
                        galley,
                        if ui.is_enabled() { p.text } else { p.text_faint },
                    );
                    focus_ring(ui, &response, rect.shrink(1.0));
                }

                if let Some(visible) = self.nodes[index].visible.as_deref_mut() {
                    let visibility_rect = Rect::from_min_max(
                        pos2(rect.right() - m.control, rect.top()),
                        rect.max,
                    );
                    let (visibility_icon, visibility_label) = if *visible {
                        (Icon::Eye, "Hide layer")
                    } else {
                        (Icon::Minus, "Show layer")
                    };
                    if ui
                        .put(
                            visibility_rect,
                            IconButton::new(visibility_icon, visibility_label),
                        )
                        .clicked()
                    {
                        *visible = !*visible;
                    }
                }

                if response.has_focus() {
                    if key(ui, Key::ArrowDown) && !visible_rows.is_empty() {
                        focus_target = Some(ui.make_persistent_id((
                            "ocp-tree-row",
                            self.nodes[visible_rows[(position + 1) % visible_rows.len()]].key,
                        )));
                    } else if key(ui, Key::ArrowUp) && !visible_rows.is_empty() {
                        let previous =
                            (position + visible_rows.len() - 1) % visible_rows.len();
                        focus_target = Some(ui.make_persistent_id((
                            "ocp-tree-row",
                            self.nodes[visible_rows[previous]].key,
                        )));
                    }
                }
                last_response = Some(response);
            }
        });

        if let Some(target) = focus_target {
            ui.memory_mut(|memory| memory.request_focus(target));
        }
        let mut response = last_response.unwrap_or_else(|| {
            ui.allocate_response(vec2(0.0, 0.0), Sense::hover())
        });
        if *self.selected != before {
            response.mark_changed();
        }
        response
    }
}

impl Widget for TreeView<'_, '_> {
    fn ui(self, ui: &mut Ui) -> Response {
        self.show(ui)
    }
}
