//! Reorderable, closeable editor tabs for multi-panel creative workspaces.
//!
//! Tab identity is stable and app-owned. The strip manages focus, ordering and
//! close requests; the app decides how to create or persist editor instances.
//!
//! Example:
//! let mut tabs = vec![
//!     EditorTab::new("viewport", "Viewport").icon(Icon::Cube),
//!     EditorTab::new("geometry", "Geometry").icon(Icon::Layers),
//!     EditorTab::new("materials", "Materials").icon(Icon::Leaf),
//! ];
//! let mut active = Some("viewport".to_owned());
//! let result = EditorTabBar::new(&mut tabs, &mut active).show(ui);
//! if result.add_clicked { open_editor_picker(); }
//! if let Some(key) = result.closed { close_editor(&key); }

use crate::fonts;
use crate::primitives::{focus_ring, key, own_arrows, state_fill};
use crate::theme::ThemeExt;
use crate::tokens::radius;
use crate::{Icon, IconButton};
use egui::{Key, PointerButton, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

/// App-owned information for one open editor tab.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditorTab {
    pub key: String,
    pub title: String,
    pub icon: Option<Icon>,
    pub closable: bool,
}

impl EditorTab {
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            icon: None,
            closable: true,
        }
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }
}

/// Events emitted by the editor tab strip.
pub struct EditorTabBarResponse {
    pub response: Response,
    pub active_key: Option<String>,
    pub active_changed: bool,
    pub closed: Option<String>,
    pub reordered: bool,
    pub add_clicked: bool,
}

/// Reorderable editor tabs with close and app-owned add actions.
pub struct EditorTabBar<'a> {
    tabs: &'a mut Vec<EditorTab>,
    active: &'a mut Option<String>,
    add_button: bool,
    min_tab_width: f32,
    max_tab_width: f32,
}

impl<'a> EditorTabBar<'a> {
    pub fn new(tabs: &'a mut Vec<EditorTab>, active: &'a mut Option<String>) -> Self {
        Self {
            tabs,
            active,
            add_button: true,
            min_tab_width: 92.0,
            max_tab_width: 220.0,
        }
    }

    pub fn add_button(mut self, visible: bool) -> Self {
        self.add_button = visible;
        self
    }

    pub fn tab_width(mut self, min: f32, max: f32) -> Self {
        self.min_tab_width = min.max(64.0);
        self.max_tab_width = max.max(self.min_tab_width);
        self
    }

