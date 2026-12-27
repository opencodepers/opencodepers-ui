//! Multi-track keyframe lanes for animation and simulation workspaces.
//!
//! The app owns track values and evaluates interpolation. This component
//! edits frame positions, selection and interpolation metadata only.
//!
//! Example:
//! let mut tracks = vec![
//!     TimelineTrack::new("wind", "Wind strength")
//!         .keyframe(TimelineKeyframe::new(1, 1))
//!         .keyframe(TimelineKeyframe::new(2, 48).interpolation(KeyframeInterpolation::Bezier))
//!         .keyframe(TimelineKeyframe::new(3, 120)),
//! ];
//! let mut frame = 48;
//! let mut selected = None;
//! TimelineTrackEditor::new(&mut tracks, &mut frame, &mut selected, 1..=120)
//!     .show(ui);

use crate::fonts;
use crate::primitives::{focus_ring, key};
use crate::theme::ThemeExt;
use crate::tokens::radius;
use egui::{Align2, Key, Rect, Response, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use std::ops::RangeInclusive;

/// Interpolation metadata for the segment leaving a keyframe.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KeyframeInterpolation {
    Constant,
    #[default]
    Linear,
    Bezier,
}

/// One keyframe with a stable ID within its track.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimelineKeyframe {
    pub id: u64,
    pub frame: i32,
    pub interpolation: KeyframeInterpolation,
}

impl TimelineKeyframe {
    pub fn new(id: u64, frame: i32) -> Self {
        Self {
            id,
            frame,
            interpolation: KeyframeInterpolation::Linear,
        }
    }

    pub fn interpolation(mut self, interpolation: KeyframeInterpolation) -> Self {
        self.interpolation = interpolation;
        self
    }
}

/// One named animation or simulation channel.
#[derive(Clone, Debug)]
pub struct TimelineTrack {
    pub key: String,
    pub label: String,
    pub color: Option<egui::Color32>,
    pub keyframes: Vec<TimelineKeyframe>,
}

impl TimelineTrack {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            color: None,
            keyframes: Vec::new(),
        }
    }

    pub fn color(mut self, color: egui::Color32) -> Self {
        self.color = Some(color);
        self
    }

    pub fn keyframe(mut self, keyframe: TimelineKeyframe) -> Self {
        if let Some(existing) = self
            .keyframes
            .iter_mut()
            .find(|existing| existing.id == keyframe.id || existing.frame == keyframe.frame)
        {
            *existing = keyframe;
        } else {
            self.keyframes.push(keyframe);
        }
        self.keyframes.sort_by_key(|keyframe| keyframe.frame);
        self
    }
}

/// Stable identity for the currently selected keyframe.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimelineKeySelection {
    pub track_key: String,
    pub keyframe_id: u64,
}

/// Events from the multi-track keyframe editor.
pub struct TimelineTrackEditorResponse {
    pub response: Response,
    pub changed: bool,
    pub frame_changed: bool,
    pub selection_changed: bool,
    pub added_keys: Vec<(String, u64)>,
    pub removed_keys: Vec<(String, u64)>,
    pub selected: Option<TimelineKeySelection>,
}

/// A set of animation lanes sharing one frame range and playhead.
pub struct TimelineTrackEditor<'a> {
    tracks: &'a mut Vec<TimelineTrack>,
    frame: &'a mut i32,
    selected: &'a mut Option<TimelineKeySelection>,
    range: RangeInclusive<i32>,
    row_height: f32,
    label_width: f32,
    max_height: f32,
}

impl<'a> TimelineTrackEditor<'a> {
    pub fn new(
        tracks: &'a mut Vec<TimelineTrack>,
        frame: &'a mut i32,
        selected: &'a mut Option<TimelineKeySelection>,
        range: RangeInclusive<i32>,
    ) -> Self {
        Self {
            tracks,
            frame,
            selected,
            range,
            row_height: 34.0,
            label_width: 148.0,
            max_height: 360.0,
        }
    }

    pub fn row_height(mut self, height: f32) -> Self {
        self.row_height = height.max(24.0);
        self
    }

    pub fn label_width(mut self, width: f32) -> Self {
        self.label_width = width.max(88.0);
        self
    }

    pub fn max_height(mut self, height: f32) -> Self {
        self.max_height = height.max(self.row_height);
        self
    }

