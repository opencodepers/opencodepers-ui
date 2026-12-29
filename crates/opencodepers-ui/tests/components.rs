//! Drives the 0.2 components through egui's accessibility tree.

use egui::{Key, Layout, accesskit::Role, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use opencodepers_ui::*;

struct S {
    checked: bool,
    locked: bool,
    radio: usize,
    segment: usize,
    banner_action: u32,
    banner_dismissed: bool,
    modal_open: bool,
    modal_closed: bool,
    menu_action: u32,
    row_selected: usize,
    split: f32,
    accent: usize,
    progress: f32,
}

fn harness() -> Harness<'static, S> {
    let state = S {
        checked: false,
        locked: false,
        radio: 0,
        segment: 0,
        banner_action: 0,
        banner_dismissed: false,
        modal_open: false,
        modal_closed: false,
        menu_action: 0,
        row_selected: 0,
        split: 200.0,
        accent: 0,
        progress: 0.4,
    };
    let mut h = Harness::new_ui_state(
        |ui, s: &mut S| {
            install(ui.ctx(), &Theme::new(MUSLIN, Mode::Dark, Density::Compact));
            if ui.ctx().cumulative_pass_nr() == 0 {
                return; // fonts become available on the next pass
            }
            ui.add(Checkbox::new(&mut s.checked).label("Snap"));
            ui.add_enabled(false, Checkbox::new(&mut s.locked).label("Locked check"));
            ui.add(RadioGroup::new(&mut s.radio, &["Draft", "Final"]).label("Quality"));
            ui.add(
                Segmented::new(
                    &mut s.segment,
                    &[
                        Segment::new("List"),
                        Segment::new("Grid"),
                        Segment::new("Tree").enabled(false),
                    ],
                )
                .label("View"),
            );
            ui.add(Badge::new("v0.3.0"));
            ui.add(Badge::new("2 errors").tone(BadgeTone::Danger));
            ui.add(
                ProgressBar::new(s.progress)
                    .label("Exporting")
                    .show_value(true),
            );
            ui.add(Spinner::new().label("Loading assets"));
            let out = Banner::new("Mesh exported to exports/oak_01")
                .tone(BannerTone::Accent)
                .action("Show in folder")
                .dismissible(true)
                .show(ui);
            if out.action_clicked {
                s.banner_action += 1;
            }
            if out.dismissed {
                s.banner_dismissed = true;
            }
            if ui.add(Button::new("Rename...")).clicked() {
                s.modal_open = true;
            }
            if s.modal_open {
                let out = Modal::new("Rename layer")
                    .width(360.0)
                    .show(ui.ctx(), |ui| {
                        ui.add(Button::new("Cancel"));
                    });
                if out.should_close {
                    s.modal_open = false;
                    s.modal_closed = true;
                }
            }
            let trunk = ui.add(
                ListRow::new("Trunk")
                    .icon(Icon::Cube)
                    .detail("12 branches")
                    .selected(s.row_selected == 0),
            );
            if trunk.clicked() {
                s.row_selected = 0;
            }
            if ui
                .add(ListRow::new("Twigs").selected(s.row_selected == 1))
                .clicked()
            {
                s.row_selected = 1;
            }
            ContextMenu::new(&trunk).show(|ui| {
                if ui.add(MenuItem::new("Rename").shortcut("F2")).clicked() {
                    s.menu_action += 1;
                }
                ui.add(MenuItem::new("Delete").danger().enabled(false));
            });
            ui.allocate_ui_with_layout(
                vec2(ui.available_width(), 96.0),
                Layout::top_down(egui::Align::Min),
                |ui| {
                    Splitter::horizontal(&mut s.split, 80.0..=400.0)
                        .default_size(200.0)
                        .label("Outliner split")
                        .show(
                            ui,
                            |ui| {
                                ui.label("left pane");
                            },
                            |ui| {
                                ui.label("right pane");
                            },
                        );
                },
            );
            ui.add(
                AccentPicker::new(&mut s.accent, &[CORE, GROVE, STREAM, MUSLIN])
                    .label("App accent"),
            );
            Scroll::vertical()
                .id_salt("components-test-scroll")
                .max_height(72.0)
                .framed(true)
                .show(ui, |ui| {
                    for i in 0..20 {
                        ui.label(format!("Row {i}"));
                    }
                });
        },
        state,
    );
    h.run_steps(3);
    h
}

#[test]
fn checkbox_clicks_and_toggles_from_keyboard() {
    let mut h = harness();
    h.get_by_label("Snap").click();
    h.run_steps(3);
    assert!(h.state().checked);
    h.get_by_label("Snap").focus();
    h.run_steps(3);
    h.key_press(Key::Space);
    h.run_steps(3);
    assert!(!h.state().checked);
    h.get_by_label("Locked check").click();
    h.run_steps(3);
    assert!(!h.state().locked);
}

#[test]
fn radio_group_chooses_and_arrow_wraps() {
    let mut h = harness();
    h.get_by_label("Final").click();
    h.run_steps(3);
    assert_eq!(h.state().radio, 1);
    h.get_by_label("Final").focus();
    h.run_steps(3);
    h.key_press(Key::ArrowDown);
    h.run_steps(3);
    assert_eq!(h.state().radio, 0);
}

