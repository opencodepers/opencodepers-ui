//! Drives the real widgets through egui's accessibility tree.

use egui::{Key, accesskit::Role};
use egui_kittest::{Harness, kittest::Queryable};
use opencodepers_ui::*;

struct S {
    on: bool,
    value: f64,
    number: f64,
    choice: usize,
    tab: usize,
    clicks: u32,
    query: String,
}

fn harness() -> Harness<'static, S> {
    let state = S {
        on: false,
        value: 0.5,
        number: 2.0,
        choice: 0,
        tab: 0,
        clicks: 0,
        query: "oak".into(),
    };
    let mut h = Harness::new_ui_state(
        |ui, s: &mut S| {
            install(ui.ctx(), &Theme::new(GROVE, Mode::Dark, Density::Compact));
            if ui.ctx().cumulative_pass_nr() == 0 {
                return; // fonts become available on the next pass
            }
            if ui.add(Button::primary("Generate")).clicked() {
                s.clicks += 1;
            }
            ui.add_enabled_ui(false, |ui| {
                if ui.add(Button::new("Locked")).clicked() {
                    s.clicks += 100;
                }
            });
            ui.add(Toggle::new(&mut s.on).label("Wind"));
            ui.add(Slider::new(&mut s.value, 0.0..=1.0).step(0.1).decimals(1));
            ui.add(
                NumberInput::new(&mut s.number)
                    .range(0.0..=10.0)
                    .step(0.5)
                    .decimals(1)
                    .unit("m"),
            );
            ui.add(Dropdown::new("species", &mut s.choice, &["Oak", "Birch", "Pine"]).searchable());
            ui.add(Tabs::new(
                &mut s.tab,
                &[Tab::new("Shape"), Tab::new("Leaves"), Tab::new("Export")],
            ));
            ui.add(TextInput::search(&mut s.query));
            SectionHeader::new("Trunk").show(ui, |ui| {
                ui.label("trunk body");
            });
        },
        state,
    );
    h.run();
    h
}

fn press_on(h: &mut Harness<'static, S>, role: Role, key: Key) {
    h.get_by_role(role).focus();
    h.run();
    h.key_press(key);
    h.run();
}

#[test]
fn button_clicks_and_disabled_button_does_not() {
    let mut h = harness();
    h.get_by_label("Generate").click();
    h.run();
    h.get_by_label("Locked").click();
    h.run();
    assert_eq!(h.state().clicks, 1);
}

#[test]
fn toggle_works_from_keyboard() {
    let mut h = harness();
    press_on(&mut h, Role::Switch, Key::Space);
    assert!(h.state().on);
}

#[test]
fn slider_and_number_step_with_arrows() {
    let mut h = harness();
    press_on(&mut h, Role::Slider, Key::ArrowRight);
    assert_eq!(h.state().value, 0.6);
    press_on(&mut h, Role::SpinButton, Key::ArrowUp);
    assert_eq!(h.state().number, 2.5);
    press_on(&mut h, Role::SpinButton, Key::End);
    assert_eq!(h.state().number, 10.0);
}

#[test]
fn dropdown_picks_with_keyboard() {
    let mut h = harness();
    press_on(&mut h, Role::ComboBox, Key::ArrowDown);
    h.key_press(Key::ArrowDown);
    h.run();
    h.key_press(Key::Enter);
    h.run();
    assert_eq!(h.state().choice, 1);
}

#[test]
fn tabs_move_with_arrows() {
    let mut h = harness();
    h.get_by_label("Shape").focus();
    h.run();
    h.key_press(Key::ArrowRight);
    h.run();
    h.key_press(Key::ArrowRight);
    h.run();
    assert_eq!(h.state().tab, 2);
}

#[test]
fn search_clear_button_empties_the_field() {
    let mut h = harness();
    h.get_by_label("Clear").click();
    h.run();
    assert_eq!(h.state().query, "");
}

#[test]
fn section_collapses() {
    let mut h = harness();
    assert!(h.query_by_label("trunk body").is_some());
    h.get_by_label("Trunk").click();
    h.run();
    assert!(h.query_by_label("trunk body").is_none());
}

#[test]
fn number_accepts_typed_value_and_escape_cancels() {
    let mut h = harness();
    h.get_by_role(Role::SpinButton).click();
    h.run();
    h.event(egui::Event::Text("7,5".into()));
    h.run();
    h.key_press(Key::Enter);
    h.run();
    assert_eq!(h.state().number, 7.5);
    h.get_by_role(Role::SpinButton).click();
    h.run();
    h.event(egui::Event::Text("1".into()));
    h.run();
    h.key_press(Key::Escape);
    h.run();
    assert_eq!(h.state().number, 7.5);
}

#[test]
fn editable_text_commits_on_enter_and_escape_cancels() {
    let mut h = Harness::new_ui_state(
        |ui, name: &mut String| {
            install(ui.ctx(), &Theme::new(STREAM, Mode::Light, Density::Dense));
            if ui.ctx().cumulative_pass_nr() > 0 {
                ui.add(TextInput::editable(name).label("Name"));
            }
        },
        String::from("Oak"),
    );
    h.run();
    for (typed, end, expected) in [
        (" tree", Key::Enter, "Oak tree"),
        ("x", Key::Escape, "Oak tree"),
    ] {
        h.get_by_role(Role::Button).focus();
        h.run();
        h.key_press(Key::Enter);
        h.run();
        h.event(egui::Event::Text(typed.into()));
        h.run();
        h.key_press(end);
        h.run();
        assert_eq!(h.state(), expected);
    }
}

#[test]
fn backspace_resets_and_escape_cancels_a_drag() {
    let mut h = Harness::new_ui_state(
        |ui, v: &mut f64| {
            install(ui.ctx(), &Theme::new(CORE, Mode::Dark, Density::Compact));
            if ui.ctx().cumulative_pass_nr() > 0 {
                ui.add(
                    Slider::new(v, 0.0..=100.0)
                        .inline("Amount")
                        .default_value(25.0),
                );
            }
        },
        80.0,
    );
    h.run();
    h.get_by_role(Role::Slider).focus();
    h.run();
    h.key_press(Key::Backspace);
    h.run();
    assert_eq!(*h.state(), 25.0);

    let at = h.get_by_role(Role::Slider).rect().center();
    let moved = at + egui::vec2(120.0, 0.0);
    h.drag_at(at);
    h.run();
    h.hover_at(moved);
    h.run();
    assert!(*h.state() > 25.0, "dragging should raise the value");
    h.key_press(Key::Escape);
    h.run();
    h.drop_at(moved);
    h.run();
    assert_eq!(*h.state(), 25.0);
}