    pub fn show(self, ui: &mut Ui) -> TimelineTrackEditorResponse {
        let start = *self.range.start();
        let end = (*self.range.end()).max(start.saturating_add(1));
        let before_frame = *self.frame;
        let before_selected = (*self.selected).clone();
        let before_tracks = self.tracks.clone();
        *self.frame = (*self.frame).clamp(start, end);

        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(format!("{} tracks", self.tracks.len()))
                    .font(ui.theme().font(crate::TextRole::Detail))
                    .color(ui.theme().palette.text_muted),
            );
            ui.with_layout(
                egui::Layout::right_to_left(egui::Align::Center),
                |ui| {
                    ui.label(
                        egui::RichText::new(format!("Frame {} · {}–{}", *self.frame, start, end))
                            .font(ui.theme().font(crate::TextRole::Detail))
                            .color(ui.theme().palette.text_muted),
                    );
                },
            );
        });

        let id = ui.next_auto_id();
        let theme = ui.theme();
        let palette = theme.palette;
        let width = ui.available_width().max(1.0);
        let label_width = self.label_width.min((width - 96.0).max(72.0));
        let plot_width = (width - label_width).max(1.0);
        let span = (i64::from(end) - i64::from(start)).max(1) as f32;
        let to_x = |plot: Rect, frame: i32| {
            plot.left() + (i64::from(frame) - i64::from(start)) as f32 / span * plot.width()
        };
        let from_x = |plot: Rect, x: f32| {
            let fraction = ((x - plot.left()) / plot.width()).clamp(0.0, 1.0);
            frame_from_fraction(start, end, fraction)
        };

        let mut added_keys = Vec::new();
        let mut removed_keys = Vec::new();
        let mut changed = false;
        let mut inner_response: Option<Response> = None;
        let scroll = egui::ScrollArea::vertical()
            .id_salt(id.with("track-lanes"))
            .max_height(self.max_height)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for track in self.tracks.iter_mut() {
                    track.keyframes.sort_by_key(|keyframe| keyframe.frame);
                    let (row, _) = ui.allocate_exact_size(
                        vec2(width, self.row_height),
                        Sense::hover(),
                    );
                    ui.painter().rect_filled(
                        row,
                        radius::CONTROL,
                        palette.surface,
                    );
                    ui.painter().hline(
                        row.x_range(),
                        row.bottom(),
                        Stroke::new(1.0, palette.border),
                    );
                    let label_rect = Rect::from_min_max(
                        row.left_top(),
                        pos2(row.left() + label_width, row.bottom()),
                    );
                    ui.painter()
                        .with_clip_rect(label_rect.shrink(4.0))
                        .text(
                            pos2(row.left() + 8.0, row.center().y),
                            Align2::LEFT_CENTER,
                            &track.label,
                            fonts::regular(theme.metrics.font_small),
                            palette.text,
                        );

                    let plot = Rect::from_min_max(
                        pos2(row.left() + label_width, row.top()),
                        row.right_bottom(),
                    );
                    ui.painter().rect_filled(
                        plot,
                        radius::CONTROL,
                        palette.well,
                    );
                    for tick in 0..=8 {
                        let fraction = tick as f32 / 8.0;
                        let frame = frame_from_fraction(start, end, fraction);
                        let x = to_x(plot, frame);
                        ui.painter().vline(
                            x,
                            row.y_range(),
                            Stroke::new(1.0, palette.border.gamma_multiply(0.65)),
                        );
                    }

                    let lane = ui.interact(
                        plot,
                        id.with(("track-lane", track.key.as_str())),
                        Sense::click(),
                    );
                    accumulate_response(&mut inner_response, lane.clone());
                    let mut key_hovered = false;
                    let mut delete_index = None;

                    for index in 0..track.keyframes.len() {
                        let keyframe = track.keyframes[index];
                        if keyframe.frame < start || keyframe.frame > end {
                            continue;
                        }
                        let x = to_x(plot, keyframe.frame);
                        let marker =
                            Rect::from_center_size(pos2(x, row.center().y), vec2(15.0, 15.0));
                        let response = ui.interact(
                            marker,
                            id.with(("timeline-key", track.key.as_str(), keyframe.id)),
                            Sense::click_and_drag(),
                        );
                        key_hovered |= response.hovered();
                        response.widget_info(|| {
                            egui::WidgetInfo::selected(
                                egui::Role::Button,
                                ui.is_enabled(),
                                self.selected.as_ref().is_some_and(|selected| {
                                    selected.track_key == track.key
                                        && selected.keyframe_id == keyframe.id
                                }),
                                format!("{} keyframe at {}", track.label, keyframe.frame),
                            )
                        });
                        if response.clicked() {
                            *self.selected = Some(TimelineKeySelection {
                                track_key: track.key.clone(),
                                keyframe_id: keyframe.id,
                            });
                            *self.frame = keyframe.frame;
                        }
                        if response.dragged()
                            && let Some(pointer) = response.interact_pointer_pos()
                        {
                            let target = from_x(plot, pointer.x);
                            let occupied =
                                track
                                    .keyframes
                                    .iter()
                                    .enumerate()
                                    .any(|(other, candidate)| {
                                        other != index && candidate.frame == target
                                    });
                            if !occupied {
                                track.keyframes[index].frame = target;
                                *self.frame = target;
                                *self.selected = Some(TimelineKeySelection {
                                    track_key: track.key.clone(),
                                    keyframe_id: keyframe.id,
                                });
                                changed = true;
                            }
                        }
                        if response.has_focus() && key(ui, Key::Delete) {
                            delete_index = Some(index);
                        }

                        let selected = self.selected.as_ref().is_some_and(|selected| {
                            selected.track_key == track.key && selected.keyframe_id == keyframe.id
                        });
                        let fill = if selected {
                            palette.accent
                        } else {
                            track.color.unwrap_or(palette.text_muted)
                        };
                        let center = marker.center();
                        ui.painter().add(egui::Shape::convex_polygon(
                            vec![
                                pos2(center.x, center.y - 6.0),
                                pos2(center.x + 6.0, center.y),
                                pos2(center.x, center.y + 6.0),
                                pos2(center.x - 6.0, center.y),
                            ],
                            fill,
                            Stroke::new(
                                1.0,
                                if selected {
                                    palette.accent_text
                                } else {
                                    palette.border_strong
                                },
                            ),
                        ));
                        let response = response.on_hover_text(format!(
                            "{} · frame {} · {:?}",
                            track.label, keyframe.frame, keyframe.interpolation
                        ));
                        accumulate_response(&mut inner_response, response.clone());
                        focus_ring(ui, &response, marker);
                    }

                    if let Some(index) = delete_index {
                        let removed = track.keyframes.remove(index);
                        removed_keys.push((track.key.clone(), removed.id));
                        *self.selected = None;
                        changed = true;
                    }

                    if lane.double_clicked()
                        && !key_hovered
                        && let Some(pointer) = lane.interact_pointer_pos()
                    {
                        let frame = from_x(plot, pointer.x);
                        if !track
                            .keyframes
                            .iter()
                            .any(|keyframe| keyframe.frame == frame)
                        {
                            let id = track
                                .keyframes
                                .iter()
                                .map(|keyframe| keyframe.id)
                                .max()
                                .unwrap_or(0)
                                .saturating_add(1);
                            track.keyframes.push(TimelineKeyframe::new(id, frame));
                            track.keyframes.sort_by_key(|keyframe| keyframe.frame);
                            *self.selected = Some(TimelineKeySelection {
                                track_key: track.key.clone(),
                                keyframe_id: id,
                            });
                            *self.frame = frame;
                            added_keys.push((track.key.clone(), id));
                            changed = true;
                        }
                    }

                    let playhead = to_x(plot, *self.frame);
                    ui.painter().vline(
                        playhead,
                        row.y_range(),
                        Stroke::new(1.5, palette.accent_text),
                    );
                    focus_ring(ui, &lane, plot.shrink(1.0));
                    if lane.has_focus() {
                        if key(ui, Key::ArrowLeft) {
                            *self.frame = (*self.frame).saturating_sub(1).max(start);
                        }
                        if key(ui, Key::ArrowRight) {
                            *self.frame = (*self.frame).saturating_add(1).min(end);
                        }
                    }
                }
            });

        let mut response = ui.interact(
            scroll.inner_rect,
            id.with("timeline-track-area"),
            Sense::hover(),
        );
        if let Some(inner) = inner_response {
            response = response.union(inner);
        }
        let frame_changed = *self.frame != before_frame;
        let selection_changed = *self.selected != before_selected;
        changed |= *self.tracks != before_tracks;
        if changed || frame_changed || selection_changed {
            response.mark_changed();
        }
        TimelineTrackEditorResponse {
            response,
            changed,
            frame_changed,
            selection_changed,
            added_keys,
            removed_keys,
            selected: (*self.selected).clone(),
        }
    }
}

fn accumulate_response(current: &mut Option<Response>, next: Response) {
    *current = Some(match current.take() {
        Some(previous) => previous.union(next),
        None => next,
    });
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
    fn keyframe_builders_keep_interpolation_metadata() {
        let keyframe =
            TimelineKeyframe::new(10, 48).interpolation(KeyframeInterpolation::Bezier);
        assert_eq!(keyframe.id, 10);
        assert_eq!(keyframe.frame, 48);
        assert_eq!(keyframe.interpolation, KeyframeInterpolation::Bezier);
    }

    #[test]
    fn tracks_keep_keyframes_sorted() {
        let track = TimelineTrack::new("wind", "Wind")
            .keyframe(TimelineKeyframe::new(2, 80))
            .keyframe(TimelineKeyframe::new(1, 10));
        assert_eq!(track.keyframes[0].frame, 10);
        assert_eq!(track.keyframes[1].frame, 80);
    }

    #[test]
    fn frame_mapping_handles_full_integer_domain() {
        assert_eq!(frame_from_fraction(i32::MIN, i32::MAX, 0.5), 0);
        assert_eq!(frame_from_fraction(1, 120, 1.0), 120);
    }
}
