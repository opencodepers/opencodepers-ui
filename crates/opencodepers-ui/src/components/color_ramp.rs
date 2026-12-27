//! Editable colour ramp for procedural materials, fields and simulations.
//!
//! The app owns the stop data. Double-click the ramp to add a stop, drag a
//! marker to reposition it, and edit the selected stop's colour and position.
//!
//! Example:
//! let mut stops = vec![
//!     ColorRampStop::new(0.0, egui::Color32::BLACK),
//!     ColorRampStop::new(1.0, egui::Color32::WHITE),
//! ];
//! let mut selected = Some(0);
//! let out = ColorRampEditor::new(&mut stops, &mut selected)
//!     .interpolation(ColorRampInterpolation::Rgb)
//!     .show(ui);

use crate::primitives::{focus_ring, key, own_arrows};
use crate::theme::ThemeExt;
use crate::tokens::radius;
use crate::{ColorInput, NumberInput};
use egui::{Key, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, pos2, vec2};

/// One app-owned colour stop in a ramp.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorRampStop {
    pub position: f32,
    pub color: egui::Color32,
}

impl ColorRampStop {
    pub fn new(position: f32, color: egui::Color32) -> Self {
        Self {
            position: position.clamp(0.0, 1.0),
            color,
        }
    }
}

/// How the space between colour stops is filled.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColorRampInterpolation {
    #[default]
    Rgb,
    Constant,
}

/// Events emitted when the ramp is edited.
pub struct ColorRampResponse {
    pub response: Response,
    pub stops_changed: bool,
    pub stop_added: bool,
    pub stop_removed: bool,
    pub selected_index: Option<usize>,
}

/// A gradient strip with draggable stops and a selected-stop editor.
pub struct ColorRampEditor<'a> {
    stops: &'a mut Vec<ColorRampStop>,
    selected: &'a mut Option<usize>,
    interpolation: ColorRampInterpolation,
    height: f32,
    show_position: bool,
}

impl<'a> ColorRampEditor<'a> {
    pub fn new(
        stops: &'a mut Vec<ColorRampStop>,
        selected: &'a mut Option<usize>,
    ) -> Self {
        Self {
            stops,
            selected,
            interpolation: ColorRampInterpolation::Rgb,
            height: 76.0,
            show_position: true,
        }
    }

    pub fn interpolation(mut self, interpolation: ColorRampInterpolation) -> Self {
        self.interpolation = interpolation;
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(48.0);
        self
    }

    pub fn show_position(mut self, visible: bool) -> Self {
        self.show_position = visible;
        self
    }