    pub fn show(self, ui: &mut Ui) -> EditorTabBarResponse {
        let before_active = (*self.active).clone();
        if self
            .active
            .as_deref()
            .is_none_or(|active| !self.tabs.iter().any(|tab| tab.key == active))
        {
            *self.active = self.tabs.first().map(|tab| tab.key.clone());
        }

        let id = ui.next_auto_id();
        let drag_id = id.with("dragged-editor-tab");
        let mut dragged_key = ui.data(|data| data.get_temp::<String>(drag_id));
        let mut drop_index = None;
        let mut close_key = None;
        let mut add_clicked = false;
        let mut focus_target = None;
        let theme = ui.theme();
        let (palette, metrics) = (theme.palette, theme.metrics);

        let strip = ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 1.0;
            for (index, tab) in self.tabs.iter().enumerate() {
                let active = self.active.as_deref() == Some(tab.key.as_str());
                let title = ui.painter().layout_no_wrap(
                    tab.title.clone(),
                    if active {
                        fonts::semibold(metrics.font_small)
                    } else {
                        fonts::regular(metrics.font_small)
                    },
                    palette.text,
                );
                let icon_width = if tab.icon.is_some() {
                    metrics.icon + metrics.gap
                } else {
                    0.0
                };
                let close_width = if tab.closable {
                    metrics.control * 0.7 + metrics.gap * 0.5
                } else {
                    0.0
                };
                let tab_width = (title.size().x + metrics.pad * 2.0 + icon_width + close_width)
                    .clamp(self.min_tab_width, self.max_tab_width);
                let (rect, _) =
                    ui.allocate_exact_size(vec2(tab_width, metrics.control + 2.0), Sense::hover());
                let response = ui.interact(
                    rect,
                    id.with(("editor-tab", tab.key.as_str())),
                    Sense::click_and_drag(),
                );
                response.widget_info(|| {
                    egui::WidgetInfo::selected(Role::Tab, ui.is_enabled(), active, &tab.title)
                });
                own_arrows(ui, &response, false);

                if response.clicked() {
                    *self.active = Some(tab.key.clone());
                }
                if response.has_focus() {
                    if key(ui, Key::ArrowLeft) && index > 0 {
                        focus_target = Some(index - 1);
                    } else if key(ui, Key::ArrowRight) && index + 1 < self.tabs.len() {
                        focus_target = Some(index + 1);
                    } else if key(ui, Key::Home) {
                        focus_target = Some(0);
                    } else if key(ui, Key::End) {
                        focus_target = Some(self.tabs.len().saturating_sub(1));
                    }
                }

                if response.drag_started_by(PointerButton::Primary) {
                    dragged_key = Some(tab.key.clone());
                    ui.data_mut(|data| data.insert_temp(drag_id, tab.key.clone()));
                }
                if dragged_key
                    .as_deref()
                    .is_some_and(|dragged| dragged != tab.key)
                    && response.hovered()
                    && ui.ctx().pointer_hover_pos().is_some_and(|pointer| {
                        if pointer.x >= rect.center().x {
                            drop_index = Some(index + 1);
                        } else {
                            drop_index = Some(index);
                        }
                        true
                    })
                {
                    ui.painter().vline(
                        if drop_index == Some(index + 1) {
                            rect.right()
                        } else {
                            rect.left()
                        },
                        rect.y_range(),
                        Stroke::new(2.0, palette.accent_text),
                    );
                }

                let fill = if active {
                    palette.surface
                } else {
                    state_fill(
                        ui,
                        &response,
                        [
                            palette.control,
                            palette.control_hover,
                            palette.control_active,
                        ],
                    )
                };
                ui.painter().rect(
                    rect,
                    radius::CONTROL,
                    fill,
                    Stroke::new(1.0, palette.border),
                    StrokeKind::Inside,
                );

                let mut x = rect.left() + metrics.pad;
                if let Some(icon) = tab.icon {
                    icon.paint(
                        ui.painter(),
                        pos2(x + metrics.icon * 0.5, rect.center().y),
                        metrics.icon,
                        if active {
                            palette.text
                        } else {
                            palette.text_muted
                        },
                    );
                    x += icon_width;
                }
                let close_space = if tab.closable { close_width } else { 0.0 };
                let title_rect = rect
                    .with_min_x(x)
                    .with_max_x(rect.right() - metrics.pad - close_space);
                ui.painter().with_clip_rect(title_rect).galley(
                    pos2(x, rect.center().y - title.size().y * 0.5),
                    title,
                    if active {
                        palette.text
                    } else {
                        palette.text_muted
                    },
                );

                if tab.closable {
                    let close_rect = Rect::from_center_size(
                        pos2(
                            rect.right() - metrics.pad - metrics.icon * 0.5,
                            rect.center().y,
                        ),
                        vec2(metrics.control * 0.72, metrics.control * 0.72),
                    );
                    let close = ui.interact(
                        close_rect,
                        id.with(("close-editor-tab", tab.key.as_str())),
                        Sense::click(),
                    );
                    close.widget_info(|| {
                        egui::WidgetInfo::labeled(
                            Role::Button,
                            ui.is_enabled(),
                            format!("Close {}", tab.title),
                        )
                    });
                    if close.hovered() {
                        ui.painter().rect_filled(
                            close_rect,
                            radius::CONTROL,
                            palette.control_active,
                        );
                    }
                    Icon::Close.paint(
                        ui.painter(),
                        close_rect.center(),
                        metrics.icon * 0.7,
                        palette.text_muted,
                    );
                    focus_ring(ui, &close, close_rect);
                    if close.clicked() {
                        close_key = Some(tab.key.clone());
                    }
                }
                if active {
                    ui.painter().hline(
                        rect.x_range(),
                        rect.bottom() - 1.0,
                        Stroke::new(2.0, palette.accent_text),
                    );
                }
                focus_ring(ui, &response, rect.shrink(1.0));
            }

            if self.add_button {
                add_clicked = ui.add(IconButton::new(Icon::Plus, "Open editor")).clicked();
            }
        });

        if let Some(index) = focus_target {
            if let Some(tab) = self.tabs.get(index) {
                *self.active = Some(tab.key.clone());
                ui.memory_mut(|memory| {
                    memory.request_focus(id.with(("editor-tab", tab.key.as_str())));
                });
            }
        }

        let mut reordered = false;
        if let Some(source_key) = dragged_key.take() {
            let pointer_down = ui.input(|input| input.pointer.primary_down());
            if pointer_down {
                ui.data_mut(|data| data.insert_temp(drag_id, source_key));
            } else {
                if let Some(target) = drop_index {
                    if let Some(from) = self.tabs.iter().position(|tab| tab.key == source_key) {
                        let tab = self.tabs.remove(from);
                        let to = target.saturating_sub(usize::from(from < target));
                        let to = to.min(self.tabs.len());
                        self.tabs.insert(to, tab);
                        reordered = from != to;
                    }
                }
                ui.data_mut(|data| data.remove::<String>(drag_id));
            }
        }

        if let Some(closed_key) = close_key.as_deref() {
            if let Some(index) = self.tabs.iter().position(|tab| tab.key == closed_key) {
                self.tabs.remove(index);
                if self.active.as_deref() == Some(closed_key) {
                    *self.active = self
                        .tabs
                        .get(index.min(self.tabs.len().saturating_sub(1)))
                        .map(|tab| tab.key.clone());
                }
            }
        }

        let response = strip.response;
        let active_changed = *self.active != before_active;
        let mut response = response;
        if active_changed || reordered || close_key.is_some() {
            response.mark_changed();
        }
        EditorTabBarResponse {
            response,
            active_key: (*self.active).clone(),
            active_changed,
            closed: close_key,
            reordered,
            add_clicked,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target_index(from: usize, target: usize, len: usize) -> usize {
        target
            .saturating_sub(usize::from(from < target))
            .min(len - 1)
    }

    #[test]
    fn move_target_accounts_for_removal_before_insertion() {
        assert_eq!(target_index(0, 2, 3), 1);
        assert_eq!(target_index(2, 0, 3), 0);
        assert_eq!(target_index(1, 1, 3), 1);
    }
}
