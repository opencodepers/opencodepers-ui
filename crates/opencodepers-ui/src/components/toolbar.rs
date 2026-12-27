//! A quiet, grouped toolbar for frequent editor actions.
//!
//! Groups stay visually separate without adding decorative cards. Use subtle
//! buttons inside each group; reserve primary actions for the main task.
//!
//! Example:
//! Toolbar::new()
//!     .group(|ui| { ui.add(IconButton::new(Icon::Cursor, "Select")); })
//!     .separator()
//!     .group(|ui| { ui.add(IconButton::new(Icon::Grid, "Grid")); })
//!     .show(ui);

use crate::theme::ThemeExt;
use crate::tokens::radius;
use egui::{Align, Frame, Layout, Response, Ui};

type Group<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;

enum Item<'a> {
    Group(Group<'a>),
    Separator,
}

/// A horizontal strip of grouped editor commands.
#[must_use = "call show to display the toolbar"]
pub struct Toolbar<'a> {
    items: Vec<Item<'a>>,
    max_inline_groups: Option<usize>,
}

impl<'a> Toolbar<'a> {
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            max_inline_groups: None,
        }
    }

    /// Add one logical group of controls.
    pub fn group(mut self, add: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.items.push(Item::Group(Box::new(add)));
        self
    }

    /// Keep at most this many groups visible; place remaining groups in a
    /// More menu. The count is based on logical groups, not individual tools.
    pub fn overflow_after(mut self, visible_groups: usize) -> Self {
        self.max_inline_groups = Some(visible_groups.max(1));
        self
    }

    /// Separate the next group from the previous group.
    pub fn separator(mut self) -> Self {
        if !self.items.is_empty() && !matches!(self.items.last(), Some(Item::Separator)) {
            self.items.push(Item::Separator);
        }
        self
    }

    /// Draw the toolbar. Group closures use the active theme and density.
    pub fn show(self, ui: &mut Ui) -> Response {
        let theme = ui.theme();
        let (p, m) = (theme.palette, theme.metrics);
        let max_groups = self.max_inline_groups.unwrap_or(usize::MAX);
        let mut groups_seen = 0usize;
        let mut inline_items = Vec::new();
        let mut overflow_groups = Vec::new();

        for item in self.items {
            match item {
                Item::Group(add) => {
                    groups_seen += 1;
                    if groups_seen <= max_groups {
                        inline_items.push(Item::Group(add));
                    } else {
                        overflow_groups.push(add);
                    }
                }
                Item::Separator if groups_seen < max_groups => {
                    inline_items.push(Item::Separator);
                }
                Item::Separator => {}
            }
        }

        Frame::new()
            .fill(p.surface)
            .stroke(egui::Stroke::new(1.0, p.border))
            .corner_radius(radius::CONTROL)
            .inner_margin(egui::Margin::symmetric(m.pad.min(8.0) as i8, 3))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = m.gap;
                    for item in inline_items {
                        match item {
                            Item::Group(add) => {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = m.gap;
                                    add(ui);
                                });
                            }
                            Item::Separator => {
                                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                    ui.separator();
                                });
                            }
                        }
                    }
                    if !overflow_groups.is_empty() {
                        ui.menu_button("More", |ui| {
                            ui.set_min_width(180.0);
                            for (index, add) in overflow_groups.into_iter().enumerate() {
                                if index > 0 {
                                    ui.separator();
                                }
                                ui.horizontal(|ui| add(ui));
                            }
                        })
                        .response
                        .on_hover_text("More tools");
                    }
                })
                .response
            })
            .inner
    }
}

impl Default for Toolbar<'_> {
    fn default() -> Self {
        Self::new()
    }
}
