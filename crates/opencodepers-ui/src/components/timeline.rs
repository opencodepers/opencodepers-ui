//! A compact animation timeline with transport controls, frame scrubbing and markers.
//!
//! The app owns playback timing. This component changes the current frame and
//! play state, and displays marker positions supplied by the app.
//!
//! Example:
//! let markers = [
//!     TimelineMarker::new(1, "Start"),
//!     TimelineMarker::new(48, "Branch bend"),
//!     TimelineMarker::new(120, "End"),
//! ];
//! let out = Timeline::new(&mut frame, &mut playing, 1..=120)
//!     .fps(24)
//!     .markers(&markers)
//!     .show(ui);
//! if out.play_toggled { /* start or stop the app playback clock */ }

use crate::fonts;
use crate::primitives::{focus_ring, key, own_arrows};
use crate::theme::ThemeExt;
use crate::tokens::radius;
use crate::{Icon, IconButton, NumberInput};
use egui::{Align2, Response, Sense, Stroke, Ui, pos2, vec2};
use std::ops::RangeInclusive;

/// A labelled marker on the timeline.
#[derive(Clone, Copy, Debug)]
pub struct TimelineMarker<'a> {
    frame: i32,
    label: &'a str,
}

impl<'a> TimelineMarker<'a> {
    pub fn new(frame: i32, label: &'a str) -> Self {
        Self { frame, label }
    }
}

/// Events produced by the timeline this frame.
pub struct TimelineResponse {
    pub response: Response,
    pub frame_changed: bool,
    pub play_toggled: bool,
}

/// Transport controls and a frame ruler for animation and simulation editors.
pub struct Timeline<'a> {
    frame: &'a mut i32,
    playing: &'a mut bool,
    range: RangeInclusive<i32>,
    fps: u32,
    markers: &'a [TimelineMarker<'a>],
    ruler_height: f32,
}

impl<'a> Timeline<'a> {
    pub fn new(frame: &'a mut i32, playing: &'a mut bool, range: RangeInclusive<i32>) -> Self {
        Self {
            frame,
            playing,
            range,
            fps: 24,
            markers: &[],
            ruler_height: 52.0,
        }
    }

    pub fn fps(mut self, fps: u32) -> Self {
        self.fps = fps.max(1);
        self
    }

