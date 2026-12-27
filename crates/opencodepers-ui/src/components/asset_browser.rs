//! Searchable asset browser with list and thumbnail-grid views.
//!
//! Assets and thumbnails are app-owned. The browser handles filtering, sorting,
//! presentation and selection; importing or dragging an asset is the app's job.
//!
//! Example:
//! let assets = [
//!     AssetItem::new("oak_mesh", "English Oak", "Mesh")
//!         .detail("12,480 vertices")
//!         .icon(Icon::Cube),
//!     AssetItem::new("oak_bark", "Oak Bark", "Material")
//!         .detail("2K · PBR")
//!         .icon(Icon::Leaf),
//! ];
//! AssetBrowser::new(&assets, &mut query, &mut selected, &mut view)
//!     .sort_by(AssetSort::Name)
//!     .show(ui);

use crate::fonts;
use crate::primitives::{focus_ring, state_fill};
use crate::theme::ThemeExt;
use crate::tokens::radius;
use crate::{Icon, IconButton, ListRow, TextInput};
use egui::{Align2, Color32, Response, Role, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

/// List or thumbnail-grid presentation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AssetView {
    List,
    #[default]
    Grid,
}

/// Sort order for visible assets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AssetSort {
    #[default]
    Name,
    Kind,
}

/// App-owned asset metadata presented by AssetBrowser.
#[derive(Clone, Copy, Debug)]
pub struct AssetItem<'a> {
    key: &'a str,
    name: &'a str,
    kind: &'a str,
    detail: Option<&'a str>,
    icon: Icon,
    thumbnail: Option<&'a egui::TextureHandle>,
}

impl<'a> AssetItem<'a> {
    pub fn new(key: &'a str, name: &'a str, kind: &'a str) -> Self {
        Self {
            key,
            name,
            kind,
            detail: None,
            icon: Icon::Cube,
            thumbnail: None,
        }
    }

    pub fn detail(mut self, detail: &'a str) -> Self {
        self.detail = Some(detail);
        self
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = icon;
        self
    }

    pub fn thumbnail(mut self, texture: &'a egui::TextureHandle) -> Self {
        self.thumbnail = Some(texture);
        self
    }
}

fn matches_asset(item: &AssetItem<'_>, query: &str) -> bool {
    query.is_empty()
        || item.name.to_lowercase().contains(query)
        || item.kind.to_lowercase().contains(query)
        || item.key.to_lowercase().contains(query)
        || item
            .detail
            .is_some_and(|detail| detail.to_lowercase().contains(query))
}

/// Result of drawing the asset browser.
pub struct AssetBrowserResponse {
    pub response: Response,
    pub selection_changed: bool,
    pub selected_key: Option<String>,
    pub visible_count: usize,
}

/// A reusable searchable asset list/grid. The app owns asset data and actions.
pub struct AssetBrowser<'a> {
    items: &'a [AssetItem<'a>],
    query: &'a mut String,
    selected: &'a mut Option<String>,
    view: &'a mut AssetView,
    sort: AssetSort,
    columns: usize,
    max_height: Option<f32>,
}

