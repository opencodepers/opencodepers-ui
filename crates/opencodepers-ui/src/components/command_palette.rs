//! Searchable command launcher for editor actions, tools and workspace commands.
//!
//! The app owns the open flag and executes the returned command key. This
//! keeps command effects outside the UI library.
//!
//! Example:
//! let commands = [
//!     CommandItem::new("file.save", "Save project")
//!         .category("File")
//!         .shortcut("Ctrl+S"),
//!     CommandItem::new("view.grid", "Toggle ground grid")
//!         .category("Viewport")
//!         .shortcut("Shift+H"),
//! ];
//! if let Some(command) = CommandPalette::new(&commands, &mut query, &mut selected)
//!     .show(ctx, &mut palette_open)
//! {
//!     run_command(&command);
//! }

use crate::primitives::{key, own_arrows};
use crate::theme::ThemeExt;
use crate::{Icon, ListRow, Modal, TextInput};
use egui::{Context, Key};

/// One searchable action. The key is returned to the app when it is chosen.
#[derive(Clone, Copy, Debug)]
pub struct CommandItem<'a> {
    key: &'a str,
    label: &'a str,
    description: Option<&'a str>,
    category: Option<&'a str>,
    shortcut: Option<&'a str>,
    icon: Option<Icon>,
    enabled: bool,
}

impl<'a> CommandItem<'a> {
    pub fn new(key: &'a str, label: &'a str) -> Self {
        Self {
            key,
            label,
            description: None,
            category: None,
            shortcut: None,
            icon: None,
            enabled: true,
        }
    }

    pub fn description(mut self, description: &'a str) -> Self {
        self.description = Some(description);
        self
    }

    pub fn category(mut self, category: &'a str) -> Self {
        self.category = Some(category);
        self
    }

    pub fn shortcut(mut self, shortcut: &'a str) -> Self {
        self.shortcut = Some(shortcut);
        self
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

fn matches_command(item: &CommandItem<'_>, needle: &str) -> bool {
    needle.is_empty()
        || item.label.to_lowercase().contains(needle)
        || item.key.to_lowercase().contains(needle)
        || item
            .description
            .is_some_and(|value| value.to_lowercase().contains(needle))
        || item
            .category
            .is_some_and(|value| value.to_lowercase().contains(needle))
}

fn next_enabled_index(
    items: &[&CommandItem<'_>],
    from: Option<usize>,
    direction: isize,
) -> Option<usize> {
    if direction == 0 {
        return None;
    }
    let mut index = from.map_or(
        if direction > 0 {
            -1
        } else {
            items.len() as isize
        },
        |i| i as isize,
    );
    loop {
        index += direction;
        if index < 0 || index >= items.len() as isize {
            return None;
        }
        if items[index as usize].enabled {
            return Some(index as usize);
        }
    }
}

/// A modal launcher with filtered, keyboard-navigable commands.
pub struct CommandPalette<'a> {
    items: &'a [CommandItem<'a>],
    query: &'a mut String,
    selected: &'a mut Option<String>,
    width: f32,
}

impl<'a> CommandPalette<'a> {
    pub fn new(
        items: &'a [CommandItem<'a>],
        query: &'a mut String,
        selected: &'a mut Option<String>,
    ) -> Self {
        Self {
            items,
            query,
            selected,
            width: 560.0,
        }
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(320.0);
        self
    }

