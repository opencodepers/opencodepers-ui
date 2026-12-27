//! Anchored property popovers for compact secondary controls.
//!
//! Unlike a modal, a popover stays attached to the control that opened it and
//! closes when the user clicks elsewhere.
//!
//! Example:
//! let trigger = ui.add(IconButton::new(Icon::Sliders, "Quick settings"));
//! Popover::new(&trigger)
//!     .title("Viewport options")
//!     .width(260.0)
//!     .show(ui, |ui| {
//!         ui.add(Toggle::new(&mut overlays).label("Overlays"));
//!     });

use crate::fonts;
use crate::theme::ThemeExt;
use crate::tokens::radius;
use egui::{Popup, PopupCloseBehavior, Response, Ui};

/// A small floating panel anchored to a button or other response.
#[must_use = "call show to display the popover"]
pub struct Popover<'a> {
    anchor: &'a Response,
    title: Option<&'a str>,
    width: Option<f32>,
    gap: f32,
}

impl<'a> Popover<'a> {
    pub fn new(anchor: &'a Response) -> Self {
        Self {
            anchor,
            title: None,
            width: None,
            gap: 4.0,
        }
    }

    pub fn title(mut self, title: &'a str) -> Self {
        self.title = Some(title);
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(160.0));
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap.max(0.0);
        self
    }

    /// Show the anchored panel while open. Returns the closure value when visible.
    pub fn show<R>(self, add: impl FnOnce(&mut Ui) -> R) -> Option<R> {
        let theme = self.anchor.ctx.theme();
        let (palette, metrics) = (theme.palette, theme.metrics);
        let frame = egui::Frame::new()
            .fill(palette.overlay)
            .stroke(egui::Stroke::new(1.0, palette.border_strong))
            .corner_radius(radius::OVERLAY)
            .inner_margin(egui::Margin::same(10));

        Popup::from_toggle_button_response(self.anchor)
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .gap(self.gap)
            .width(self.width.unwrap_or(240.0))
            .frame(frame)
            .show(|ui| {
                ui.spacing_mut().item_spacing.y = metrics.gap;
                if let Some(title) = self.title {
                    ui.label(
                        egui::RichText::new(title)
                            .font(fonts::semibold(metrics.font))
                            .color(palette.text),
                    );
                    ui.separator();
                }
                add(ui)
            })
            .map(|response| response.inner)
    }
}
