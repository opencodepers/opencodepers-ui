//! A compact, sortable and virtualised data table for technical editors.
//!
//! Rows use stable keys for selection. Sortable headers keep the current sort
//! state in egui memory; only visible rows are painted when the table scrolls.
//!
//! Example:
//! let columns = [
//!     TableColumn::new("Name").width(180.0),
//!     TableColumn::new("Vertices").align(egui::Align::Max),
//! ];
//! let rows = [
//!     TableRow::new("oak", &["Oak mesh", "12,480"]),
//!     TableRow::new("pine", &["Pine mesh", "8,120"]),
//! ];
//! DataTable::new(&columns, &rows, &mut selected).show(ui);

use crate::fonts;
use crate::primitives::{focus_ring, key, own_arrows, state_fill};
use crate::theme::ThemeExt;
use crate::tokens::{mix, radius};
use egui::{Align, Align2, Id, Key, Rect, Response, Role, Sense, Ui, pos2, vec2};

/// A column definition. Widths are logical points; unspecified columns share
/// the remaining width evenly.
#[derive(Clone, Copy, Debug)]
pub struct TableColumn<'a> {
    label: &'a str,
    width: Option<f32>,
    align: Align,
    sortable: bool,
}

impl<'a> TableColumn<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            width: None,
            align: Align::Min,
            sortable: true,
        }
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(32.0));
        self
    }

    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    pub fn sortable(mut self, sortable: bool) -> Self {
        self.sortable = sortable;
        self
    }
}

/// One table row. The values correspond to the supplied columns.
#[derive(Clone, Copy, Debug)]
pub struct TableRow<'a> {
    key: &'a str,
    cells: &'a [&'a str],
}

impl<'a> TableRow<'a> {
    pub fn new(key: &'a str, cells: &'a [&'a str]) -> Self {
        Self { key, cells }
    }
}

/// A sortable, selectable table. The body is virtualised through egui's
/// show_rows API so large lists do not paint every row on each frame.
pub struct DataTable<'a> {
    columns: &'a [TableColumn<'a>],
    rows: &'a [TableRow<'a>],
    selected: &'a mut Option<String>,
    max_height: Option<f32>,
    row_height: Option<f32>,
    empty_label: &'a str,
}

