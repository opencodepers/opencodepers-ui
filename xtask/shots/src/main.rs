//! Renders the showcase headlessly and writes PNGs to an output directory.
//!
//! Run from the repository root:
//!
//! ```sh
//! cargo run --manifest-path xtask/shots/Cargo.toml -- [out_dir]
//! ```
//!
//! The renderer is egui_kittest's wgpu backend, which picks a CPU adapter
//! (Mesa lavapipe on Linux). It needs `libvulkan` and `mesa-vulkan-drivers`.
//! Each gallery shot opens one component page by name.

use eframe::egui::{self, pos2, vec2};
use egui_kittest::Harness;
use showcase::app::App;
use std::path::PathBuf;

struct Shot {
    name: &'static str,
    width: f32,
    height: f32,
    dark: bool,
    page: usize,
    /// Gallery page to open, by its sidebar name.
    component: Option<&'static str>,
}

const SHOTS: &[Shot] = &[
    Shot {
        name: "workspace-1440x900",
        width: 1440.0,
        height: 900.0,
        dark: true,
        page: 0,
        component: None,
    },
    Shot {
        name: "workspace-1280x800",
        width: 1280.0,
        height: 800.0,
        dark: true,
        page: 0,
        component: None,
    },
    Shot {
        name: "gallery-1440x900",
        width: 1440.0,
        height: 900.0,
        dark: true,
        page: 1,
        component: Some("Button"),
    },
    Shot {
        name: "gallery-1280x800",
        width: 1280.0,
        height: 800.0,
        dark: true,
        page: 1,
        component: Some("Number input"),
    },
    Shot {
        name: "gallery-1440x900-banner",
        width: 1440.0,
        height: 900.0,
        dark: true,
        page: 1,
        component: Some("Banner"),
    },
    Shot {
        name: "light-theme-1440x900",
        width: 1440.0,
        height: 900.0,
        dark: false,
        page: 1,
        component: Some("Badge"),
    },
    Shot {
        name: "dark-theme-1440x900",
        width: 1440.0,
        height: 900.0,
        dark: true,
        page: 1,
        component: Some("Badge"),
    },
];

fn render(shot: &Shot, out: &PathBuf) -> Result<(), String> {
    let mut harness = Harness::builder()
        .with_size(vec2(shot.width, shot.height))
        .with_pixels_per_point(1.0)
        .wgpu()
        .build_eframe(|cc| {
            let mut app = App::new(&cc.egui_ctx);
            app.set_page(shot.page);
            app.set_dark(&cc.egui_ctx, shot.dark);
            if let Some(name) = shot.component {
                app.gallery_mut().select(name);
            }
            app
        });
    // A few passes: fonts, layout, then the settled frame.
    harness.run_steps(6);
    // Park the pointer in a neutral corner so no hover state is captured.
    harness.hover_at(pos2(shot.width - 4.0, shot.height - 4.0));
    harness.run_steps(3);
    let image = harness.render()?;
    let path = out.join(format!("{}.png", shot.name));
    image.save(&path).map_err(|e| e.to_string())?;
    println!("{}  {}x{}", path.display(), image.width(), image.height());
    Ok(())
}

fn main() {
    let out = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("docs/shots/0.3.0"));
    std::fs::create_dir_all(&out).expect("create output directory");
    let mut failed = false;
    for shot in SHOTS {
        if let Err(e) = render(shot, &out) {
            eprintln!("{}: {e}", shot.name);
            failed = true;
        }
    }
    if failed {
        std::process::exit(1);
    }
    // Keep the egui import used even if SHOTS changes.
    let _ = egui::Vec2::ZERO;
}
