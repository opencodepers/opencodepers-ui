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
}

impl<'a> Toolbar<'a> {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    /// Add one logical group of controls.
    pub fn group(mut self, add: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.items.push(Item::Group(Box::new(add)));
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
        Frame::new()
            .fill(p.surface)
            .stroke(egui::Stroke::new(1.0, p.border))
            .corner_radius(radius::CONTROL)
            .inner_margin(egui::Margin::symmetric(m.pad.min(8.0) as i8, 3))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = m.gap;
                    for item in self.items {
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
