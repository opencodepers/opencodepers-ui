//! The OpenCodePers UI playground: `cargo run -p showcase`.
//! The same code builds for the browser with `web/build.sh`.

mod app;
mod gallery;
mod tree;
mod workspace;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1360.0, 840.0])
            .with_min_inner_size([900.0, 560.0]),
        ..Default::default()
    };
    eframe::run_native(
        "OpenCodePers UI",
        options,
        Box::new(|cc| Ok(Box::new(app::App::new(&cc.egui_ctx)))),
    )
}

#[cfg(target_arch = "wasm32")]
fn main() {
    use wasm_bindgen::JsCast as _;
    wasm_bindgen_futures::spawn_local(async {
        let document = web_sys::window()
            .and_then(|w| w.document())
            .expect("no document");
        let canvas = document
            .get_element_by_id("app")
            .and_then(|e| e.dyn_into::<web_sys::HtmlCanvasElement>().ok())
            .expect("no #app canvas");
        let result = eframe::WebRunner::new()
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(|cc| Ok(Box::new(app::App::new(&cc.egui_ctx)))),
            )
            .await;
        if let Some(el) = document.get_element_by_id("status") {
            match result {
                Ok(()) => el.remove(),
                Err(e) => el.set_text_content(Some(&format!("Could not start: {e:?}"))),
            }
        }
    });
}
