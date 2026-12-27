//! A compact, sortable and virtualised data table for technical editors.
//!
//! Rows use stable keys for selection. Sortable headers preserve their state
//! per table instance. The body uses egui row virtualisation for large lists.

use crate::primitives::{focus_ring, key, own_arrows, state_fill};
use crate::theme::ThemeExt;
use crate::tokens::{mix, radius};
use crate::{BadgeTone, ContextMenu, TextInput, fonts};
use egui::{Align, Align2, Id, Key, Rect, Response, Role, Sense, Stroke, Ui, pos2, vec2};

#[derive(Clone, Copy, Debug)]
pub struct TableColumn<'a> {
    label: &'a str,
    width: Option<f32>,
    align: Align,
    sortable: bool,
    visible: bool,
}

impl<'a> TableColumn<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            width: None,
            align: Align::Min,
            sortable: true,
            visible: true,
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
    /// Include or hide this column without changing the row's cell data.
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }
}

/// A typed cell value. Use a display string when numbers need units or
/// application-specific formatting.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TableCell<'a> {
    Text(&'a str),
    Number {
        value: f64,
        display: Option<&'a str>,
    },
    Boolean(bool),
    Badge {
        label: &'a str,
        tone: BadgeTone,
    },
}

impl<'a> TableCell<'a> {
    pub fn text(value: &'a str) -> Self {
        Self::Text(value)
    }

    pub fn number(value: f64) -> Self {
        Self::Number {
            value,
            display: None,
        }
    }

    pub fn formatted_number(value: f64, display: &'a str) -> Self {
        Self::Number {
            value,
            display: Some(display),
        }
    }

    pub fn boolean(value: bool) -> Self {
        Self::Boolean(value)
    }

    pub fn badge(label: &'a str, tone: BadgeTone) -> Self {
        Self::Badge { label, tone }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct TableRow<'a> {
    key: &'a str,
    cells: &'a [&'a str],
    typed_cells: Option<&'a [TableCell<'a>]>,
}

