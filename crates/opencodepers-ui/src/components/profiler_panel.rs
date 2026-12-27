//! Selectable performance metrics and history graph for technical editors.
//!
//! The application owns and updates the sample buffers. The panel only
//! visualises them, computes summary statistics and reports selection changes.
//!
//! Example:
//! let metrics = [
//!     ProfileMetric::new("frame", "Frame time", "ms", &frame_ms)
//!         .warning_at(16.7)
//!         .critical_at(33.3),
//!     ProfileMetric::new("gpu", "GPU time", "ms", &gpu_ms)
//!         .warning_at(14.0)
//!         .critical_at(25.0),
//!     ProfileMetric::new("memory", "Memory", "GB", &memory_gb)
//!         .warning_at(8.0)
//!         .critical_at(12.0),
//! ];
//! ProfilerPanel::new(&metrics, &mut selected)
//!     .height(320.0)
//!     .show(ui);

use crate::fonts;
use crate::theme::ThemeExt;
use crate::tokens::radius;
use crate::{Badge, BadgeTone, ListRow, Splitter};
use egui::{Align2, Response, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

/// A time-series metric supplied by the application.
#[derive(Clone, Copy)]
pub struct ProfileMetric<'a> {
    pub key: &'a str,
    pub label: &'a str,
    pub unit: &'a str,
    pub samples: &'a [f32],
    pub warning_at: Option<f32>,
    pub critical_at: Option<f32>,
}

impl<'a> ProfileMetric<'a> {
    pub fn new(key: &'a str, label: &'a str, unit: &'a str, samples: &'a [f32]) -> Self {
        Self {
            key,
            label,
            unit,
            samples,
            warning_at: None,
            critical_at: None,
        }
    }

    pub fn warning_at(mut self, value: f32) -> Self {
        self.warning_at = Some(value);
        self
    }

    pub fn critical_at(mut self, value: f32) -> Self {
        self.critical_at = Some(value);
        self
    }

    fn current(self) -> Option<f32> {
        self.samples
            .iter()
            .rev()
            .copied()
            .find(|value| value.is_finite())
    }

    fn status(self) -> ProfileStatus {
        let Some(current) = self.current() else {
            return ProfileStatus::Unavailable;
        };
        if self
            .critical_at
            .is_some_and(|threshold| current >= threshold)
        {
            ProfileStatus::Critical
        } else if self
            .warning_at
            .is_some_and(|threshold| current >= threshold)
        {
            ProfileStatus::Warning
        } else {
            ProfileStatus::Normal
        }
    }
}

/// Semantic state for a metric's current value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ProfileStatus {
    #[default]
    Normal,
    Warning,
    Critical,
    Unavailable,
}

/// Summary statistics for the selected metric.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProfileStats {
    pub current: f32,
    pub average: f32,
    pub peak: f32,
    pub minimum: f32,
    pub maximum: f32,
    pub samples: usize,
}

/// Events produced by the profiler panel.
pub struct ProfilerPanelResponse {
    pub response: Response,
    pub selected_metric: Option<String>,
    pub selection_changed: bool,
}

/// A split metric browser and history graph for performance diagnostics.
pub struct ProfilerPanel<'a> {
    metrics: &'a [ProfileMetric<'a>],
    selected: &'a mut Option<String>,
    height: f32,
    list_width: f32,
    persistent_list_width: Option<&'a mut f32>,
    decimals: usize,
}

