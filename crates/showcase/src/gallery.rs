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
    checked: bool,
    radio: usize,
    segment: usize,
    accent: usize,
    split: f32,
    row: usize,
    progress: f32,
    menu_action: u32,
    modal_open: bool,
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
            checked: true,
            radio: 1,
            segment: 0,
            accent: 0,
            split: 180.0,
            row: 0,
            progress: 0.62,
            menu_action: 0,
            modal_open: false,
        }
    }
}

#[derive(Default)]
pub struct Gallery {
    columns: [Column; 3],
    /// Jump the gallery to this scroll offset, for screenshots and deep links.
    pub scroll: Option<egui::Vec2>,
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
                let mut scroll = Scroll::both()
                    .id_salt("gallery")
                    .auto_shrink([false, false]);
                if let Some(offset) = self.scroll {
                    scroll = scroll.scroll_offset(offset);
                }
                scroll.show(ui, |ui| {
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

        caption(ui, "Toggle");
        ui.horizontal(|ui| {
            ui.add(Toggle::new(&mut self.on).label("Enabled"));
            ui.add_enabled(false, Toggle::new(&mut true.clone()).label("Disabled"));
        });

        caption(ui, "Checkbox: standard, disabled");
        ui.horizontal_wrapped(|ui| {
            ui.add(Checkbox::new(&mut self.checked).label("Snap to grid"));
            ui.add(Checkbox::new(&mut self.on).label("Cast shadows"));
            ui.add_enabled(false, Checkbox::new(&mut true.clone()).label("Locked"));
        });

        caption(ui, "Radio group: column, row, disabled");
        ui.add(RadioGroup::new(&mut self.radio, &["Draft", "Final", "Archive"]).label("Quality"));
        ui.add(
            RadioGroup::new(&mut self.radio, &["Meters", "Feet"])
                .horizontal()
                .label("Units"),
        );
        ui.add_enabled(
            false,
            RadioGroup::new(&mut self.radio.clone(), &["Auto", "Manual"]).label("Disabled units"),
        );

        caption(ui, "Segmented control");
        ui.add(
            Segmented::new(
                &mut self.segment,
                &[
                    Segment::new("List").icon(Icon::Grid),
                    Segment::new("Grid"),
                    Segment::new("Tree").enabled(false),
                ],
            )
            .label("View"),
        );
        ui.add_enabled(
            false,
            Segmented::new(
                &mut self.segment.clone(),
                &[Segment::new("On"), Segment::new("Off")],
            )
            .label("Disabled view"),
        );

        caption(ui, "Badges");
        ui.horizontal_wrapped(|ui| {
            ui.add(Badge::new("v0.2.0"));
            ui.add(
                Badge::new("Saved")
                    .tone(BadgeTone::Accent)
                    .icon(Icon::Check),
            );
            ui.add(
                Badge::new("2 errors")
                    .tone(BadgeTone::Danger)
                    .icon(Icon::Alert),
            );
            ui.add_enabled(false, Badge::new("Disabled"));
        });

        caption(ui, "Progress bar: labelled, plain, disabled");
        ui.add(
            ProgressBar::new(self.progress)
                .label("Exporting mesh")
                .show_value(true),
        );
        ui.add(ProgressBar::new(0.3).width(160.0));
        ui.add_enabled(false, ProgressBar::new(0.55).show_value(true));

        caption(ui, "Spinner: with label, small, disabled");
        ui.horizontal_wrapped(|ui| {
            ui.add(Spinner::new().label("Baking simulation"));
            ui.add(Spinner::new().size(14.0));
            ui.add_enabled(false, Spinner::new().label("Stopped"));
        });

        caption(ui, "Banner: neutral, accent, danger");
        Banner::new("Mesh exported to exports/oak_01")
            .title("Export complete")
            .tone(BannerTone::Accent)
            .action("Show in folder")
            .dismissible(true)
            .show(ui);
        ui.add_space(4.0);
        Banner::new("Bark texture is wider than 4K and will be downscaled.")
            .tone(BannerTone::Neutral)
            .icon(Icon::Alert)
            .show(ui);
        ui.add_space(4.0);
        Banner::new("Could not write exports/oak_01: disk is full.")
            .title("Export failed")
            .tone(BannerTone::Danger)
            .dismissible(true)
            .show(ui);

        caption(ui, "Modal dialog");
        if ui
            .add(Button::new("Rename layer...").icon(Icon::Cursor))
            .clicked()
        {
            self.modal_open = true;
        }
        self.show_modal(ui, id_for_modal(density));

        caption(ui, "Context menu (right-click the row)");
        let row = ui.add(
            ListRow::new("Bark material")
                .icon(Icon::Layers)
                .detail("Right-click"),
        );
        ContextMenu::new(&row).show(|ui| {
            if ui
                .add(MenuItem::new("Rename").icon(Icon::Cursor).shortcut("F2"))
                .clicked()
            {
                self.menu_action += 1;
            }
            if ui
                .add(MenuItem::new("Duplicate").shortcut("Ctrl+D"))
                .clicked()
            {
                self.menu_action += 2;
            }
            ui.add(MenuItem::new("Paste").enabled(false));
            if ui
                .add(
                    MenuItem::new("Delete")
                        .icon(Icon::Trash)
                        .danger()
                        .shortcut("Del"),
                )
                .clicked()
            {
                self.menu_action += 3;
            }
        });
        ui.label(
            egui::RichText::new(if self.menu_action == 0 {
                "No menu action yet".to_owned()
            } else {
                format!("Menu action code: {}", self.menu_action)
            })
            .font(fonts::regular(ui.theme().metrics.font_small))
            .color(ui.theme().palette.text_muted),
        );

        caption(ui, "List rows");
        for (i, (name, icon, detail)) in [
            ("Trunk", Icon::Cube, "12 branches"),
            ("Primary branches", Icon::Layers, "48"),
            ("Twigs", Icon::Layers, "310"),
        ]
        .into_iter()
        .enumerate()
        {
            let selected = self.row == i;
            let r = ui.add(
                ListRow::new(name)
                    .icon(icon)
                    .detail(detail)
                    .selected(selected)
                    .indent(if i == 0 { 0.0 } else { 12.0 }),
            );
            if r.clicked() {
                self.row = i;
            }
        }
        ui.add_enabled(false, ListRow::new("Hidden layer").detail("off"));

        caption(ui, "Splitter (drag, arrows, double-click)");
        ui.allocate_ui_with_layout(
            egui::vec2(ui.available_width(), 84.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                Splitter::horizontal(&mut self.split, 70.0..=300.0)
                    .default_size(180.0)
                    .label("Outliner split")
                    .show(
                        ui,
                        |ui| {
                            ui.label("First pane");
                        },
                        |ui| {
                            ui.label("Second pane");
                        },
                    );
            },
        );

        caption(ui, "Accent picker");
        ui.add(
            AccentPicker::new(&mut self.accent, &[CORE, GROVE, STREAM, MUSLIN])
                .label("Accent preview")
                .names(true),
        );
        ui.add_enabled(
            false,
            AccentPicker::new(&mut self.accent.clone(), &[CORE, GROVE, STREAM, MUSLIN])
                .label("Disabled accent"),
        );

        caption(ui, "Scroll area");
        Scroll::vertical()
            .id_salt(("gallery-scroll", density.label()))
            .max_height(78.0)
            .framed(true)
            .show(ui, |ui| {
                for i in 0..14 {
                    ui.label(format!("Scrolled row {i}"));
                }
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

    fn show_modal(&mut self, ui: &mut egui::Ui, id: egui::Id) {
        if !self.modal_open {
            return;
        }
        let mut name = self.name.clone();
        let out = Modal::new("Rename layer")
            .id(id)
            .width(360.0)
            .show(ui.ctx(), |ui| {
                ui.label("Give the layer a new name. The old one stays in Undo.");
                ui.add(TextInput::new(&mut name).label("Name"));
            });
        self.name = name;
        if out.should_close {
            self.modal_open = false;
        }
    }
}

fn id_for_modal(density: Density) -> egui::Id {
    egui::Id::unique(("gallery-modal", density.label()))
}