impl<'a> TableRow<'a> {
    /// Backwards-compatible string row.
    pub fn new(key: &'a str, cells: &'a [&'a str]) -> Self {
        Self {
            key,
            cells,
            typed_cells: None,
        }
    }

    /// Typed row with numeric, boolean and badge cells.
    pub fn typed(key: &'a str, cells: &'a [TableCell<'a>]) -> Self {
        Self {
            key,
            cells: &[],
            typed_cells: Some(cells),
        }
    }

    fn cell(&self, index: usize) -> Option<TableCell<'a>> {
        self.typed_cells
            .and_then(|cells| cells.get(index).copied())
            .or_else(|| self.cells.get(index).copied().map(TableCell::Text))
    }

    fn matches_query(&self, query: &str) -> bool {
        if query.is_empty() {
            return true;
        }
        self.cells
            .iter()
            .any(|cell| cell.to_lowercase().contains(query))
            || self.typed_cells.is_some_and(|cells| {
                cells
                    .iter()
                    .any(|cell| table_cell_text(Some(*cell)).to_lowercase().contains(query))
            })
    }
}

type RowContextMenuCallback<'a> = dyn FnMut(&str, &mut Ui) + 'a;

pub struct DataTable<'a> {
    columns: &'a [TableColumn<'a>],
    rows: &'a [TableRow<'a>],
    selected: &'a mut Option<String>,
    max_height: Option<f32>,
    row_height: Option<f32>,
    empty_label: &'a str,
    filter: Option<&'a mut String>,
    row_context_menu: Option<&'a mut RowContextMenuCallback<'a>>,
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
            filter: None,
            row_context_menu: None,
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

    /// Add a search field that filters across all row cell values.
    pub fn filter(mut self, query: &'a mut String) -> Self {
        self.filter = Some(query);
        self
    }

    /// Attach an app-owned context menu to each row, receiving its stable key.
    pub fn row_context_menu(mut self, menu: &'a mut dyn FnMut(&str, &mut Ui)) -> Self {
        self.row_context_menu = Some(menu);
        self
    }

    fn widths(&self, available: f32, visible_columns: &[usize]) -> Vec<f32> {
        if visible_columns.is_empty() {
            return Vec::new();
        }
        let fixed: f32 = visible_columns
            .iter()
            .filter_map(|index| self.columns[*index].width)
            .sum();
        let flexible = visible_columns
            .iter()
            .filter(|index| self.columns[**index].width.is_none())
            .count();
        let flexible_width = if flexible == 0 {
            0.0
        } else {
            (available - fixed).max(0.0) / flexible as f32
        };
        let mut widths: Vec<f32> = visible_columns
            .iter()
            .map(|index| {
                self.columns[*index]
                    .width
                    .unwrap_or(flexible_width)
                    .max(32.0)
            })
            .collect();
        let total: f32 = widths.iter().sum();
        if total > available && available > 0.0 {
            let factor = available / total;
            widths.iter_mut().for_each(|width| *width *= factor);
        }
        widths
    }

    pub fn show(mut self, ui: &mut Ui) -> Response {
        let theme = ui.theme();
        let (palette, metrics) = (theme.palette, theme.metrics);
        let before_selection = (*self.selected).clone();
        let table_id = ui.next_auto_id();
        let sort_id = table_id.with("sort");
        let mut sort = ui
            .data(|data| data.get_temp::<Vec<(usize, bool)>>(sort_id))
            .unwrap_or_default();
        let width = ui.available_width().max(1.0);
        let visible_columns: Vec<usize> = self
            .columns
            .iter()
            .enumerate()
            .filter_map(|(index, column)| column.visible.then_some(index))
            .collect();
        let widths = self.widths(width, &visible_columns);
        sort.retain(|(column, _)| visible_columns.contains(column));
        let row_height = self.row_height.unwrap_or(metrics.control + 2.0);
        let mut sort_changed = false;
        let mut focus_target: Option<Id> = None;
        let mut filter_response = None;
        let mut filter_changed = false;

        let response = egui::Frame::new()
            .fill(palette.surface)
            .stroke(egui::Stroke::new(1.0, palette.border))
            .corner_radius(radius::CONTROL)
            .show(ui, |ui| {
                ui.set_width(width);
                let filter_query = if let Some(query) = self.filter.as_deref_mut() {
                    let response = ui.add(
                        TextInput::search(query)
                            .label("Filter rows")
                            .hint("Filter by any cell value")
                            .width(width),
                    );
                    filter_changed = response.changed();
                    filter_response = Some(response);
                    query.trim().to_lowercase()
                } else {
                    String::new()
                };
                if filter_response.is_some() {
                    ui.add_space(4.0);
                }
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    for (visible_index, column_index) in visible_columns.iter().copied().enumerate()
                    {
                        let column = &self.columns[column_index];
                        let rect = ui
                            .allocate_exact_size(
                                vec2(widths[visible_index], metrics.control),
                                Sense::hover(),
                            )
                            .0;
                        let sense = if column.sortable {
                            Sense::click()
                        } else {
                            Sense::hover()
                        };
                        let button =
                            ui.interact(rect, table_id.with(("heading", column_index)), sense);
                        button.widget_info(|| {
                            egui::WidgetInfo::labeled(Role::Button, ui.is_enabled(), column.label)
                        });
                        if button.clicked() && column.sortable {
                            let additive = ui.input(|input| input.modifiers.shift);
                            if additive {
                                if let Some((_, ascending)) = sort
                                    .iter_mut()
                                    .find(|(sorted_column, _)| *sorted_column == column_index)
                                {
                                    *ascending = !*ascending;
                                } else {
                                    sort.push((column_index, true));
                                }
                            } else {
                                let ascending = sort
                                    .first()
                                    .filter(|(sorted_column, _)| *sorted_column == column_index)
                                    .is_none_or(|(_, ascending)| !*ascending);
                                sort.clear();
                                sort.push((column_index, ascending));
                            }
                            sort_changed = true;
                        }
                        ui.painter().rect_filled(rect, 0, palette.control);
                        if button.hovered() {
                            ui.painter().rect_filled(
                                rect.shrink(1.0),
                                radius::CONTROL,
                                palette.control_hover.gamma_multiply(0.35),
                            );
                        }
                        let marker = sort
                            .iter()
                            .position(|(sorted_column, _)| *sorted_column == column_index)
                            .map_or_else(String::new, |rank| {
                                let direction = if sort[rank].1 { "↑" } else { "↓" };
                                if sort.len() > 1 {
                                    format!("  {}{}", direction, rank + 1)
                                } else {
                                    format!("  {}", direction)
                                }
                            });
                        let label = format!("{}{}", column.label, marker);
                        let (x, align) = match column.align {
                            Align::Min => (rect.left() + metrics.pad, Align2::LEFT_CENTER),
                            Align::Center => (rect.center().x, Align2::CENTER_CENTER),
                            Align::Max => (rect.right() - metrics.pad, Align2::RIGHT_CENTER),
                        };
                        ui.painter().text(
                            pos2(x, rect.center().y),
                            align,
                            label,
                            fonts::semibold(metrics.font_small),
                            palette.text_muted,
                        );
                        ui.painter().vline(
                            rect.right(),
                            rect.y_range(),
                            egui::Stroke::new(1.0, palette.border),
                        );
                    }
                });
                ui.painter().hline(
                    ui.min_rect().x_range(),
                    ui.min_rect().bottom(),
                    egui::Stroke::new(1.0, palette.border),
                );

                let mut indices: Vec<usize> = (0..self.rows.len())
                    .filter(|index| self.rows[*index].matches_query(&filter_query))
                    .collect();
                if !sort.is_empty() {
                    indices.sort_by(|left, right| {
                        compare_rows_by_sort(&self.rows[*left], &self.rows[*right], &sort)
                    });
                }

                let mut body = egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .id_salt(table_id.with("rows"));
                if let Some(max_height) = self.max_height {
                    body = body.max_height(max_height);
                }

                if indices.is_empty() {
                    body.show(ui, |ui| {
                        let (rect, _) =
                            ui.allocate_exact_size(vec2(width, row_height * 2.0), Sense::hover());
                        ui.painter().text(
                            rect.center(),
                            Align2::CENTER_CENTER,
                            if filter_query.is_empty() {
                                self.empty_label
                            } else {
                                "No matching rows"
                            },
                            theme.font(crate::TextRole::Detail),
                            palette.text_faint,
                        );
                    });
                } else {
                    body.show_rows(ui, row_height, indices.len(), |ui, visible| {
                        ui.set_width(width);
                        let visible_start = visible.start;
                        let visible_end = visible.end;
                        for row_index in visible {
                            let row = &self.rows[indices[row_index]];
                            let row_id = table_id.with(("row", row.key));
                            let initially_selected = self.selected.as_deref() == Some(row.key);
                            let (rect, _) =
                                ui.allocate_exact_size(vec2(width, row_height), Sense::hover());
                            let row_response = ui.interact(rect, row_id, Sense::click());
                            row_response.widget_info(|| {
                                egui::WidgetInfo::selected(
                                    Role::ListBoxOption,
                                    ui.is_enabled(),
                                    initially_selected,
                                    row.key,
                                )
                            });
                            own_arrows(ui, &row_response, false);
                            if row_response.clicked() {
                                *self.selected = Some(row.key.to_owned());
                            }
                            if let Some(menu) = self.row_context_menu.as_deref_mut() {
                                ContextMenu::new(&row_response).show(|ui| menu(row.key, ui));
                            }
                            if row_response.has_focus() {
                                if key(ui, Key::ArrowDown) && row_index + 1 < visible_end {
                                    let next_key = self.rows[indices[row_index + 1]].key;
                                    *self.selected = Some(next_key.to_owned());
                                    focus_target = Some(table_id.with(("row", next_key)));
                                } else if key(ui, Key::ArrowUp) && row_index > visible_start {
                                    let previous_key = self.rows[indices[row_index - 1]].key;
                                    *self.selected = Some(previous_key.to_owned());
                                    focus_target = Some(table_id.with(("row", previous_key)));
                                }
                            }

                            let selected = self.selected.as_deref() == Some(row.key);
                            if ui.is_rect_visible(rect) {
                                let rest = if row_index % 2 == 0 {
                                    palette.surface
                                } else {
                                    mix(palette.surface, palette.well, 0.24)
                                };
                                let fill = if selected {
                                    palette.accent_soft
                                } else {
                                    state_fill(
                                        ui,
                                        &row_response,
                                        [rest, palette.control_hover, palette.control_active],
                                    )
                                };
                                ui.painter().rect_filled(rect, 0, fill);
                                let mut x = rect.left();
                                for (visible_index, column_index) in
                                    visible_columns.iter().copied().enumerate()
                                {
                                    let column = &self.columns[column_index];
                                    let cell_rect = Rect::from_min_size(
                                        pos2(x, rect.top()),
                                        vec2(widths[visible_index], rect.height()),
                                    );
                                    let cell = row.cell(column_index);
                                    if let Some(TableCell::Badge { label, tone }) = cell {
                                        paint_table_badge(
                                            ui,
                                            cell_rect,
                                            column.align,
                                            label,
                                            tone,
                                            metrics.font_small,
                                            palette,
                                        );
                                    } else if let Some(TableCell::Boolean(value)) = cell {
                                        paint_table_badge(
                                            ui,
                                            cell_rect,
                                            column.align,
                                            if value { "Yes" } else { "No" },
                                            if value {
                                                BadgeTone::Success
                                            } else {
                                                BadgeTone::Neutral
                                            },
                                            metrics.font_small,
                                            palette,
                                        );
                                    } else {
                                        let text = table_cell_text(cell);
                                        let (text_x, align) = match column.align {
                                            Align::Min => (
                                                cell_rect.left() + metrics.pad,
                                                Align2::LEFT_CENTER,
                                            ),
                                            Align::Center => {
                                                (cell_rect.center().x, Align2::CENTER_CENTER)
                                            }
                                            Align::Max => (
                                                cell_rect.right() - metrics.pad,
                                                Align2::RIGHT_CENTER,
                                            ),
                                        };
                                        ui.painter().with_clip_rect(cell_rect.shrink(2.0)).text(
                                            pos2(text_x, cell_rect.center().y),
                                            align,
                                            text,
                                            theme.font(crate::TextRole::Body),
                                            if selected {
                                                palette.text
                                            } else {
                                                palette.text_muted
                                            },
                                        );
                                    }
                                    x += widths[visible_index];
                                    if visible_index + 1 < visible_columns.len() {
                                        ui.painter().vline(
                                            cell_rect.right(),
                                            cell_rect.y_range(),
                                            egui::Stroke::new(
                                                1.0,
                                                palette.border.gamma_multiply(0.55),
                                            ),
                                        );
                                    }
                                }
                                ui.painter().hline(
                                    rect.x_range(),
                                    rect.bottom(),
                                    egui::Stroke::new(1.0, palette.border.gamma_multiply(0.7)),
                                );
                                focus_ring(ui, &row_response, rect.shrink(1.0));
                            }
                        }
                    });
                }
            })
            .response;

        if let Some(target) = focus_target {
            ui.memory_mut(|memory| memory.request_focus(target));
        }
        if sort_changed {
            ui.data_mut(|data| data.insert_temp(sort_id, sort));
        }
        let mut response = response;
        if let Some(filter_response) = filter_response {
            response = response.union(filter_response);
        }
        if sort_changed || *self.selected != before_selection || filter_changed {
            response.mark_changed();
        }
        response
    }
}