impl<'a> ProfilerPanel<'a> {
    pub fn new(metrics: &'a [ProfileMetric<'a>], selected: &'a mut Option<String>) -> Self {
        Self {
            metrics,
            selected,
            height: 320.0,
            list_width: 176.0,
            persistent_list_width: None,
            decimals: 2,
        }
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(180.0);
        self
    }

    pub fn list_width(mut self, width: f32) -> Self {
        self.list_width = width.max(112.0);
        self
    }

    /// Persist the user's splitter width in application-owned workspace state.
    pub fn persistent_list_width(mut self, width: &'a mut f32) -> Self {
        self.persistent_list_width = Some(width);
        self
    }

    pub fn decimals(mut self, decimals: usize) -> Self {
        self.decimals = decimals.min(4);
        self
    }

    pub fn show(self, ui: &mut Ui) -> ProfilerPanelResponse {
        let before = (*self.selected).clone();
        if self
            .selected
            .as_deref()
            .is_none_or(|key| !self.metrics.iter().any(|metric| metric.key == key))
        {
            *self.selected = self.metrics.first().map(|metric| metric.key.to_owned());
        }
        // Both splitter closures are constructed at once, so share the mutable
        // selected key through RefCell to avoid overlapping borrows of self.
        let selected = std::cell::RefCell::new(self.selected);

        let mut left_width = self
            .persistent_list_width
            .as_deref()
            .copied()
            .unwrap_or(self.list_width);
        let minimum = 112.0_f32;
        let maximum = (ui.available_width() - 180.0).max(minimum);
        let split = Splitter::horizontal(&mut left_width, minimum..=maximum)
            .default_size(self.list_width)
            .label("Resize profiler metric list")
            .show(
                ui,
                |ui| {
                    ui.label(
                        egui::RichText::new("METRICS")
                            .font(ui.theme().font(crate::TextRole::Detail))
                            .color(ui.theme().palette.text_muted),
                    );
                    ui.separator();
                    let mut response: Option<Response> = None;
                    for metric in self.metrics {
                        let current = metric.current().map_or_else(
                            || "—".to_owned(),
                            |value| {
                                format!(
                                    "{value:.precision$} {}",
                                    metric.unit,
                                    precision = self.decimals
                                )
                            },
                        );
                        let row = ui.add(
                            ListRow::new(metric.label)
                                .detail(&current)
                                .selected(selected.borrow().as_deref() == Some(metric.key)),
                        );
                        if row.clicked() {
                            **selected.borrow_mut() = Some(metric.key.to_owned());
                        }
                        response = Some(match response {
                            Some(previous) => previous.union(row),
                            None => row,
                        });
                    }
                    response
                },
                |ui| {
                    let selected_key = selected.borrow().as_deref().map(str::to_owned);
                    let selected_metric = selected_key
                        .as_deref()
                        .and_then(|key| self.metrics.iter().find(|metric| metric.key == key));
                    if let Some(metric) = selected_metric {
                        draw_metric(ui, *metric, self.height, self.decimals);
                    } else {
                        ui.centered_and_justified(|ui| {
                            ui.label(
                                egui::RichText::new("No performance metrics")
                                    .color(ui.theme().palette.text_muted),
                            );
                        });
                    }
                },
            );

        let mut response = split.response;
        if let Some(rows) = split.first {
            response = response.union(rows);
        }
        if let Some(width) = self.persistent_list_width {
            *width = left_width;
        }
        let selected_metric = selected.borrow().as_deref().map(str::to_owned);
        let selection_changed = selected_metric != before;
        if selection_changed {
            response.mark_changed();
        }
        ProfilerPanelResponse {
            response,
            selected_metric,
            selection_changed,
        }
    }
}

fn profile_stats(samples: &[f32]) -> Option<ProfileStats> {
    let mut values = samples.iter().copied().filter(|value| value.is_finite());
    let first = values.next()?;
    let (sum, count, peak, minimum, maximum) = values.fold(
        (first, 1_usize, first, first, first),
        |(sum, count, peak, min, max), value| {
            (
                sum + value,
                count + 1,
                peak.max(value),
                min.min(value),
                max.max(value),
            )
        },
    );
    let current = samples
        .iter()
        .rev()
        .copied()
        .find(|value| value.is_finite())?;
    Some(ProfileStats {
        current,
        average: sum / count as f32,
        peak,
        minimum,
        maximum,
        samples: count,
    })
}

