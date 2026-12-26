//! Renders the showcase headlessly and writes PNGs to `docs/shots/showcase/`.
//!
//! Run from the repository root:
//!
//! ```sh
//! cargo run --manifest-path xtask/shots/Cargo.toml -- [out_dir]
//! ```
//!
//! The renderer is egui_kittest's wgpu backend, which picks a CPU adapter
//! (Mesa lavapipe on Linux). It needs `libvulkan` and `mesa-vulkan-drivers`.
//! When a scroll option is set, the gallery is drawn at that offset first,
//! so the tool controls what each shot shows.

use eframe::egui::{self, pos2, vec2};
use egui_kittest::Harness;
use showcase::app::App;
use std::path::PathBuf;

struct Shot {
    name: &'static str,
    width: f32,
    height: f32,
    page: usize,
    /// Gallery scroll offset (points). None = the top.
    scroll: Option<f32>,
}

const SHOTS: &[Shot] = &[
    Shot {
        name: "workspace-1440x900",
        width: 1440.0,
        height: 900.0,
        page: 0,
        scroll: None,
    },
    Shot {
        name: "workspace-1280x800",
        width: 1280.0,
        height: 800.0,
        page: 0,
        scroll: None,
    },
    Shot {
        name: "gallery-1440x900",
        width: 1440.0,
        height: 900.0,
        page: 1,
        scroll: Some(520.0),
    },
    Shot {
        name: "gallery-1280x800",
        width: 1280.0,
        height: 800.0,
        page: 1,
        scroll: Some(520.0),
    },
    Shot {
        name: "gallery-1440x900-lower",
        width: 1440.0,
        height: 900.0,
        page: 1,
        scroll: Some(1090.0),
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
            if let Some(y) = shot.scroll {
                app.gallery_mut().scroll = Some(vec2(0.0, y));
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
        .unwrap_or_else(|| PathBuf::from("docs/shots/showcase"));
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