#[test]
fn segmented_click_and_arrows_skip_disabled() {
    let mut h = harness();
    h.get_by_label("Grid").click();
    h.run_steps(3);
    assert_eq!(h.state().segment, 1);
    h.get_by_label("Grid").focus();
    h.run_steps(3);
    h.key_press(Key::ArrowRight);
    h.run_steps(3);
    assert_eq!(h.state().segment, 0, "Tree is disabled, so wrap to List");
}

#[test]
fn badge_progress_and_spinner_have_accessible_names() {
    let h = harness();
    assert!(h.query_by_label("v0.3.0").is_some());
    assert!(h.query_by_label("2 errors").is_some());
    assert!(h.query_by_label("Exporting").is_some());
    assert!(h.query_by_label("Loading assets").is_some());
    assert!(h.query_by_label("Row 0").is_some());
}

#[test]
fn banner_action_and_dismiss_report_back() {
    let mut h = harness();
    h.get_by_label("Show in folder").click();
    h.run_steps(3);
    assert_eq!(h.state().banner_action, 1);
    assert!(!h.state().banner_dismissed);
    h.get_by_label("Dismiss").click();
    h.run_steps(3);
    assert!(h.state().banner_dismissed);
}

#[test]
fn modal_opens_and_escape_asks_to_close() {
    let mut h = harness();
    assert!(h.query_by_label("Rename layer").is_none());
    h.get_by_label("Rename...").click();
    h.run_steps(3);
    assert!(h.state().modal_open);
    assert!(h.query_by_label("Rename layer").is_some());
    h.get_by_label("Cancel").click();
    h.run_steps(3);
    h.key_press(Key::Escape);
    h.run_steps(3);
    assert!(!h.state().modal_open);
    assert!(h.state().modal_closed);
}

#[test]
fn context_menu_opens_on_right_click_and_runs_enabled_items() {
    let mut h = harness();
    h.get_by_label("Trunk").click_secondary();
    h.run_steps(3);
    assert!(h.query_by_label("Rename").is_some());
    h.get_by_label("Rename").click();
    h.run_steps(3);
    assert_eq!(h.state().menu_action, 1);
    h.get_by_label("Trunk").click_secondary();
    h.run_steps(3);
    h.get_by_label("Delete").click();
    h.run_steps(3);
    assert_eq!(h.state().menu_action, 1, "a disabled item does nothing");
}

#[test]
fn list_row_selects_on_click() {
    let mut h = harness();
    h.get_by_label("Twigs").click();
    h.run_steps(3);
    assert_eq!(h.state().row_selected, 1);
    h.get_by_label("Trunk").click();
    h.run_steps(3);
    assert_eq!(h.state().row_selected, 0);
}

#[test]
fn splitter_moves_with_arrows_and_drag() {
    let mut h = harness();
    assert_eq!(h.state().split, 200.0);
    h.get_by_role(Role::Splitter).focus();
    h.run_steps(3);
    h.key_press(Key::ArrowRight);
    h.run_steps(3);
    assert_eq!(h.state().split, 208.0);
    h.key_press(Key::Home);
    h.run_steps(3);
    assert_eq!(h.state().split, 200.0);

    let at = h.get_by_role(Role::Splitter).rect().center();
    let moved = at + vec2(40.0, 0.0);
    h.drag_at(at);
    h.run_steps(3);
    h.hover_at(moved);
    h.run_steps(3);
    assert!(
        h.state().split > 208.0,
        "dragging right widens the first pane"
    );
    h.drop_at(moved);
    h.run_steps(3);
}

#[test]
fn accent_picker_chooses_and_steps_with_arrows() {
    let mut h = harness();
    h.get_by_label("App accent: Grove").click();
    h.run_steps(3);
    assert_eq!(h.state().accent, 1);
    h.get_by_label("App accent: Grove").focus();
    h.run_steps(3);
    h.key_press(Key::ArrowRight);
    h.run_steps(3);
    assert_eq!(h.state().accent, 2);
    h.key_press(Key::End);
    h.run_steps(3);
    assert_eq!(h.state().accent, 3);
}

#[test]
fn vertical_scroll_area_scrolls_down_not_sideways() {
    use std::cell::Cell;
    let seen = Cell::new((0.0_f32, 0.0_f32));
    let ctx = egui::Context::default();
    install(&ctx, &Theme::new(CORE, Mode::Dark, Density::Compact));
    for _ in 0..3 {
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let out = Scroll::vertical()
                .max_height(80.0)
                .scroll_offset(vec2(0.0, 40.0))
                .show(ui, |ui| {
                    for i in 0..30 {
                        ui.label(format!("Row {i}"));
                    }
                });
            seen.set((out.state.unclamped_offset().y, out.inner_rect.height()));
        });
        // Nothing is painted, so the font texture upload is dropped on purpose.
        out.textures_delta.clear();
    }
    let (offset, height) = seen.get();
    assert!(offset > 0.0, "did not scroll down: {offset}");
    assert!(height <= 80.0, "max height ignored: {height}");
}