    /// Show while open is true. Returns the command key when activated.
    pub fn show(self, ctx: &Context, open: &mut bool) -> Option<String> {
        if !*open {
            return None;
        }

        let Self {
            items,
            query,
            selected,
            width,
        } = self;
        let mut activated = None;
        let modal = Modal::new("Command palette")
            .id("opencodepers-command-palette")
            .width(width)
            .show(ctx, |ui| {
                let search = ui.add(
                    TextInput::search(query)
                        .label("Search commands")
                        .hint("Search actions, tools and panels…"),
                );
                ui.add_space(4.0);

                let needle = query.trim().to_lowercase();
                let filtered: Vec<&CommandItem<'_>> = items
                    .iter()
                    .filter(|item| matches_command(item, &needle))
                    .collect();

                if !filtered
                    .iter()
                    .any(|item| item.enabled && Some(item.key) == selected.as_deref())
                {
                    *selected = filtered
                        .iter()
                        .find(|item| item.enabled)
                        .map(|item| item.key.to_owned());
                }

                let mut row_responses = Vec::with_capacity(filtered.len());
                let mut last_category: Option<&str> = None;
                egui::ScrollArea::vertical()
                    .max_height(360.0)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for item in &filtered {
                            if let Some(category) = item.category
                                && last_category != Some(category)
                            {
                                ui.add_space(4.0);
                                ui.label(
                                    egui::RichText::new(category.to_uppercase())
                                        .font(ui.theme().font(crate::TextRole::Detail))
                                        .color(ui.theme().palette.text_muted),
                                );
                                last_category = Some(category);
                            }

                            let mut row = ui.add_enabled(
                                item.enabled,
                                ListRow::new(item.label)
                                    .icon(item.icon.unwrap_or(Icon::Play))
                                    .detail(item.shortcut.unwrap_or(""))
                                    .selected(Some(item.key) == selected.as_deref()),
                            );
                            if let Some(description) = item.description {
                                row = row.on_hover_text(description);
                            }
                            if row.clicked() && item.enabled {
                                activated = Some(item.key.to_owned());
                            }
                            own_arrows(ui, &row, false);
                            row_responses.push((item, row));
                        }
                    });

                if filtered.is_empty() {
                    ui.add_space(12.0);
                    ui.centered_and_justified(|ui| {
                        ui.label(
                            egui::RichText::new("No matching commands")
                                .color(ui.theme().palette.text_muted),
                        );
                    });
                }

                let focused = row_responses
                    .iter()
                    .position(|(_, response)| response.has_focus());
                let mut focus_target = None;
                if search.has_focus() && key(ui, Key::Enter) {
                    if let Some(item) = filtered
                        .iter()
                        .find(|item| item.enabled && Some(item.key) == selected.as_deref())
                    {
                        activated = Some(item.key.to_owned());
                    }
                } else if search.has_focus() && key(ui, Key::ArrowDown) {
                    if let Some(index) = next_enabled_index(&filtered, None, 1) {
                        focus_target = Some(row_responses[index].1.id);
                        *selected = Some(row_responses[index].0.key.to_owned());
                    }
                } else if let Some(index) = focused {
                    *selected = Some(row_responses[index].0.key.to_owned());
                    if key(ui, Key::ArrowDown) {
                        if let Some(next) = next_enabled_index(&filtered, Some(index), 1) {
                            focus_target = Some(row_responses[next].1.id);
                            *selected = Some(row_responses[next].0.key.to_owned());
                        }
                    } else if key(ui, Key::ArrowUp) {
                        if let Some(previous) = next_enabled_index(&filtered, Some(index), -1) {
                            focus_target = Some(row_responses[previous].1.id);
                            *selected = Some(row_responses[previous].0.key.to_owned());
                        } else {
                            focus_target = Some(search.id);
                        }
                    } else if key(ui, Key::Enter) {
                        let item = row_responses[index].0;
                        if item.enabled {
                            activated = Some(item.key.to_owned());
                        }
                    }
                }
                if let Some(target) = focus_target {
                    ui.memory_mut(|memory| memory.request_focus(target));
                }

                ui.separator();
                ui.horizontal(|ui| {
                    let p = ui.theme().palette;
                    let detail = ui.theme().font(crate::TextRole::Detail);
                    ui.label(
                        egui::RichText::new("↑ ↓ Navigate")
                            .font(detail.clone())
                            .color(p.text_muted),
                    );
                    ui.label(
                        egui::RichText::new("Enter Run")
                            .font(detail.clone())
                            .color(p.text_muted),
                    );
                    ui.label(
                        egui::RichText::new("Esc Close")
                            .font(detail)
                            .color(p.text_muted),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(format!("{} commands", filtered.len()))
                                .color(p.text_faint),
                        );
                    });
                });
            });

        if modal.should_close || activated.is_some() {
            *open = false;
            query.clear();
            *selected = None;
        }
        activated
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_search_matches_label_key_description_and_category() {
        let item = CommandItem::new("viewport.toggle_grid", "Toggle ground grid")
            .description("Show or hide the viewport grid")
            .category("Viewport");
        assert!(matches_command(&item, "ground"));
        assert!(matches_command(&item, "toggle_grid"));
        assert!(matches_command(&item, "hide the viewport"));
        assert!(matches_command(&item, "view"));
        assert!(matches_command(&item, ""));
        assert!(!matches_command(&item, "render"));
    }

    #[test]
    fn navigation_skips_disabled_items_and_stops_at_ends() {
        let items = [
            CommandItem::new("one", "One"),
            CommandItem::new("two", "Two").enabled(false),
            CommandItem::new("three", "Three"),
        ];
        let refs = items.iter().collect::<Vec<_>>();
        assert_eq!(next_enabled_index(&refs, None, 1), Some(0));
        assert_eq!(next_enabled_index(&refs, Some(0), 1), Some(2));
        assert_eq!(next_enabled_index(&refs, Some(2), 1), None);
        assert_eq!(next_enabled_index(&refs, Some(2), -1), Some(0));
        assert_eq!(next_enabled_index(&refs, Some(0), -1), None);
    }
}
