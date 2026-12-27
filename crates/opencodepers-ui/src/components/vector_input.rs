//! Three-axis numeric input for transforms and other 3D values.
//!
//! Each axis uses the same drag-to-scrub, click-to-type and keyboard behaviour
//! as NumberInput. The component follows the active density.
//!
//! Example:
//! ui.add(VectorInput::new(&mut position).label("Location").unit("m").decimals(3));

use crate::primitives::property_row;
use crate::theme::ThemeExt;
use crate::NumberInput;
use egui::{Response, Ui, Widget, vec2};
use std::ops::RangeInclusive;

/// Compact X/Y/Z controls backed by NumberInput.
#[must_use = "add it with ui.add"]
pub struct VectorInput<'a> {
    value: &'a mut [f64; 3],
    label: Option<&'a str>,
    unit: &'a str,
    range: RangeInclusive<f64>,
    step: f64,
    decimals: usize,
    default: Option<[f64; 3]>,
    width: Option<f32>,
}

impl<'a> VectorInput<'a> {
    pub fn new(value: &'a mut [f64; 3]) -> Self {
        Self {
            value,
            label: None,
            unit: "",
            range: f64::MIN..=f64::MAX,
            step: 1.0,
            decimals: 2,
            default: None,
            width: None,
        }
    }

    pub fn label(mut self, label: &'a str) -> Self {
        self.label = Some(label);
        self
    }

    pub fn unit(mut self, unit: &'a str) -> Self {
        self.unit = unit;
        self
    }

    pub fn range(mut self, range: RangeInclusive<f64>) -> Self {
        self.range = range;
        self
    }

    pub fn step(mut self, step: f64) -> Self {
        self.step = step.max(f64::EPSILON);
        self
    }

    pub fn decimals(mut self, decimals: usize) -> Self {
        self.decimals = decimals.min(12);
        self
    }

    pub fn default_value(mut self, default: [f64; 3]) -> Self {
        self.default = Some(default);
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    fn fields(self, ui: &mut Ui) -> Response {
        let before = *self.value;
        let m = ui.theme().metrics;
        let width = self.width.unwrap_or(ui.available_width()).min(ui.available_width());
        let gap = ui.spacing().item_spacing.x;
        let field_width = ((width - gap * 2.0) / 3.0).max(m.control);
        let mut response = ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (index, axis) in ["X", "Y", "Z"].into_iter().enumerate() {
                let mut field = NumberInput::new(&mut self.value[index])
                    .inline(axis)
                    .width(field_width)
                    .unit(self.unit)
                    .range(self.range.clone())
                    .step(self.step)
                    .decimals(self.decimals);
                if let Some(default) = self.default {
                    field = field.default_value(default[index]);
                }
                ui.add(field);
            }
        }).response;
        if *self.value != before {
            response.mark_changed();
        }
        response
    }
}

impl Widget for VectorInput<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        if let Some(label) = self.label {
            let width = self.width;
            property_row(ui, label, |ui| {
                let mut input = self;
                input.width = width.or(Some(ui.available_width()));
                input.fields(ui)
            })
        } else {
            self.fields(ui)
        }
    }
}