fn table_cell_text(cell: Option<TableCell<'_>>) -> String {
    match cell {
        Some(TableCell::Text(value)) => value.to_owned(),
        Some(TableCell::Number { value, display }) => match display {
            Some(display) => display.to_owned(),
            None => value.to_string(),
        },
        Some(TableCell::Boolean(value)) => if value { "true" } else { "false" }.to_owned(),
        Some(TableCell::Badge { label, .. }) => label.to_owned(),
        None => String::new(),
    }
}

fn compare_rows_by_sort(
    left: &TableRow<'_>,
    right: &TableRow<'_>,
    sort: &[(usize, bool)],
) -> std::cmp::Ordering {
    for (column, ascending) in sort {
        let ordering = compare_table_cells(left.cell(*column), right.cell(*column));
        if ordering != std::cmp::Ordering::Equal {
            return if *ascending {
                ordering
            } else {
                ordering.reverse()
            };
        }
    }
    std::cmp::Ordering::Equal
}

fn compare_table_cells(
    left: Option<TableCell<'_>>,
    right: Option<TableCell<'_>>,
) -> std::cmp::Ordering {
    match (left, right) {
        (
            Some(TableCell::Number { value: left, .. }),
            Some(TableCell::Number { value: right, .. }),
        ) => left.total_cmp(&right),
        (Some(TableCell::Boolean(left)), Some(TableCell::Boolean(right))) => left.cmp(&right),
        _ => compare_cell_values(&table_cell_text(left), &table_cell_text(right)),
    }
}

