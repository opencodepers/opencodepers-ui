//! Editable response curve for procedural, animation and simulation values.
//!
//! The app owns the points. Double-click the graph to add a point, drag points
//! to shape the curve, use arrow keys for fine edits, and Delete to remove one.

use crate::primitives::{focus_ring, key, own_arrows};
use crate::theme::ThemeExt;
use crate::tokens::radius;
use egui::{Key, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use std::ops::RangeInclusive;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CurvePoint {
    pub x: f32,
    pub y: f32,
}

impl CurvePoint {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CurveInterpolation {
    #[default]
    Linear,
    Smooth,
    Step,
}

pub struct CurveEditorResponse {
    pub response: Response,
    pub points_changed: bool,
    pub point_added: bool,
    pub point_removed: bool,
    pub selected: Option<usize>,
}

pub struct CurveEditor<'a> {
    points: &'a mut Vec<CurvePoint>,
    selected: &'a mut Option<usize>,
    x_range: RangeInclusive<f32>,
    y_range: RangeInclusive<f32>,
    interpolation: CurveInterpolation,
    height: f32,
    show_grid: bool,
    label: &'a str,
}

impl<'a> CurveEditor<'a> {
    pub fn new(points: &'a mut Vec<CurvePoint>, selected: &'a mut Option<usize>) -> Self {
        Self {
            points,
            selected,
            x_range: 0.0..=1.0,
            y_range: 0.0..=1.0,
            interpolation: CurveInterpolation::Linear,
            height: 176.0,
            show_grid: true,
            label: "Curve editor",
        }
    }

    pub fn x_range(mut self, range: RangeInclusive<f32>) -> Self {
        self.x_range = range;
        self
    }

    pub fn y_range(mut self, range: RangeInclusive<f32>) -> Self {
        self.y_range = range;
        self
    }

    pub fn interpolation(mut self, interpolation: CurveInterpolation) -> Self {
        self.interpolation = interpolation;
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(96.0);
        self
    }

    pub fn grid(mut self, visible: bool) -> Self {
        self.show_grid = visible;
        self
    }

    pub fn label(mut self, label: &'a str) -> Self {
        self.label = label;
        self
    }

    pub fn show(self, ui: &mut Ui) -> CurveEditorResponse {
        let x_min = *self.x_range.start();
        let x_max = (*self.x_range.end()).max(x_min + f32::EPSILON);
        let y_min = *self.y_range.start();
        let y_max = (*self.y_range.end()).max(y_min + f32::EPSILON);
        let before = self.points.clone();
        let mut point_added = false;
        let mut point_removed = false;

        let original_len = self.points.len();
        self.points
            .retain(|point| point.x.is_finite() && point.y.is_finite());
        let was_ordered = self.points.windows(2).all(|pair| pair[0].x <= pair[1].x);
        if self.points.len() != original_len || !was_ordered {
            *self.selected = None;
        }
        self.points.sort_by(|a, b| a.x.total_cmp(&b.x));
        for point in self.points.iter_mut() {
            point.x = point.x.clamp(x_min, x_max);
            point.y = point.y.clamp(y_min, y_max);
        }
        if self
            .selected
            .is_some_and(|index| index >= self.points.len())
        {
            *self.selected = None;
        }

        let theme = ui.theme();
        let (palette, metrics) = (theme.palette, theme.metrics);
        let width = ui.available_width().max(120.0);
        let (outer, background) = ui.allocate_exact_size(vec2(width, self.height), Sense::click());
        background
            .widget_info(|| egui::WidgetInfo::labeled(Role::Slider, ui.is_enabled(), self.label));
        let graph = outer.shrink2(vec2(14.0, 12.0));
        let to_screen = |point: CurvePoint| {
            let x = graph.left() + (point.x - x_min) / (x_max - x_min) * graph.width();
            let y = graph.bottom() - (point.y - y_min) / (y_max - y_min) * graph.height();
            pos2(x, y)
        };
        let from_screen = |position: egui::Pos2| {
            CurvePoint::new(
                x_min
                    + ((position.x - graph.left()) / graph.width()).clamp(0.0, 1.0)
                        * (x_max - x_min),
                y_min
                    + ((graph.bottom() - position.y) / graph.height()).clamp(0.0, 1.0)
                        * (y_max - y_min),
            )
        };

        ui.painter().rect(
            outer,
            radius::CONTROL,
            palette.well,
            Stroke::new(1.0, palette.border),
            StrokeKind::Inside,
        );
        if self.show_grid {
            for step in 1..4 {
                let fraction = step as f32 / 4.0;
                let x = graph.left() + graph.width() * fraction;
                let y = graph.top() + graph.height() * fraction;
                ui.painter().vline(
                    x,
                    graph.y_range(),
                    Stroke::new(1.0, palette.border.gamma_multiply(0.75)),
                );
                ui.painter().hline(
                    graph.x_range(),
                    y,
                    Stroke::new(1.0, palette.border.gamma_multiply(0.75)),
                );
            }
        }

        let mut curve_path = Vec::new();
        for pair in self.points.windows(2) {
            let a = pair[0];
            let b = pair[1];
            const SAMPLES: usize = 16;
            for step in 0..=SAMPLES {
                if !curve_path.is_empty() && step == 0 {
                    continue;
                }
                let t = step as f32 / SAMPLES as f32;
                let y = evaluate_segment(a, b, t, self.interpolation);
                curve_path.push(to_screen(CurvePoint::new(a.x + (b.x - a.x) * t, y)));
            }
        }
        if curve_path.len() >= 2 {
            ui.painter().add(egui::Shape::line(
                curve_path,
                Stroke::new(2.0, palette.accent_text),
            ));
        }

        let mut point_hovered = false;
        let mut changed = false;
        let point_radius = (metrics.icon * 0.34).clamp(4.0, 6.0);
        for index in 0..self.points.len() {
            let point = self.points[index];
            let center = to_screen(point);
            let point_rect =
                Rect::from_center_size(center, vec2(point_radius * 3.6, point_radius * 3.6));
            let point_response = ui.interact(
                point_rect,
                background.id.with(("curve-point", index)),
                Sense::click_and_drag(),
            );
            point_hovered |= point_response.hovered();
            point_response.widget_info(|| {
                egui::WidgetInfo::selected(
                    Role::Slider,
                    ui.is_enabled(),
                    Some(index) == *self.selected,
                    format!("Curve point {}", index + 1),
                )
            });
            if point_response.clicked() {
                *self.selected = Some(index);
            }
            own_arrows(ui, &point_response, false);

            if point_response.dragged()
                && let Some(pointer) = point_response.interact_pointer_pos()
            {
                let mut next = from_screen(pointer);
                let lower = if index == 0 {
                    x_min
                } else {
                    self.points[index - 1].x + 0.0001
                };
                let upper = if index + 1 == self.points.len() {
                    x_max
                } else {
                    self.points[index + 1].x - 0.0001
                };
                next.x = next.x.clamp(lower.min(upper), lower.max(upper));
                self.points[index] = next;
                *self.selected = Some(index);
                changed = true;
            }

            if point_response.has_focus() {
                *self.selected = Some(index);
                let x_step = (x_max - x_min) / 100.0;
                let y_step = (y_max - y_min) / 100.0;
                let mut next = self.points[index];
                if key(ui, Key::ArrowLeft) {
                    next.x -= x_step;
                }
                if key(ui, Key::ArrowRight) {
                    next.x += x_step;
                }
                if key(ui, Key::ArrowDown) {
                    next.y -= y_step;
                }
                if key(ui, Key::ArrowUp) {
                    next.y += y_step;
                }
                if next != self.points[index] {
                    let lower = if index == 0 {
                        x_min
                    } else {
                        self.points[index - 1].x + 0.0001
                    };
                    let upper = if index + 1 == self.points.len() {
                        x_max
                    } else {
                        self.points[index + 1].x - 0.0001
                    };
                    next.x = next.x.clamp(lower.min(upper), lower.max(upper));
                    next.y = next.y.clamp(y_min, y_max);
                    self.points[index] = next;
                    changed = true;
                }
                if key(ui, Key::Delete) && self.points.len() > 2 {
                    self.points.remove(index);
                    *self.selected = None;
                    point_removed = true;
                    changed = true;
                    break;
                }
            }

            let selected = Some(index) == *self.selected;
            let fill = if selected {
                palette.accent
            } else {
                palette.surface
            };
            ui.painter().circle(
                center,
                point_radius,
                fill,
                Stroke::new(
                    1.5,
                    if selected {
                        palette.accent_text
                    } else {
                        palette.text_muted
                    },
                ),
            );
            focus_ring(ui, &point_response, point_rect);
        }

        if background.double_clicked()
            && !point_hovered
            && let Some(pointer) = background.interact_pointer_pos()
            && self.points.len() < 256
        {
            let point = from_screen(pointer);
            let index = self.points.partition_point(|existing| existing.x < point.x);
            self.points.insert(index, point);
            *self.selected = Some(index);
            point_added = true;
            changed = true;
        }

        focus_ring(ui, &background, outer.shrink(1.0));
        if *self.points != before {
            changed = true;
        }
        let mut response = background;
        if changed {
            response.mark_changed();
        }

        CurveEditorResponse {
            response,
            points_changed: changed,
            point_added,
            point_removed,
            selected: *self.selected,
        }
    }
}

fn evaluate_segment(
    a: CurvePoint,
    b: CurvePoint,
    t: f32,
    interpolation: CurveInterpolation,
) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let shaped = match interpolation {
        CurveInterpolation::Linear => t,
        CurveInterpolation::Smooth => t * t * (3.0 - 2.0 * t),
        CurveInterpolation::Step => {
            if t >= 1.0 {
                1.0
            } else {
                0.0
            }
        }
    };
    a.y + (b.y - a.y) * shaped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curve_interpolation_presets_keep_endpoints() {
        let a = CurvePoint::new(0.0, 0.2);
        let b = CurvePoint::new(1.0, 0.8);
        for interpolation in [
            CurveInterpolation::Linear,
            CurveInterpolation::Smooth,
            CurveInterpolation::Step,
        ] {
            assert_eq!(evaluate_segment(a, b, 0.0, interpolation), a.y);
            assert_eq!(evaluate_segment(a, b, 1.0, interpolation), b.y);
        }
    }

    #[test]
    fn smooth_interpolation_stays_between_points() {
        let a = CurvePoint::new(0.0, 0.2);
        let b = CurvePoint::new(1.0, 0.8);
        let midpoint = evaluate_segment(a, b, 0.5, CurveInterpolation::Smooth);
        assert!((0.2..=0.8).contains(&midpoint));
    }
}
