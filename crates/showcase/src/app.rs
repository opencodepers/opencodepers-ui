//! Shell: application bar with theme, mode and density switching.

use crate::{gallery::Gallery, workspace::Workspace};
use eframe::egui::{self, Panel};
use opencodepers_ui::*;

const APPS: [Accent; 5] = [GROVE, STREAM, MUSLIN, CORE, OPENEMBER];

pub struct App {
    page: usize,
    app: usize,
    density: usize,
    dark: bool,
    motion: bool,
    workspace: Workspace,
    gallery: Gallery,
}

impl App {
    pub fn new(ctx: &egui::Context) -> Self {
        let app = Self {
            page: 0,
            app: 3,
            density: 1,
            dark: true,
            motion: true,
            workspace: Workspace::default(),
            gallery: Gallery::default(),
        };
        install(ctx, &app.theme());
        app
    }

    fn menus(&mut self, ui: &mut egui::Ui) {
        let w = &mut self.workspace;
        let motion = &mut self.motion;
        ui.scope(|ui| {
            ui.visuals_mut().widgets.inactive.weak_bg_fill = egui::Color32::TRANSPARENT;
            ui.visuals_mut().widgets.inactive.bg_stroke = egui::Stroke::NONE;
            ui.menu_button("File", |ui| {
                if ui.button("Reset project").clicked() {
                    *w = Workspace::default();
                }
            });
            ui.menu_button("Edit", |ui| {
                if ui
                    .add_enabled(
                        w.can_undo(),
                        egui::Button::new("Undo").shortcut_text("Ctrl+Z"),
                    )
                    .clicked()
                {
                    w.undo();
                }
                if ui
                    .add_enabled(
                        w.can_redo(),
                        egui::Button::new("Redo").shortcut_text("Ctrl+Shift+Z"),
                    )
                    .clicked()
                {
                    w.redo();
                }
                if ui
                    .add(egui::Button::new("Grow new seed").shortcut_text("Ctrl+G"))
                    .clicked()
                {
                    w.regrow();
                }
            });
            ui.menu_button("View", |ui| {
                if ui.button("Toggle ground grid").clicked() {
                    w.toggle_grid();
                }
                if ui.button("Toggle wireframe").clicked() {
                    w.toggle_wireframe();
                }
                ui.checkbox(motion, "Motion");
            });
        });
    }

    /// Switch page: 0 workspace, 1 components gallery. Used by `xtask/shots`.
    pub fn set_page(&mut self, page: usize) {
        self.page = page;
    }

    /// The gallery, for tools that reposition it.
    pub fn gallery_mut(&mut self) -> &mut Gallery {
        &mut self.gallery
    }

    /// Switch between dark and light mode. Used by `xtask/shots`.
    pub fn set_dark(&mut self, ctx: &egui::Context, dark: bool) {
        self.dark = dark;
        install(ctx, &self.theme());
    }

    fn theme(&self) -> Theme {
        let mode = if self.dark { Mode::Dark } else { Mode::Light };
        let mut t = Theme::new(APPS[self.app], mode, Density::ALL[self.density]);
        t.reduced_motion = !self.motion;
        t
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // A zoomed-out browser would draw text a few pixels tall. Stay at one
        // device pixel per point or above.
        #[cfg(target_arch = "wasm32")]
        {
            let native = ui.ctx().native_pixels_per_point().unwrap_or(1.0);
            let zoom = (1.0 / native).max(1.0);
            if (ui.ctx().zoom_factor() - zoom).abs() > 0.001 {
                ui.ctx().set_zoom_factor(zoom);
            }
        }
        let before = self.theme();
        let p = before.palette;
        let m = before.metrics;
        let bar = egui::Frame::new()
            .fill(p.surface)
            .inner_margin(egui::Margin::symmetric(12, 4));
        Panel::top("app-bar")
            .show_separator_line(false)
            .frame(bar)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    Icon::Layers.show(ui, m.icon + 2.0, p.accent_text);
                    ui.label(
                        egui::RichText::new("OpenCodePers")
                            .font(fonts::semibold(m.font))
                            .color(p.text),
                    );
                    ui.add(Badge::new("UI library"));
                    ui.separator();
                    self.menus(ui);
                    ui.add_space(m.gap * 3.0);
                    ui.add(Tabs::new(
                        &mut self.page,
                        &[Tab::new("Workspace"), Tab::new("Components")],
                    ));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let (icon, label) = if self.dark {
                            (Icon::Sun, "Light mode")
                        } else {
                            (Icon::Moon, "Dark mode")
                        };
                        if ui.add(IconButton::new(icon, label)).clicked() {
                            self.dark = !self.dark;
                        }
                        let names = Density::ALL.map(Density::label);
                        ui.add(
                            Dropdown::new("density", &mut self.density, &names)
                                .label("Density")
                                .width(m.label_col + 16.0),
                        )
                        .tooltip_with(Tooltip::new("Density").description(
                            "Changes control heights, padding, spacing and layout widths.",
                        ));
                        let themes = APPS.map(|a| a.name);
                        ui.add(
                            Dropdown::new("theme", &mut self.app, &themes)
                                .label("App theme")
                                .width(m.label_col),
                        )
                        .tooltip("App theme");
                    });
                });
            });
        // Contextual editor help and current operation state.
        Panel::bottom("status")
            .show_separator_line(false)
            .show(ui, |ui| {
                let hint = primitives::current_hint(ui.ctx())
                    .unwrap_or("Tab: next control   Hover a control to see what it does");
                let font = before.font(TextRole::Detail);
                StatusBar::new()
                    .left(|ui| {
                        ui.label(
                            egui::RichText::new(hint)
                                .font(font.clone())
                                .color(p.text_muted),
                        );
                    })
                    .right(|ui| {
                        ui.label(
                            egui::RichText::new(&self.workspace.status)
                                .font(font.clone())
                                .color(p.text_muted),
                        );
                    })
                    .show(ui);
            });
        let after = self.theme();
        if after != before {
            install(ui.ctx(), &after);
            ui.ctx().request_repaint();
        }
        if self.page == 0 {
            self.workspace.show(ui);
        } else {
            self.gallery.show(ui);
        }
    }
}