fn paint_table_badge(
    ui: &Ui,
    rect: Rect,
    align: Align,
    label: &str,
    tone: BadgeTone,
    font_size: f32,
    palette: crate::tokens::Palette,
) {
    let (fill, foreground, border) = match tone {
        BadgeTone::Neutral => (palette.control, palette.text_muted, palette.border_strong),
        BadgeTone::Accent | BadgeTone::Info => (
            palette.accent_soft,
            palette.accent_text,
            palette.accent_soft,
        ),
        BadgeTone::Success => (
            palette.success_soft,
            palette.success_text,
            palette.success_soft,
        ),
        BadgeTone::Warning => (
            palette.warning_soft,
            palette.warning_text,
            palette.warning_soft,
        ),
        BadgeTone::Danger => (palette.danger, palette.on_danger, palette.danger),
    };
    let text =
        ui.painter()
            .layout_no_wrap(label.to_owned(), fonts::medium(font_size - 0.5), foreground);
    let height = (font_size + 8.0).min(rect.height() - 4.0).max(14.0);
    let pad = 6.0;
    let width = (text.size().x + pad * 2.0).min((rect.width() - 4.0).max(12.0));
    let left = match align {
        Align::Min => rect.left() + 4.0,
        Align::Center => rect.center().x - width * 0.5,
        Align::Max => rect.right() - width - 4.0,
    };
    let badge = Rect::from_min_size(
        pos2(left, rect.center().y - height * 0.5),
        vec2(width, height),
    );
    ui.painter().rect(
        badge,
        (height * 0.5).min(255.0) as u8,
        fill,
        Stroke::new(1.0, border),
        egui::StrokeKind::Inside,
    );
    ui.painter().with_clip_rect(badge.shrink(2.0)).text(
        badge.center(),
        Align2::CENTER_CENTER,
        label,
        fonts::medium(font_size - 0.5),
        foreground,
    );
}