impl<'a> DataTable<'a> {
    pub fn new(
        columns: &'a [TableColumn<'a>],
        rows: &'a [TableRow<'a>],
        selected: &'a mut Option<String>,
    ) -> Self {
        Self {
            columns,
            rows,
            selected,
            max_height: None,
            row_height: None,
            empty_label: "No rows to display",
        }
    }

    pub fn max_height(mut self, height: f32) -> Self {
        self.max_height = Some(height.max(40.0));
        self
    }

    pub fn row_height(mut self, height: f32) -> Self {
        self.row_height = Some(height.max(16.0));
        self
    }

    pub fn empty_label(mut self, label: &'a str) -> Self {
        self.empty_label = label;
        self
    }

    fn widths(&self, available: f32) -> Vec<f32> {
        if self.columns.is_empty() {
            return Vec::new();
        }
        let fixed: f32 = self.columns.iter().filter_map(|c| c.width).sum();
        let flexible = self.columns.iter().filter(|c| c.width.is_none()).count();
        let remaining = (available - fixed).max(0.0);
        let flexible_width = if flexible == 0 {
            0.0
        } else {
            remaining / flexible as f32
        };
        let mut widths: Vec<f32> = self
            .columns
            .iter()
            .map(|c| c.width.unwrap_or(flexible_width).max(32.0))
            .collect();
        let total: f32 = widths.iter().sum();
        if total > available && available > 0.0 {
            let scale = available / total;
            for width in &mut widths {
                *width *= scale;
            }
        }
        widths
    }

    /// Draw the table and return a response marked changed when selection or
    /// sort order changes.
    pub fn show(self, ui: &mut Ui) -> Response {
        let theme = ui.theme();
        let (p, m) = (theme.palette, theme.metrics);
        let before_selection = (*self.selected).clone();
        let table_id = ui.next_auto_id();
        let sort_id = table_id.with("sort");
        let mut sort = ui
            .data(|data| data.get_temp::<(usize, bool)>(sort_id))
            .unwrap_or((usize::MAX, true));
        let width = ui.available_width().max(1.0);
        let widths = self.widths(width);
        let row_height = self.row_height.unwrap_or(m.control + 2.0);
        let mut sort_changed = false;
        let mut focus_target: Option<Id> = None;
        let mut response = ui
            .vertical(|ui| {
                egui::Frame::new()
                    .fill(p.surface)
                    .stroke(egui::Stroke::new(1.0, p.border))
                    .corner_radius(radius::CONTROL)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 0.0;
                            for (index, column) in self.columns.iter().enumerate() {
                                let cell_width = widths[index];
                                let (rect, _) = ui.allocate_exact_size(
                                    vec2(cell_width, m.control),
                                    Sense::hover(),
                                );
                                let sense = if column.sortable {
                                    Sense::click()
                                } else {
                                    Sense::hover()
                                };
                                let button =
                                    ui.interact(rect, table_id.with(("heading", index)), sense);
                                button.widget_info(|| {
                                    egui::WidgetInfo::labeled(
                                        Role::Button,
                                        ui.is_enabled(),
                                        column.label,
                                    )
                                });
                                if button.clicked() && column.sortable {
                                    if sort.0 == index {
                                        sort.1 = !sort.1;
                                    } else {
                                        sort = (index, true);
                                    }
                                    sort_changed = true;
                                }
                                ui.painter().rect_filled(rect, 0, p.control);
                                let marker = if sort.0 == index {
                                    if sort.1 { "  ↑" } else { "  ↓" }
                                } else {
                                    ""
                                };
                                let label = format!("{}{}", column.label, marker);
                                let text_align = match column.align {
                                    Align::Min => Align2::LEFT_CENTER,
                                    Align::Center => Align2::CENTER_CENTER,
                                    Align::Max => Align2::RIGHT_CENTER,
                                };
                                let x = match column.align {
                                    Align::Min => rect.left() + m.pad,
                                    Align::Center => rect.center().x,
                                    Align::Max => rect.right() - m.pad,
                                };
                                ui.painter().text(
                                    pos2(x, rect.center().y),
                                    text_align,
                                    label,
                                    fonts::semibold(m.font_small),
                                    p.text_muted,
                                );
                                if button.hovered() {
                                    ui.painter().rect_filled(
                                        rect.shrink(1.0),
                                        radius::CONTROL,
                                        p.control_hover.gamma_multiply(0.35),
                                    );
                                }
                                ui.painter().vline(
                                    rect.right(),
                                    rect.y_range(),
                                    egui::Stroke::new(1.0, p.border),
                                );
                            }
                        });
                        ui.painter().hline(
                            ui.min_rect().x_range(),
                            ui.min_rect().bottom(),
                            egui::Stroke::new(1.0, p.border),
                        );
                        let mut indices: Vec<usize> = (0..self.rows.len()).collect();
                        if sort.0 < self.columns.len() {
                            let column = sort.0;
                            indices.sort_by(|a, b| {
                                let left = self.rows[*a].cells.get(column).copied().unwrap_or("");
                                let right = self.rows[*b].cells.get(column).copied().unwrap_or("");
                                let order = compare_cell_values(left, right);
                                if sort.1 { order } else { order.reverse() }
                            });
                        }
                        let mut body = egui::ScrollArea::vertical()
                            .auto_shrink([false, false])
                            .id_salt(table_id.with("rows"));
                        if let Some(max_height) = self.max_height {
                            body = body.max_height(max_height);
                        }
                        body.show_rows(ui, row_height, indices.len(), |ui, visible| {
                            ui.set_width(width);
                            for row_index in visible {
                                let data_index = indices[row_index];
                                let row = &self.rows[data_index];
                                let selected = self.selected.as_deref() == Some(row.key);
                                let (rect, _) =
                                    ui.allocate_exact_size(vec2(width, row_height), Sense::hover());
                                let row_response = ui.interact(
                                    rect,
                                    table_id.with(("row", row.key)),
                                    Sense::click(),
                                );
                                row_response.widget_info(|| {
                                    egui::WidgetInfo::selected(
                                        Role::ListBoxOption,
                                        ui.is_enabled(),
                                        selected,
                                        row.key,
                                    )
                                });
                                if row_response.clicked() {
                                    *self.selected = Some(row.key.to_owned());
                                }
                                let selected = self.selected.as_deref() == Some(row.key);
                                if ui.is_rect_visible(rect) {
                                    let rest = if row_index % 2 == 0 {
                                        p.surface
                                    } else {
                                        mix(p.surface, p.well, 0.24)
                                    };
                                    let fill = if selected {
                                        p.accent_soft
                                    } else {
                                        state_fill(
                                            ui,
                                            &row_response,
                                            [rest, p.control_hover, p.control_active],
                                        )
                                    };
                                    ui.painter().rect_filled(rect, 0, fill);
                                    for (column_index, column) in self.columns.iter().enumerate() {
                                        let cell =
                                            row.cells.get(column_index).copied().unwrap_or("");
                                        let cell_rect = Rect::from_min_size(
                                            pos2(widths[..column_index].iter().sum(), rect.top()),
                                            vec2(widths[column_index], rect.height()),
                                        );
                                        let (x, align) = match column.align {
                                            Align::Min => {
                                                (cell_rect.left() + m.pad, Align2::LEFT_CENTER)
                                            }
                                            Align::Center => {
                                                (cell_rect.center().x, Align2::CENTER_CENTER)
                                            }
                                            Align::Max => {
                                                (cell_rect.right() - m.pad, Align2::RIGHT_CENTER)
                                            }
                                        };
                                        ui.painter().with_clip_rect(cell_rect.shrink(2.0)).text(
                                            pos2(x, cell_rect.center().y),
                                            align,
                                            cell,
                                            theme.font(crate::TextRole::Body),
                                            if selected { p.text } else { p.text_muted },
                                        );
                                        ui.painter().vline(
                                            cell_rect.right(),
                                            cell_rect.y_range(),
                                            egui::Stroke::new(1.0, p.border.gamma_multiply(0.55)),
                                        );
                                    }
                                    ui.painter().hline(
                                        rect.x_range(),
                                        rect.bottom(),
                                        egui::Stroke::new(1.0, p.border.gamma_multiply(0.7)),
                                    );
                                    focus_ring(ui, &row_response, rect.shrink(1.0));
                                }
                            }
                        });
                    });
            })
            .response;
        if sort_changed {
            ui.data_mut(|data| data.insert_temp(sort_id, sort));
            response.mark_changed();
        }
        if *self.selected != before_selection {
            response.mark_changed();
        }
        response
    }
}

fn compare_cell_values(left: &str, right: &str) -> std::cmp::Ordering {
    let number = |value: &str| {
        value
            .trim()
            .replace(',', "")
            .replace('_', "")
            .parse::<f64>()
            .ok()
            .filter(|value| value.is_finite())
    };
    match (number(left), number(right)) {
        (Some(left), Some(right)) => left.total_cmp(&right),
        _ => left.to_lowercase().cmp(&right.to_lowercase()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_sort_compares_numeric_cells_numerically() {
        assert_eq!(compare_cell_values("8,120", "12,480"), std::cmp::Ordering::Less);
        assert_eq!(compare_cell_values("1.25", "0.5"), std::cmp::Ordering::Greater);
    }

    #[test]
    fn table_sort_falls_back_to_case_insensitive_text() {
        assert_eq!(compare_cell_values("Oak", "pine"), std::cmp::Ordering::Less);
        assert_eq!(compare_cell_values("MESH", "mesh"), std::cmp::Ordering::Equal);
    }
}