fn draw_metric(ui: &mut Ui, metric: ProfileMetric<'_>, height: f32, decimals: usize) {
    let theme = ui.theme();
    let palette = theme.palette;
    let status = metric.status();
    let stats = profile_stats(metric.samples);

    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(metric.label)
                .font(theme.font(crate::TextRole::Title))
                .color(palette.text),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let (label, tone) = match status {
                ProfileStatus::Normal => ("Normal", BadgeTone::Success),
                ProfileStatus::Warning => ("Warning", BadgeTone::Warning),
                ProfileStatus::Critical => ("Critical", BadgeTone::Danger),
                ProfileStatus::Unavailable => ("No samples", BadgeTone::Neutral),
            };
            ui.add(Badge::new(label).tone(tone));
        });
    });

    if let Some(stats) = stats {
        ui.horizontal_wrapped(|ui| {
            stat(ui, "Current", stats.current, metric.unit, decimals);
            stat(ui, "Average", stats.average, metric.unit, decimals);
            stat(ui, "Peak", stats.peak, metric.unit, decimals);
            ui.label(
                egui::RichText::new(format!("{} samples", stats.samples))
                    .font(theme.font(crate::TextRole::Detail))
                    .color(palette.text_muted),
            );
        });
    }

    ui.add_space(6.0);
    let graph_height = (height - 104.0).max(88.0);
    let (rect, _) = ui.allocate_exact_size(
        vec2(ui.available_width().max(1.0), graph_height),
        Sense::hover(),
    );
    ui.painter().rect(
        rect,
        radius::CONTROL,
        palette.well,
        Stroke::new(1.0, palette.border),
        StrokeKind::Inside,
    );

    let finite: Vec<f32> = metric
        .samples
        .iter()
        .copied()
        .filter(|value| value.is_finite())
        .collect();
    if finite.is_empty() {
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            "Waiting for samples",
            fonts::regular(theme.metrics.font_small),
            palette.text_muted,
        );
        return;
    }

    let mut low = finite.iter().copied().fold(f32::INFINITY, f32::min);
    let mut high = finite.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    for threshold in [metric.warning_at, metric.critical_at]
        .into_iter()
        .flatten()
    {
        if threshold.is_finite() {
            low = low.min(threshold);
            high = high.max(threshold);
        }
    }
    let padding = ((high - low).abs() * 0.12).max(0.5);
    low -= padding;
    high += padding;
    let span = (high - low).max(f32::EPSILON);
    let graph = rect.shrink2(vec2(12.0, 10.0));
    let to_y =
        |value: f32| graph.bottom() - ((value - low) / span).clamp(0.0, 1.0) * graph.height();

    for step in 1..4 {
        let y = graph.top() + graph.height() * step as f32 / 4.0;
        ui.painter().hline(
            graph.x_range(),
            y,
            Stroke::new(1.0, palette.border.gamma_multiply(0.7)),
        );
    }

    for (threshold, color) in [
        (metric.warning_at, palette.warning_text),
        (metric.critical_at, palette.danger_active),
    ] {
        if let Some(value) = threshold
            && value.is_finite()
            && value >= low
            && value <= high
        {
            let y = to_y(value);
            ui.painter()
                .hline(graph.x_range(), y, Stroke::new(1.0, color));
        }
    }

    let points = if finite.len() == 1 {
        vec![pos2(graph.left(), to_y(finite[0]))]
    } else {
        finite
            .iter()
            .enumerate()
            .map(|(index, value)| {
                let x = graph.left() + index as f32 / (finite.len() - 1) as f32 * graph.width();
                pos2(x, to_y(*value))
            })
            .collect()
    };
    if points.len() > 1 {
        ui.painter().add(egui::Shape::line(
            points.clone(),
            Stroke::new(2.0, palette.accent_text),
        ));
    }
    if let Some(last) = points.last() {
        ui.painter().circle_filled(*last, 3.5, palette.accent_text);
    }
}

fn stat(ui: &mut Ui, label: &str, value: f32, unit: &str, decimals: usize) {
    let palette = ui.theme().palette;
    ui.vertical(|ui| {
        ui.label(
            egui::RichText::new(label)
                .font(ui.theme().font(crate::TextRole::Detail))
                .color(palette.text_muted),
        );
        ui.label(
            egui::RichText::new(format!("{value:.decimals$} {unit}"))
                .font(fonts::mono(ui.theme().metrics.font_small))
                .color(palette.text),
        );
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_statistics_ignore_non_finite_samples() {
        let stats = profile_stats(&[2.0, f32::NAN, 4.0, f32::INFINITY, 6.0]).unwrap();
        assert_eq!(stats.current, 6.0);
        assert_eq!(stats.average, 4.0);
        assert_eq!(stats.peak, 6.0);
        assert_eq!(stats.minimum, 2.0);
        assert_eq!(stats.maximum, 6.0);
        assert_eq!(stats.samples, 3);
    }

    #[test]
    fn empty_profile_has_no_statistics() {
        assert!(profile_stats(&[]).is_none());
    }

    #[test]
    fn thresholds_map_current_values_to_semantic_states() {
        let normal = [2.0, 2.5];
        let warning = [2.0, 4.0];
        let critical = [2.0, 6.0];
        let empty = [f32::NAN, f32::INFINITY];
        assert_eq!(
            ProfileMetric::new("n", "Normal", "ms", &normal)
                .warning_at(3.0)
                .critical_at(5.0)
                .status(),
            ProfileStatus::Normal,
        );
        assert_eq!(
            ProfileMetric::new("w", "Warning", "ms", &warning)
                .warning_at(3.0)
                .critical_at(5.0)
                .status(),
            ProfileStatus::Warning,
        );
        assert_eq!(
            ProfileMetric::new("c", "Critical", "ms", &critical)
                .warning_at(3.0)
                .critical_at(5.0)
                .status(),
            ProfileStatus::Critical,
        );
        assert_eq!(
            ProfileMetric::new("e", "Empty", "ms", &empty).status(),
            ProfileStatus::Unavailable,
        );
    }
}