fn compare_cell_values(left: &str, right: &str) -> std::cmp::Ordering {
    let number = |value: &str| {
        value
            .trim()
            .replace([',', '_'], "")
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
    fn table_filter_matches_typed_display_values() {
        let cells = [
            TableCell::text("English Oak"),
            TableCell::number(12_480.0),
            TableCell::badge("Ready", BadgeTone::Success),
            TableCell::boolean(true),
        ];
        let row = TableRow::typed("oak", &cells);
        assert!(row.matches_query("english"));
        assert!(row.matches_query("12480"));
        assert!(row.matches_query("ready"));
        assert!(!row.matches_query("yes"));
        assert!(row.matches_query("true"));
        assert!(!row.matches_query("pine"));
    }

    #[test]
    fn table_columns_are_visible_by_default_and_can_be_hidden() {
        let visible = TableColumn::new("Object");
        let hidden = TableColumn::new("Debug").visible(false);
        assert!(visible.visible);
        assert!(!hidden.visible);
    }

    #[test]
    fn table_sort_compares_numeric_cells_numerically() {
        assert_eq!(
            compare_cell_values("8,120", "12,480"),
            std::cmp::Ordering::Less
        );
        assert_eq!(
            compare_cell_values("1.25", "0.5"),
            std::cmp::Ordering::Greater
        );
    }

    #[test]
    fn typed_number_and_boolean_cells_sort_by_their_values() {
        assert_eq!(
            compare_table_cells(
                Some(TableCell::number(8_120.0)),
                Some(TableCell::number(12_480.0)),
            ),
            std::cmp::Ordering::Less
        );
        assert_eq!(
            compare_table_cells(
                Some(TableCell::boolean(false)),
                Some(TableCell::boolean(true)),
            ),
            std::cmp::Ordering::Less
        );
    }

    #[test]
    fn typed_badges_sort_by_label() {
        assert_eq!(
            compare_table_cells(
                Some(TableCell::badge("Live", BadgeTone::Accent)),
                Some(TableCell::badge("Ready", BadgeTone::Success)),
            ),
            std::cmp::Ordering::Greater
        );
    }

    #[test]
    fn table_multi_sort_uses_secondary_columns_when_primary_values_match() {
        let left_cells = ["Oak", "12"];
        let right_cells = ["Oak", "8"];
        let left = TableRow::new("left", &left_cells);
        let right = TableRow::new("right", &right_cells);
        assert_eq!(
            compare_rows_by_sort(&left, &right, &[(0, true), (1, false)]),
            std::cmp::Ordering::Less
        );
        assert_eq!(
            compare_rows_by_sort(&left, &right, &[(0, true), (1, true)]),
            std::cmp::Ordering::Greater
        );
    }

    #[test]
    fn table_sort_falls_back_to_case_insensitive_text() {
        assert_eq!(compare_cell_values("Oak", "pine"), std::cmp::Ordering::Less);
        assert_eq!(
            compare_cell_values("MESH", "mesh"),
            std::cmp::Ordering::Equal
        );
    }
}
