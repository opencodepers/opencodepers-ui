//! A restrained editor status strip with left and right information groups.
//!
//! Use it for contextual shortcut hints, selection summaries, playback state,
//! performance readouts and background task status.
//!
//! Example:
//! StatusBar::new()
//!     .left(|ui| { ui.label("Move tool  ·  G"); })
//!     .right(|ui| { ui.label("12,480 vertices"); })
//!     .show(ui);

use crate::theme::ThemeExt;
use egui::{Align, Frame, Layout, Response, Ui};

type Slot<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;

/// A full-width status row. Content is authored by the consuming app.
#[must_use = "call show to display the status bar"]
pub struct StatusBar<'a> {
    left: Option<Slot<'a>>,
    right: Option<Slot<'a>>,
}

impl<'a> StatusBar<'a> {
    pub fn new() -> Self {
        Self {
            left: None,
            right: None,
        }
    }

    pub fn left(mut self, add: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.left = Some(Box::new(add));
        self
    }

    pub fn right(mut self, add: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.right = Some(Box::new(add));
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let theme = ui.theme();
        let (p, m) = (theme.palette, theme.metrics);
        let Self { left, right } = self;
        Frame::new()
            .fill(p.surface)
            .stroke(egui::Stroke::new(1.0, p.border))
            .inner_margin(egui::Margin::symmetric(m.pad.min(10.0) as i8, 3))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = m.gap;
                    if let Some(add) = left {
                        add(ui);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if let Some(add) = right {
                            add(ui);
                        }
                    });
                })
                .response
            })
            .inner
    }
}

impl Default for StatusBar<'_> {
    fn default() -> Self {
        Self::new()
    }
}
