//! Three-axis numeric input for transforms and other 3D values.
//!
//! Each axis uses the same drag-to-scrub, click-to-type and keyboard behaviour
//! as NumberInput. The component follows the active density.
//!
//! Example:
//! ui.add(VectorInput::new(&mut position).label("Location").unit("m").decimals(3));

use crate::NumberInput;
use crate::primitives::property_row;
use crate::theme::ThemeExt;
use egui::{Response, Ui, Widget};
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
    mixed: [bool; 3],
    name: Option<&'a str>,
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
            mixed: [false; 3],
            name: None,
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

    /// Mark individual axes as mixed across the current multi-selection.
    pub fn mixed_value(mut self, axes: [bool; 3]) -> Self {
        self.mixed = axes;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
}

struct VectorOptions<'a> {
    unit: &'a str,
    range: &'a RangeInclusive<f64>,
    step: f64,
    decimals: usize,
    default: Option<[f64; 3]>,
    mixed: [bool; 3],
    name: Option<&'a str>,
    width: Option<f32>,
}

fn add_fields(value: &mut [f64; 3], options: VectorOptions<'_>, ui: &mut Ui) -> Response {
    let VectorOptions {
        unit,
        range,
        step,
        decimals,
        default,
        mixed,
        name,
        width,
    } = options;
    let before = *value;
    let mut field_changed = false;
    let m = ui.theme().metrics;
    let width = width
        .unwrap_or(ui.available_width())
        .min(ui.available_width());
    let gap = ui.spacing().item_spacing.x;
    let field_width = ((width - gap * 2.0) / 3.0).max(m.control);
    let mut response = ui
        .horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (index, axis) in ["X", "Y", "Z"].into_iter().enumerate() {
                let accessible_label = name.map(|name| format!("{name} {axis}"));
                let mut field = NumberInput::new(&mut value[index])
                    .inline(axis)
                    .width(field_width)
                    .unit(unit)
                    .range(range.clone())
                    .step(step)
                    .decimals(decimals)
                    .mixed_value(mixed[index]);
                if let Some(label) = &accessible_label {
                    field = field.label(label);
                }
                if let Some(default) = default {
                    field = field.default_value(default[index]);
                }
                let field_response = ui.add(field);
                field_changed |= field_response.changed();
            }
        })
        .response;
    if *value != before || field_changed {
        response.mark_changed();
    }
    response
}

impl Widget for VectorInput<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let Self {
            value,
            label,
            unit,
            range,
            step,
            decimals,
            default,
            mixed,
            name: label,
            width,
        } = self;
        if let Some(label) = label {
            property_row(ui, label, |ui| {
                add_fields(
                    value,
                    VectorOptions {
                        unit,
                        range: &range,
                        step,
                        decimals,
                        default,
                        mixed,
                        name: label,
                        width,
                    },
                    ui,
                )
            })
        } else {
            add_fields(
                value,
                VectorOptions {
                    unit,
                    range: &range,
                    step,
                    decimals,
                    default,
                    mixed,
                    name: label,
                    width,
                },
                ui,
            )
        }
    }
}