    pub fn markers(mut self, markers: &'a [TimelineMarker<'a>]) -> Self {
        self.markers = markers;
        self
    }

    pub fn ruler_height(mut self, height: f32) -> Self {
        self.ruler_height = height.max(36.0);
        self
    }

    pub fn show(self, ui: &mut Ui) -> TimelineResponse {
        let start = *self.range.start();
        let end = (*self.range.end()).max(start.saturating_add(1));
        let before_frame = *self.frame;
        let before_playing = *self.playing;
        *self.frame = (*self.frame).clamp(start, end);

        let controls = ui.horizontal(|ui| {
            if ui
                .add(IconButton::new(Icon::ChevronLeft, "Previous frame"))
                .clicked()
            {
                *self.frame = (*self.frame).saturating_sub(1).max(start);
            }
            if ui
                .add(IconButton::new(
                    if *self.playing {
                        Icon::Pause
                    } else {
                        Icon::Play
                    },
                    if *self.playing {
                        "Pause playback"
                    } else {
                        "Play playback"
                    },
                ))
                .clicked()
            {
                *self.playing = !*self.playing;
            }
            if ui
                .add(IconButton::new(Icon::ChevronRight, "Next frame"))
                .clicked()
            {
                *self.frame = (*self.frame).saturating_add(1).min(end);
            }
            let mut value = f64::from(*self.frame);
            let field_width = (ui.available_width() * 0.24).clamp(82.0, 116.0);
            if ui
                .add(
                    NumberInput::new(&mut value)
                        .inline("Frame")
                        .range(f64::from(start)..=f64::from(end))
                        .step(1.0)
                        .decimals(0)
                        .width(field_width),
                )
                .changed()
            {
                *self.frame = value.round() as i32;
            }
            ui.separator();
            let p = ui.theme().palette;
            ui.label(
                egui::RichText::new(format!("{} fps", self.fps))
                    .font(ui.theme().font(crate::TextRole::Detail))
                    .color(p.text_muted),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    egui::RichText::new(format!("{start}–{end}"))
                        .font(ui.theme().font(crate::TextRole::Detail))
                        .color(p.text_faint),
                );
            });
        });

        let theme = ui.theme();
        let (p, m) = (theme.palette, theme.metrics);
        let width = ui.available_width().max(1.0);
        let (rect, ruler) =
            ui.allocate_exact_size(vec2(width, self.ruler_height), Sense::click_and_drag());
        ui.painter().rect(
            rect,
            radius::CONTROL,
            p.well,
            Stroke::new(1.0, p.border),
            egui::StrokeKind::Inside,
        );

        let span = (i64::from(end) - i64::from(start)).max(1);
        let range = span as f32;
        let frame_x = |frame: i32| {
            rect.left()
                + ((i64::from(frame) - i64::from(start)) as f32 / range).clamp(0.0, 1.0)
                    * rect.width()
        };
        let baseline = rect.bottom() - m.font_small - 8.0;
        ui.painter()
            .hline(rect.x_range(), baseline, Stroke::new(1.0, p.border_strong));

        const TICKS: usize = 8;
        for tick in 0..=TICKS {
            let fraction = tick as f32 / TICKS as f32;
            let frame = frame_from_fraction(start, end, fraction);
            let x = frame_x(frame);
            let major = tick % 2 == 0;
            ui.painter().vline(
                x,
                (baseline - if major { 12.0 } else { 6.0 })..=baseline,
                Stroke::new(1.0, if major { p.border_strong } else { p.border }),
            );
            if major {
                let align = if tick == 0 {
                    Align2::LEFT_BOTTOM
                } else if tick == TICKS {
                    Align2::RIGHT_BOTTOM
                } else {
                    Align2::CENTER_BOTTOM
                };
                ui.painter().text(
                    pos2(x, baseline - 14.0),
                    align,
                    frame.to_string(),
                    fonts::mono(m.font_small - 1.0),
                    p.text_muted,
                );
            }
        }

        let mut marker_frame = None;
        for marker in self.markers {
            if marker.frame < start || marker.frame > end {
                continue;
            }
            let x = frame_x(marker.frame);
            let mark_rect =
                egui::Rect::from_center_size(pos2(x, rect.top() + 9.0), vec2(12.0, 16.0));
            let mark_response = ui.interact(
                mark_rect,
                ruler.id.with(("marker", marker.frame, marker.label)),
                Sense::click(),
            );
            mark_response.widget_info(|| {
                egui::WidgetInfo::labeled(
                    egui::Role::Button,
                    ui.is_enabled(),
                    marker.label,
                )
            });
            let _ = mark_response.on_hover_text(format!("{} · frame {}", marker.label, marker.frame));
            if mark_response.clicked() {
                marker_frame = Some(marker.frame);
            }
            ui.painter().vline(
                x,
                (rect.top() + 13.0)..=baseline,
                Stroke::new(1.0, p.warning_text),
            );
            ui.painter()
                .circle_filled(pos2(x, rect.top() + 9.0), 3.0, p.warning_text);
        }

        if ruler.clicked() || ruler.dragged() {
            if let Some(pointer) = ruler.interact_pointer_pos() {
                let fraction = ((pointer.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
                *self.frame = frame_from_fraction(start, end, fraction);
            }
        }
        if ruler.hovered() || ruler.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
        }
        own_arrows(ui, &ruler, false);
        if ruler.has_focus() {
            if key(ui, Key::ArrowLeft) {
                *self.frame = (*self.frame).saturating_sub(1).max(start);
            }
            if key(ui, Key::ArrowRight) {
                *self.frame = (*self.frame).saturating_add(1).min(end);
            }
            if key(ui, Key::Space) {
                *self.playing = !*self.playing;
            }
        }
        if let Some(marker_frame) = marker_frame {
            *self.frame = marker_frame;
        }

        let playhead_x = frame_x(*self.frame);
        ui.painter().vline(
            playhead_x,
            (rect.top() + 1.0)..=rect.bottom() - 1.0,
            Stroke::new(2.0, p.accent_text),
        );
        ui.painter()
            .circle_filled(pos2(playhead_x, rect.top() + 3.0), 3.0, p.accent_text);
        focus_ring(ui, &ruler, rect.shrink(1.0));

        let response = controls.response.union(ruler);
        TimelineResponse {
            response,
            frame_changed: *self.frame != before_frame,
            play_toggled: *self.playing != before_playing,
        }
    }
}

fn frame_from_fraction(start: i32, end: i32, fraction: f32) -> i32 {
    let low = i64::from(start);
    let high = i64::from(end).max(low);
    let span = high - low;
    let offset = (span as f64 * f64::from(fraction.clamp(0.0, 1.0))).round() as i64;
    (low + offset).clamp(low, high) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_fraction_maps_to_clamped_range() {
        assert_eq!(frame_from_fraction(1, 240, 0.0), 1);
        assert_eq!(frame_from_fraction(1, 240, 0.5), 121);
        assert_eq!(frame_from_fraction(1, 240, 1.0), 240);
        assert_eq!(frame_from_fraction(1, 240, -1.0), 1);
        assert_eq!(frame_from_fraction(1, 240, 2.0), 240);
    }

    #[test]
    fn full_integer_frame_range_does_not_overflow() {
        assert_eq!(frame_from_fraction(i32::MIN, i32::MAX, 0.5), 0);
    }
}
