//! A floating, stacked notification host for background editor work.
//!
//! Notifications are app-owned values: push a ToastMessage when a task starts
//! or completes, then call ToastHost::show every frame. The host expires,
//! stacks and dismisses messages without blocking the viewport.
//!
//! Example:
//! let mut toasts = Vec::new();
//! toasts.push(
//!     ToastMessage::new(1, "Export complete", "Oak.glb was written to exports/")
//!         .tone(ToastTone::Success),
//! );
//! ToastHost::new().show(ctx, &mut toasts);

use crate::theme::ThemeExt;
use crate::{Banner, BannerTone};
use egui::{Align2, Area, Context, Id, Order, vec2};
use std::time::Duration;

/// Semantic notification state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToastTone {
    #[default]
    Info,
    Success,
    Warning,
    Danger,
}

impl ToastTone {
    fn banner_tone(self) -> BannerTone {
        match self {
            Self::Info => BannerTone::Accent,
            Self::Success => BannerTone::Success,
            Self::Warning => BannerTone::Warning,
            Self::Danger => BannerTone::Danger,
        }
    }
}

/// One app-owned notification. IDs must be unique while the message is alive.
#[derive(Clone, Debug)]
pub struct ToastMessage {
    id: u64,
    title: String,
    message: String,
    tone: ToastTone,
    duration: Option<f64>,
    first_seen: Option<f64>,
}

impl ToastMessage {
    pub fn new(id: u64, title: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            id,
            title: title.into(),
            message: message.into(),
            tone: ToastTone::Info,
            duration: Some(5.0),
            first_seen: None,
        }
    }

    pub fn tone(mut self, tone: ToastTone) -> Self {
        self.tone = tone;
        self
    }

    /// Auto-dismiss after this many seconds. The default is five seconds.
    pub fn duration(mut self, seconds: f64) -> Self {
        self.duration = Some(seconds.max(0.1));
        self
    }

    /// Keep this notification until the user dismisses it.
    pub fn persistent(mut self) -> Self {
        self.duration = None;
        self
    }

    fn expired(&self, now: f64) -> bool {
        self.duration.is_some_and(|duration| {
            self.first_seen
                .is_some_and(|first_seen| now - first_seen >= duration)
        })
    }
}

/// Where the stack should appear relative to the app's content rectangle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ToastPlacement {
    TopRight,
    BottomLeft,
    #[default]
    BottomRight,
}

/// Result of displaying the toast stack.
#[derive(Default)]
pub struct ToastHostResponse {
    pub dismissed_ids: Vec<u64>,
    pub expired_ids: Vec<u64>,
    pub visible_count: usize,
}

/// Floating notification stack. Call show on every frame.
pub struct ToastHost {
    placement: ToastPlacement,
    width: f32,
    gap: f32,
    max_visible: usize,
}

impl ToastHost {
    pub fn new() -> Self {
        Self {
            placement: ToastPlacement::BottomRight,
            width: 360.0,
            gap: 6.0,
            max_visible: 4,
        }
    }

    pub fn placement(mut self, placement: ToastPlacement) -> Self {
        self.placement = placement;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width.clamp(240.0, 480.0);
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap.max(0.0);
        self
    }

    pub fn max_visible(mut self, count: usize) -> Self {
        self.max_visible = count.max(1);
        self
    }

    pub fn show(self, ctx: &Context, messages: &mut Vec<ToastMessage>) -> ToastHostResponse {
        let now = ctx.input(|input| input.time);
        for message in messages.iter_mut() {
            message.first_seen.get_or_insert(now);
        }

        let expired_ids: Vec<u64> = messages
            .iter()
            .filter(|message| message.expired(now))
            .map(|message| message.id)
            .collect();
        messages.retain(|message| !expired_ids.contains(&message.id));

        if messages.is_empty() {
            return ToastHostResponse {
                expired_ids,
                ..Default::default()
            };
        }

        if messages.iter().any(|message| message.duration.is_some()) {
            ctx.request_repaint_after(Duration::from_millis(100));
        }

        let first_visible = messages.len().saturating_sub(self.max_visible);
        let (anchor, offset) = match self.placement {
            ToastPlacement::TopRight => (Align2::RIGHT_TOP, vec2(-16.0, 16.0)),
            ToastPlacement::BottomLeft => (Align2::LEFT_BOTTOM, vec2(16.0, -16.0)),
            ToastPlacement::BottomRight => (Align2::RIGHT_BOTTOM, vec2(-16.0, -16.0)),
        };
        let mut dismissed_ids = Vec::new();
        let mut clear_all = false;

        Area::new(Id::unique(("opencodepers-toast-host", self.placement)))
            .order(Order::Foreground)
            .anchor(anchor, offset)
            .show(ctx, |ui| {
                ui.set_width(self.width);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = self.gap;
                    if first_visible > 0 {
                        let palette = ui.theme().palette;
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(format!("{first_visible} older notifications"))
                                    .color(palette.text_muted),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.button("Clear all").clicked() {
                                        clear_all = true;
                                    }
                                },
                            );
                        });
                    }
                    for message in messages.iter().skip(first_visible) {
                        let outcome = Banner::new(&message.message)
                            .title(&message.title)
                            .tone(message.tone.banner_tone())
                            .dismissible(true)
                            .show(ui);
                        if outcome.dismissed {
                            dismissed_ids.push(message.id);
                        }
                    }
                });
            });

        if clear_all {
            dismissed_ids.extend(messages.iter().map(|message| message.id));
            messages.clear();
        } else {
            messages.retain(|message| !dismissed_ids.contains(&message.id));
        }
        let visible_count = messages.len().saturating_sub(first_visible);
        ToastHostResponse {
            dismissed_ids,
            expired_ids,
            visible_count,
        }
    }
}

impl Default for ToastHost {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persistent_messages_do_not_expire() {
        let mut message = ToastMessage::new(1, "Saved", "Project saved").persistent();
        message.first_seen = Some(0.0);
        assert!(!message.expired(1000.0));
    }

    #[test]
    fn timed_messages_expire_after_their_duration() {
        let mut message = ToastMessage::new(1, "Baked", "Cache ready").duration(2.0);
        message.first_seen = Some(10.0);
        assert!(!message.expired(11.9));
        assert!(message.expired(12.0));
    }

    #[test]
    fn duration_is_never_zero_or_negative() {
        let message = ToastMessage::new(1, "Ready", "Done").duration(0.0);
        assert_eq!(message.duration, Some(0.1));
    }
}