    pub fn show(self, ui: &mut Ui) -> ColorRampResponse {
        let before = self.stops.clone();
        let mut stop_added = false;
        let mut stop_removed = false;

        self.stops.retain(|stop| stop.position.is_finite());
        for stop in self.stops.iter_mut() {
            stop.position = stop.position.clamp(0.0, 1.0);
        }
        self.stops.sort_by(|a, b| a.position.total_cmp(&b.position));
        self.stops.truncate(64);
        if self.stops.len() < 2 {
            if self.stops.is_empty() {
                self.stops
                    .push(ColorRampStop::new(0.0, egui::Color32::BLACK));
                self.stops
                    .push(ColorRampStop::new(1.0, egui::Color32::WHITE));
            } else {
                self.stops
                    .push(ColorRampStop::new(1.0, self.stops[0].color));
            }
        }
        for index in 1..self.stops.len() {
            let min_position = self.stops[index - 1].position + 0.001;
            self.stops[index].position = self.stops[index].position.max(min_position);
        }
        for index in (0..self.stops.len().saturating_sub(1)).rev() {
            let max_position = self.stops[index + 1].position - 0.001;
            self.stops[index].position = self.stops[index].position.min(max_position);
        }
        if self.selected.is_some_and(|index| index >= self.stops.len()) {
            *self.selected = None;
        }

        let theme = ui.theme();
        let palette = theme.palette;
        let width = ui.available_width().max(120.0);
        let (outer, track) =
            ui.allocate_exact_size(vec2(width, self.height), Sense::click_and_drag());
        track.widget_info(|| WidgetInfo::labeled(Role::Slider, ui.is_enabled(), "Colour ramp"));
        let gradient = Rect::from_min_max(
            pos2(outer.left() + 2.0, outer.top() + 3.0),
            pos2(outer.right() - 2.0, outer.bottom() - 18.0),
        );
        ui.painter().rect(
            outer,
            radius::CONTROL,
            palette.well,
            Stroke::new(1.0, palette.border),
            StrokeKind::Inside,
        );

        let to_x = |position: f32| gradient.left() + position.clamp(0.0, 1.0) * gradient.width();
        const CHECKER: f32 = 10.0;
        let mut checker_y = gradient.top();
        let mut row_index = 0;
        while checker_y < gradient.bottom() {
            let mut checker_x = gradient.left();
            let mut column_index = 0;
            while checker_x < gradient.right() {
                let fill = if (row_index + column_index) % 2 == 0 {
                    palette.surface
                } else {
                    palette.control
                };
                ui.painter().rect_filled(
                    Rect::from_min_max(
                        pos2(checker_x, checker_y),
                        pos2(
                            (checker_x + CHECKER).min(gradient.right()),
                            (checker_y + CHECKER).min(gradient.bottom()),
                        ),
                    ),
                    0.0,
                    fill,
                );
                checker_x += CHECKER;
                column_index += 1;
            }
            checker_y += CHECKER;
            row_index += 1;
        }
        if let Some(first) = self.stops.first() {
            ui.painter().rect_filled(
                Rect::from_min_max(
                    gradient.left_top(),
                    pos2(to_x(first.position), gradient.bottom()),
                ),
                0.0,
                first.color,
            );
        }
        for pair in self.stops.windows(2) {
            let left = pair[0];
            let right = pair[1];
            let segments = if self.interpolation == ColorRampInterpolation::Constant {
                1
            } else {
                24
            };
            for segment in 0..segments {
                let t0 = segment as f32 / segments as f32;
                let t1 = (segment + 1) as f32 / segments as f32;
                let color = match self.interpolation {
                    ColorRampInterpolation::Rgb => mix_color(left.color, right.color, t0),
                    ColorRampInterpolation::Constant => left.color,
                };
                ui.painter().rect_filled(
                    Rect::from_min_max(
                        pos2(
                            to_x(egui::lerp(left.position..=right.position, t0)),
                            gradient.top(),
                        ),
                        pos2(
                            to_x(egui::lerp(left.position..=right.position, t1)),
                            gradient.bottom(),
                        ),
                    ),
                    0.0,
                    color,
                );
            }
        }

        if let Some(last) = self.stops.last() {
            ui.painter().rect_filled(
                Rect::from_min_max(
                    pos2(to_x(last.position), gradient.top()),
                    gradient.right_bottom(),
                ),
                0.0,
                last.color,
            );
        }

        let mut stop_hovered = false;
        for index in 0..self.stops.len() {
            let position = self.stops[index].position;
            let x = to_x(position);
            let handle = Rect::from_center_size(pos2(x, gradient.bottom() + 7.0), vec2(14.0, 18.0));
            let stop_response = ui.interact(
                handle,
                track.id.with(("color-stop", index)),
                Sense::click_and_drag(),
            );
            stop_hovered |= stop_response.hovered();
            stop_response.widget_info(|| {
                WidgetInfo::selected(
                    Role::Slider,
                    ui.is_enabled(),
                    Some(index) == *self.selected,
                    format!("Colour stop {}", index + 1),
                )
            });
            if stop_response.clicked() {
                *self.selected = Some(index);
                ui.memory_mut(|memory| memory.request_focus(stop_response.id));
            }
            if stop_response.dragged()
                && let Some(pointer) = stop_response.interact_pointer_pos()
            {
                let low = if index == 0 {
                    0.0
                } else {
                    self.stops[index - 1].position + 0.001
                };
                let high = if index + 1 == self.stops.len() {
                    1.0
                } else {
                    self.stops[index + 1].position - 0.001
                };
                self.stops[index].position =
                    ((pointer.x - gradient.left()) / gradient.width()).clamp(low, high);
                *self.selected = Some(index);
            }
            own_arrows(ui, &stop_response, false);
            if stop_response.has_focus() {
                let delta = if ui.input(|input| input.modifiers.shift) {
                    0.001
                } else {
                    0.01
                };
                if key(ui, Key::ArrowLeft) {
                    self.stops[index].position =
                        (self.stops[index].position - delta).max(if index == 0 {
                            0.0
                        } else {
                            self.stops[index - 1].position + 0.001
                        });
                }
                if key(ui, Key::ArrowRight) {
                    self.stops[index].position = (self.stops[index].position + delta).min(
                        if index + 1 == self.stops.len() {
                            1.0
                        } else {
                            self.stops[index + 1].position - 0.001
                        },
                    );
                }
                if key(ui, Key::Delete) && self.stops.len() > 2 {
                    self.stops.remove(index);
                    *self.selected = None;
                    stop_removed = true;
                    break;
                }
            }

            let selected = Some(index) == *self.selected;
            let marker = Rect::from_center_size(pos2(x, gradient.bottom() + 7.0), vec2(12.0, 15.0));
            ui.painter().rect(
                marker,
                2.0,
                self.stops[index].color,
                Stroke::new(
                    if selected { 2.0 } else { 1.0 },
                    if selected {
                        palette.accent_text
                    } else {
                        palette.border_strong
                    },
                ),
                StrokeKind::Inside,
            );
            focus_ring(ui, &stop_response, handle);
        }

        if track.double_clicked()
            && !stop_hovered
            && self.stops.len() < 64
            && let Some(pointer) = track.interact_pointer_pos()
        {
            let position = ((pointer.x - gradient.left()) / gradient.width()).clamp(0.0, 1.0);
            let color = sample_ramp(self.stops, position, self.interpolation);
            let index = self.stops.partition_point(|stop| stop.position < position);
            self.stops
                .insert(index, ColorRampStop::new(position, color));
            *self.selected = Some(index);
            stop_added = true;
        }

        let mut response = track;
        if let Some(index) = *self.selected
            && index < self.stops.len()
        {
            ui.horizontal(|ui| {
                if self.show_position {
                    let mut position = f64::from(self.stops[index].position);
                    let min_position = if index == 0 {
                        0.0
                    } else {
                        f64::from(self.stops[index - 1].position + 0.001)
                    };
                    let max_position = if index + 1 == self.stops.len() {
                        1.0
                    } else {
                        f64::from(self.stops[index + 1].position - 0.001)
                    };
                    let field = ui.add(
                        NumberInput::new(&mut position)
                            .inline("Position")
                            .range(min_position..=max_position)
                            .step(0.01)
                            .decimals(3)
                            .width(132.0),
                    );
                    if field.changed() {
                        self.stops[index].position = position as f32;
                    }
                }
                let color = ui.add(ColorInput::new(&mut self.stops[index].color).label("Colour"));
                response = response.union(color);
            });
        } else {
            ui.label(
                egui::RichText::new("Double-click the ramp to add a stop")
                    .font(theme.font(crate::TextRole::Detail))
                    .color(palette.text_muted),
            );
        }

        if *self.stops != before {
            response.mark_changed();
        }
        ColorRampResponse {
            response,
            stops_changed: *self.stops != before,
            stop_added,
            stop_removed,
            selected_index: *self.selected,
        }
    }
}

