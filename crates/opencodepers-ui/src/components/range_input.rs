//! A dual-ended numeric range control for thresholds, bands and time windows.
//!
//! The endpoints can be typed or scrubbed individually, or dragged on the
//! shared track. The lower endpoint cannot cross the upper endpoint.
//!
//! Example:
//! ui.add(
//!     RangeInput::new(&mut min_density, &mut max_density, 0.0..=1.0)
//!         .label("Density")
//!         .step(0.01)
//!         .decimals(2),
//! );

use crate::NumberInput;
use crate::primitives::{focus_ring, key, own_arrows, property_row, step_scale};
use crate::theme::ThemeExt;
use crate::tokens::radius;
use egui::{Key, PointerButton, Response, Sense, Stroke, StrokeKind, Ui, Widget, pos2, vec2};
use std::ops::RangeInclusive;

/// A pair of ordered numeric values displayed as a dual-handle range.
#[must_use = "add it with ui.add"]
pub struct RangeInput<'a> {
    min: &'a mut f64,
    max: &'a mut f64,
    domain: RangeInclusive<f64>,
    label: Option<&'a str>,
    unit: &'a str,
    step: f64,
    decimals: usize,
    field_width: Option<f32>,
}

impl<'a> RangeInput<'a> {
    pub fn new(
        min: &'a mut f64,
        max: &'a mut f64,
        domain: RangeInclusive<f64>,
    ) -> Self {
        Self {
            min,
            max,
            domain,
            label: None,
            unit: "",
            step: 1.0,
            decimals: 2,
            field_width: None,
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

    pub fn step(mut self, step: f64) -> Self {
        self.step = step.max(f64::EPSILON);
        self
    }

    pub fn decimals(mut self, decimals: usize) -> Self {
        self.decimals = decimals.min(12);
        self
    }

    pub fn field_width(mut self, width: f32) -> Self {
        self.field_width = Some(width.max(48.0));
        self
    }

    fn fields(self, ui: &mut Ui) -> Response {
        let domain_min = *self.domain.start();
        let domain_max = (*self.domain.end()).max(domain_min);
        let before = (*self.min, *self.max);
        *self.min = (*self.min).clamp(domain_min, domain_max);
        *self.max = (*self.max).clamp(*self.min, domain_max);

        let gap = ui.spacing().item_spacing.x;
        let field_width = self
            .field_width
            .unwrap_or_else(|| (ui.available_width() - gap) / 2.0)
            .max(ui.theme().metrics.control);
        let fields = ui.horizontal(|ui| {
            let min_response = ui.add(
                NumberInput::new(self.min)
                    .inline("Min")
                    .range(domain_min..=*self.max)
                    .step(self.step)
                    .decimals(self.decimals)
                    .unit(self.unit)
                    .width(field_width),
            );
            let max_response = ui.add(
                NumberInput::new(self.max)
                    .inline("Max")
                    .range(*self.min..=domain_max)
                    .step(self.step)
                    .decimals(self.decimals)
                    .unit(self.unit)
                    .width(field_width),
            );
            min_response.union(max_response)
        });

        let theme = ui.theme();
        let (p, m) = (theme.palette, theme.metrics);
        let width = ui.available_width().max(1.0);
        let track_height = (m.control * 0.65).clamp(18.0, 24.0);
        let (rect, track) =
            ui.allocate_exact_size(vec2(width, track_height), Sense::click_and_drag());
        let active_id = track.id.with("active-handle");
        let span = (domain_max - domain_min).max(f64::EPSILON);
        let to_x = |value: f64| {
            rect.left() + ((value - domain_min) / span).clamp(0.0, 1.0) as f32 * rect.width()
        };
        let from_x = |x: f32| {
            let fraction = f64::from(((x - rect.left()) / rect.width()).clamp(0.0, 1.0));
            tidy_range(
                domain_min + fraction * span,
                domain_min,
                domain_max,
                self.step,
                self.decimals,
            )
        };
        let min_x = to_x(*self.min);
        let max_x = to_x(*self.max);
        let center_y = rect.center().y;
        let radius = (track_height * 0.28).clamp(4.0, 7.0);

        ui.painter()
            .rect_filled(rect.shrink2(vec2(0.0, track_height * 0.32)), radius, p.well);
        ui.painter().rect_filled(
            egui::Rect::from_min_max(
                pos2(min_x.min(max_x), rect.top() + track_height * 0.32),
                pos2(min_x.max(max_x), rect.bottom() - track_height * 0.32),
            ),
            radius,
            p.accent,
        );

        if track.drag_started_by(PointerButton::Primary) || track.clicked() {
            if let Some(pointer) = track.interact_pointer_pos() {
                let active = if (pointer.x - min_x).abs() <= (pointer.x - max_x).abs() {
                    0_usize
                } else {
                    1_usize
                };
                ui.data_mut(|data| data.insert_temp(active_id, active));
            }
        }

        if let Some(active) = ui.data(|data| data.get_temp::<usize>(active_id))
            && (track.dragged() || track.clicked())
            && let Some(pointer) = track.interact_pointer_pos()
        {
            let value = from_x(pointer.x);
            if active == 0 {
                *self.min = value.min(*self.max);
            } else {
                *self.max = value.max(*self.min);
            }
        }
        let active = ui.data(|data| data.get_temp::<usize>(active_id)).unwrap_or(0);
        own_arrows(ui, &track, false);
        if track.has_focus() {
            let delta = self.step * step_scale(ui);
            if key(ui, Key::ArrowLeft) {
                if active == 0 {
                    *self.min = tidy_range(
                        *self.min - delta,
                        domain_min,
                        *self.max,
                        self.step,
                        self.decimals,
                    );
                } else {
                    *self.max = tidy_range(
                        *self.max - delta,
                        *self.min,
                        domain_max,
                        self.step,
                        self.decimals,
                    );
                }
            }
            if key(ui, Key::ArrowRight) {
                if active == 0 {
                    *self.min = tidy_range(
                        *self.min + delta,
                        domain_min,
                        *self.max,
                        self.step,
                        self.decimals,
                    );
                } else {
                    *self.max = tidy_range(
                        *self.max + delta,
                        *self.min,
                        domain_max,
                        self.step,
                        self.decimals,
                    );
                }
            }
        }
        if track.drag_stopped() {
            ui.data_mut(|data| data.remove::<usize>(active_id));
        }

        let min_x = to_x(*self.min);
        let max_x = to_x(*self.max);
        for x in [min_x, max_x] {
            ui.painter().circle(
                pos2(x, center_y),
                radius,
                p.surface,
                Stroke::new(2.0, p.accent_text),
            );
        }
        focus_ring(ui, &track, rect.shrink(1.0));
        track.widget_info(|| {
            let value = if active == 0 { *self.min } else { *self.max };
            egui::WidgetInfo::slider(
                ui.is_enabled(),
                value,
                self.label.unwrap_or("Range"),
            )
        });
        let mut response = fields.response.union(track);
        if (*self.min, *self.max) != before {
            response.mark_changed();
        }
        response
    }
}

impl Widget for RangeInput<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        if let Some(label) = self.label {
            property_row(ui, label, |ui| self.fields(ui))
        } else {
            self.fields(ui)
        }
    }
}

fn tidy_range(
    value: f64,
    low: f64,
    high: f64,
    step: f64,
    decimals: usize,
) -> f64 {
    let snapped = low + ((value - low) / step).round() * step;
    let precision = 10_f64.powi(decimals as i32);
    ((snapped * precision).round() / precision).clamp(low, high)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn range_rounding_snaps_and_clamps() {
        assert_eq!(tidy_range(0.337, 0.0, 1.0, 0.05, 2), 0.35);
        assert_eq!(tidy_range(-1.0, 0.0, 1.0, 0.1, 2), 0.0);
        assert_eq!(tidy_range(3.0, 0.0, 1.0, 0.1, 2), 1.0);
    }
}