impl<'a> AssetBrowser<'a> {
    pub fn new(
        items: &'a [AssetItem<'a>],
        query: &'a mut String,
        selected: &'a mut Option<String>,
        view: &'a mut AssetView,
    ) -> Self {
        Self {
            items,
            query,
            selected,
            view,
            sort: AssetSort::Name,
            columns: 4,
            max_height: None,
        }
    }

    pub fn sort_by(mut self, sort: AssetSort) -> Self {
        self.sort = sort;
        self
    }

    pub fn columns(mut self, columns: usize) -> Self {
        self.columns = columns.clamp(2, 8);
        self
    }

    pub fn max_height(mut self, height: f32) -> Self {
        self.max_height = Some(height.max(80.0));
        self
    }

    pub fn show(self, ui: &mut Ui) -> AssetBrowserResponse {
        let before = (*self.selected).clone();
        let browser_id = ui.next_auto_id();
        let theme = ui.theme();
        let metrics = theme.metrics;

        let search = ui.horizontal(|ui| {
            let controls = metrics.control * 2.0 + ui.spacing().item_spacing.x * 2.0;
            let width = (ui.available_width() - controls).max(metrics.control * 2.0);
            ui.add(
                TextInput::search(self.query)
                    .label("Search assets")
                    .hint("Filter by name, type or metadata")
                    .width(width),
            );
            if ui
                .add(
                    IconButton::new(Icon::Layers, "List view")
                        .selected(*self.view == AssetView::List),
                )
                .clicked()
            {
                *self.view = AssetView::List;
            }
            if ui
                .add(
                    IconButton::new(Icon::Grid, "Grid view")
                        .selected(*self.view == AssetView::Grid),
                )
                .clicked()
            {
                *self.view = AssetView::Grid;
            }
        });

        let query = self.query.trim().to_lowercase();
        let mut visible: Vec<&AssetItem<'_>> = self
            .items
            .iter()
            .filter(|item| matches_asset(item, &query))
            .collect();
        match self.sort {
            AssetSort::Name => visible.sort_by(|a, b| {
                a.name
                    .to_lowercase()
                    .cmp(&b.name.to_lowercase())
                    .then_with(|| a.key.cmp(b.key))
            }),
            AssetSort::Kind => visible.sort_by(|a, b| {
                a.kind
                    .to_lowercase()
                    .cmp(&b.kind.to_lowercase())
                    .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            }),
        }

        let mut response = ui
            .vertical(|ui| {
                ui.separator();
                let mut body = egui::ScrollArea::vertical()
                    .id_salt(browser_id.with("assets"))
                    .auto_shrink([false, false]);
                if let Some(max_height) = self.max_height {
                    body = body.max_height(max_height);
                }
                body.show(ui, |ui| {
                    if visible.is_empty() {
                        ui.add_space(14.0);
                        ui.centered_and_justified(|ui| {
                            ui.label(
                                egui::RichText::new("No matching assets")
                                    .color(ui.theme().palette.text_muted),
                            );
                        });
                        return;
                    }

                    match *self.view {
                        AssetView::List => {
                            for item in &visible {
                                let detail = item.detail.map_or_else(
                                    || item.kind.to_owned(),
                                    |value| format!("{} · {}", item.kind, value),
                                );
                                let row = ui.add(
                                    ListRow::new(item.name)
                                        .icon(item.icon)
                                        .detail(&detail)
                                        .selected(self.selected.as_deref() == Some(item.key)),
                                );
                                if row.clicked() {
                                    *self.selected = Some(item.key.to_owned());
                                }
                            }
                        }
                        AssetView::Grid => {
                            let columns = self.columns;
                            let available = ui.available_width().max(1.0);
                            let gap = ui.spacing().item_spacing.x;
                            let tile_width = ((available - gap * (columns - 1) as f32)
                                / columns as f32)
                                .max(76.0);
                            let tile_height = 142.0;
                            let palette = ui.theme().palette;
                            let metrics = ui.theme().metrics;
                            egui::Grid::new(browser_id.with("asset-grid"))
                                .num_columns(columns)
                                .spacing(vec2(gap, gap))
                                .show(ui, |ui| {
                                    for (index, item) in visible.iter().enumerate() {
                                        let (rect, tile_response) = ui.allocate_exact_size(
                                            vec2(tile_width, tile_height),
                                            Sense::click(),
                                        );
                                        tile_response.widget_info(|| {
                                            egui::WidgetInfo::selected(
                                                Role::ListBoxOption,
                                                ui.is_enabled(),
                                                self.selected.as_deref() == Some(item.key),
                                                item.name,
                                            )
                                        });
                                        let selected = self.selected.as_deref() == Some(item.key);
                                        let fill = if selected {
                                            palette.accent_soft
                                        } else {
                                            state_fill(
                                                ui,
                                                &tile_response,
                                                [
                                                    palette.surface,
                                                    palette.control_hover,
                                                    palette.control_active,
                                                ],
                                            )
                                        };
                                        ui.painter().rect(
                                            rect,
                                            radius::CONTROL,
                                            fill,
                                            Stroke::new(
                                                1.0,
                                                if selected {
                                                    palette.accent_text
                                                } else {
                                                    palette.border
                                                },
                                            ),
                                            StrokeKind::Inside,
                                        );

                                        let thumb_rect = egui::Rect::from_min_size(
                                            pos2(rect.left() + 7.0, rect.top() + 7.0),
                                            vec2(tile_width - 14.0, 82.0),
                                        );
                                        if let Some(texture) = item.thumbnail {
                                            ui.painter().image(
                                                texture.id(),
                                                thumb_rect,
                                                egui::Rect::from_min_max(
                                                    pos2(0.0, 0.0),
                                                    pos2(1.0, 1.0),
                                                ),
                                                Color32::WHITE,
                                            );
                                        } else {
                                            ui.painter().rect_filled(
                                                thumb_rect,
                                                radius::CONTROL,
                                                palette.well,
                                            );
                                            item.icon.paint(
                                                ui.painter(),
                                                thumb_rect.center(),
                                                metrics.icon * 1.8,
                                                palette.text_muted,
                                            );
                                        }

                                        let name = ui.painter().layout(
                                            item.name.to_owned(),
                                            fonts::semibold(metrics.font_small),
                                            palette.text,
                                            tile_width - 14.0,
                                        );
                                        ui.painter().galley(
                                            pos2(rect.left() + 7.0, thumb_rect.bottom() + 5.0),
                                            name,
                                            palette.text,
                                        );
                                        let detail = item.detail.map_or_else(
                                            || item.kind.to_owned(),
                                            |value| format!("{} · {}", item.kind, value),
                                        );
                                        ui.painter()
                                            .with_clip_rect(rect.shrink(5.0))
                                            .text(
                                                pos2(rect.left() + 7.0, rect.bottom() - 8.0),
                                                Align2::LEFT_BOTTOM,
                                                &detail,
                                                fonts::regular(metrics.font_small - 1.0),
                                                palette.text_muted,
                                            );
                                        focus_ring(ui, &tile_response, rect.shrink(1.0));
                                        if tile_response.clicked() {
                                            *self.selected = Some(item.key.to_owned());
                                        }
                                        if (index + 1) % columns == 0 {
                                            ui.end_row();
                                        }
                                    }
                                    if !visible.len().is_multiple_of(columns) {
                                        ui.end_row();
                                    }
                                });
                        }
                    }
                });
            })
            .response;
        let selection_changed = *self.selected != before;
        if selection_changed {
            response.mark_changed();
        }
        response = search.response.union(response);
        AssetBrowserResponse {
            response,
            selection_changed,
            selected_key: (*self.selected).clone(),
            visible_count: visible.len(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asset_search_matches_name_kind_key_and_detail() {
        let item = AssetItem::new("oak_bark_2k", "Oak Bark", "Material").detail("2K · PBR");
        assert!(matches_asset(&item, "oak"));
        assert!(matches_asset(&item, "material"));
        assert!(matches_asset(&item, "oak_bark"));
        assert!(matches_asset(&item, "pbr"));
        assert!(!matches_asset(&item, "metal"));
    }
}
