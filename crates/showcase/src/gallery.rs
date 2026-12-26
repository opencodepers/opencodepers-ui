//! Every component and state, shown at all three densities side by side.

use eframe::egui;
use opencodepers_ui::*;

struct Column {
    text: String,
    search: String,
    name: String,
    number: f64,
    slider: f64,
    on: bool,
    choice: usize,
    tab: usize,
}

impl Default for Column {
    fn default() -> Self {
        Self {
            text: "oak_bark".into(),
            search: String::new(),
            name: "Rename me".into(),
            number: 2.4,
            slider: 0.6,
            on: true,
            choice: 0,
            tab: 0,
        }
    }
}

#[derive(Default)]
pub struct Gallery {
    columns: [Column; 3],
}

fn caption(ui: &mut egui::Ui, text: &str) {
    let t = ui.theme();
    ui.add_space(8.0);
    ui.label(
        egui::RichText::new(text)
            .font(fonts::medium(t.metrics.font_small))
            .color(t.palette.text_muted),
    );
}

impl Gallery {
    pub fn show(&mut self, ui: &mut egui::Ui) {
        let base = ui.theme();
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(base.palette.surface)
                    .inner_margin(egui::Margin::same(16)),
            )
            .show(ui, |ui| {
                egui::ScrollArea::both()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.horizontal_top(|ui| {
                            ui.spacing_mut().item_spacing.x = 28.0;
                            for (i, (column, density)) in
                                self.columns.iter_mut().zip(Density::ALL).enumerate()
                            {
                                ui.push_id(i, |ui| {
                                    ui.vertical(|ui| {
                                        ui.set_width(380.0);
                                        theme::scope(ui, base.with_density(density), |ui| {
                                            column.show(ui, density)
                                        });
                                    });
                                });
                            }
                        });
                    });
            });
    }
}

impl Column {
    fn show(&mut self, ui: &mut egui::Ui, density: Density) {
        let p = ui.theme().palette;
        ui.label(
            egui::RichText::new(density.label())
                .font(fonts::semibold(16.0))
                .color(p.text),
        );

        caption(ui, "Type scale");
        for role in TextRole::ALL {
            let font = ui.theme().font(role);
            ui.label(
                egui::RichText::new(format!("{role:?}: Grow 1,204 leaves"))
                    .font(font)
                    .color(p.text),
            );
        }

        caption(ui, "Button");
        ui.horizontal_wrapped(|ui| {
            ui.add(Button::primary("Primary"));
            ui.add(Button::new("Secondary"));
            ui.add(Button::subtle("Subtle"));
            ui.add(Button::destructive("Delete"));
        });
        ui.horizontal_wrapped(|ui| {
            ui.add(Button::new("With icon").icon(Icon::Plus));
            ui.add_enabled(false, Button::primary("Disabled"));
            ui.add_enabled(false, Button::new("Disabled"));
        });

        caption(ui, "Icon button");
        ui.horizontal_wrapped(|ui| {
            ui.add(IconButton::new(Icon::Settings, "Subtle"));
            ui.add(IconButton::new(Icon::Plus, "Secondary").variant(ButtonVariant::Secondary));
            ui.add(IconButton::new(Icon::Play, "Primary").variant(ButtonVariant::Primary));
            ui.add(IconButton::new(Icon::Trash, "Destructive").variant(ButtonVariant::Destructive));
            ui.add(
                IconButton::new(Icon::Lock, "Selected")
                    .selected(true)
                    .shortcut("L"),
            );
            ui.add_enabled(false, IconButton::new(Icon::Eye, "Disabled"));
        });

        caption(
            ui,
            "Text input: standard, search, editable, error, disabled",
        );
        ui.add(TextInput::new(&mut self.text).label("Standard"));
        ui.add(TextInput::search(&mut self.search).hint("Search assets"));
        ui.add(TextInput::editable(&mut self.name).label("Editable"));
        let mut bad = String::from("bad name?");
        ui.add(TextInput::new(&mut bad).error(true).label("Error"));
        let mut off = String::from("Disabled");
        ui.add_enabled(false, TextInput::new(&mut off).label("Disabled"));

        caption(ui, "Number input");
        ui.add(
            NumberInput::new(&mut self.number)
                .range(0.0..=10.0)
                .step(0.1)
                .decimals(3)
                .unit("m"),
        );
        ui.add_enabled(
            false,
            NumberInput::new(&mut self.number.clone())
                .decimals(1)
                .unit("m"),
        );

        caption(ui, "Slider");
        ui.add(
            Slider::new(&mut self.slider, 0.0..=1.0)
                .step(0.01)
                .decimals(2),
        );
        ui.add(
            Slider::new(&mut self.slider, 0.0..=1.0)
                .step(0.01)
                .decimals(2)
                .inline("With default")
                .default_value(0.5),
        );
        ui.add_enabled(
            false,
            Slider::new(&mut self.slider.clone(), 0.0..=1.0)
                .inline("Disabled")
                .decimals(2),
        );

        caption(ui, "Checkbox");
        ui.add(Toggle::new(&mut self.on).label("Visible").checkbox());

        caption(ui, "Toggle");
        ui.horizontal(|ui| {
            ui.add(Toggle::new(&mut self.on).label("Enabled"));
            ui.add_enabled(false, Toggle::new(&mut true.clone()).label("Disabled"));
        });

        caption(ui, "Dropdown: standard, searchable, disabled");
        let options = ["Perlin", "Simplex", "Worley", "Value", "Curl"];
        ui.add(Dropdown::new("standard", &mut self.choice, &options).label("Noise"));
        ui.add(
            Dropdown::new("search", &mut self.choice, &options)
                .searchable()
                .label("Noise search"),
        );
        ui.add_enabled(
            false,
            Dropdown::new("off", &mut self.choice.clone(), &options).label("Disabled noise"),
        );

        caption(ui, "Tabs");
        ui.add(Tabs::new(
            &mut self.tab,
            &[
                Tab::new("Geometry").icon(Icon::Cube),
                Tab::new("Material"),
                Tab::new("Locked").enabled(false),
            ],
        ));

        caption(ui, "Section header");
        SectionHeader::new("Collapsible group")
            .actions(|ui| {
                ui.add(IconButton::new(Icon::Undo, "Reset group"));
            })
            .show(ui, |ui| {
                ui.label("Property content sits here.");
            });
        SectionHeader::new("Fixed panel heading")
            .fixed()
            .show(ui, |_| {});

        caption(ui, "Tooltip (hover or focus)");
        ui.horizontal(|ui| {
            ui.add(Button::new("Shortcut"))
                .tooltip_keys("Duplicate", "Ctrl+D");
            ui.add(Button::new("Description")).tooltip_with(
                Tooltip::new("Bake")
                    .description("Writes the simulation to disk so playback is instant."),
            );
        });
        ui.add_space(24.0);
    }
}