fn mix_color(a: egui::Color32, b: egui::Color32, t: f32) -> egui::Color32 {
    let channel = |left: u8, right: u8| {
        (f32::from(left) + (f32::from(right) - f32::from(left)) * t)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    egui::Color32::from_rgba_unmultiplied(
        channel(a.r(), b.r()),
        channel(a.g(), b.g()),
        channel(a.b(), b.b()),
        channel(a.a(), b.a()),
    )
}

fn sample_ramp(
    stops: &[ColorRampStop],
    position: f32,
    interpolation: ColorRampInterpolation,
) -> egui::Color32 {
    let Some(first) = stops.first() else {
        return egui::Color32::WHITE;
    };
    if position <= first.position {
        return first.color;
    }
    let Some(last) = stops.last() else {
        return first.color;
    };
    if position >= last.position {
        return last.color;
    }
    let Some(pair) = stops
        .windows(2)
        .find(|pair| position >= pair[0].position && position <= pair[1].position)
    else {
        return first.color;
    };
    let span = (pair[1].position - pair[0].position).max(f32::EPSILON);
    let t = ((position - pair[0].position) / span).clamp(0.0, 1.0);
    match interpolation {
        ColorRampInterpolation::Rgb => mix_color(pair[0].color, pair[1].color, t),
        ColorRampInterpolation::Constant => pair[0].color,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rgb_ramp_interpolates_between_stops() {
        let stops = [
            ColorRampStop::new(0.0, egui::Color32::BLACK),
            ColorRampStop::new(1.0, egui::Color32::WHITE),
        ];
        assert_eq!(
            sample_ramp(&stops, 0.5, ColorRampInterpolation::Rgb),
            egui::Color32::from_gray(128)
        );
    }

    #[test]
    fn constant_ramp_uses_previous_stop_until_next_stop() {
        let stops = [
            ColorRampStop::new(0.0, egui::Color32::RED),
            ColorRampStop::new(1.0, egui::Color32::BLUE),
        ];
        assert_eq!(
            sample_ramp(&stops, 0.5, ColorRampInterpolation::Constant),
            egui::Color32::RED
        );
    }
}
