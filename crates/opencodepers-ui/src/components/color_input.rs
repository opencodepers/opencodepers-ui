//! Theme-aware colour field backed by egui's accessible RGBA colour editor.
//!
//! Useful for material, light, vertex and simulation colour properties.
//!
//! Example:
//! ui.add(ColorInput::new(&mut base_colour).label("Base colour"));

use crate::primitives::property_row;
use egui::{Color32, Response, Ui, Widget};

/// A colour swatch with an editable RGBA popup.
#[must_use = "add it with ui.add"]
pub struct ColorInput<'a> {
    color: &'a mut Color32,
    label: Option<&'a str>,
}

impl<'a> ColorInput<'a> {
    pub fn new(color: &'a mut Color32) -> Self {
        Self { color, label: None }
    }

    pub fn label(mut self, label: &'a str) -> Self {
        self.label = Some(label);
        self
    }
}

impl Widget for ColorInput<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let before = *self.color;
        let Self { color, label } = self;
        let mut response = if let Some(label) = label {
            property_row(ui, label, |ui| ui.color_edit_button_srgba(color))
        } else {
            ui.color_edit_button_srgba(color)
        };
        if *color != before {
            response.mark_changed();
        }
        response
    }
}
