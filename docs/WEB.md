# Browser builds

The component library is the same Rust crate on desktop and in the browser.
It is built on egui rather than HTML elements, so a browser build renders the
same controls, panels, dock spaces, node graphs and timelines into an
interactive canvas through WebAssembly.

This is a good fit for Grove, Stream, Muslin and OpenEmber: they are editor
workspaces with dense panels and canvases, and should not need a second
TypeScript implementation of every control.

## What is shared

The following stay in the shared Rust application and UI crate:

- `opencodepers-ui` widgets, themes, spacing, typography and icons.
- Workspace composition: DockSpace, Splitter, EditorTabBar and StatusBar.
- Editor interactions: TreeView, AssetBrowser, DataTable, NodeCanvas,
  CurveEditor, Timeline and TimelineTrackEditor.
- App state and the domain logic that can compile to `wasm32-unknown-unknown`.

An `eframe::App` implementation can be the same on desktop and web. Only the
entry point and services that talk to the operating system need platform
specific code.

## Build the browser version

Install the browser target and the `wasm-bindgen` CLI version pinned by this
repository's Cargo.lock:

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.131 --locked
python3 web/build.py
```

The result is a self-contained HTML file at `web/dist/playground.html`. It
contains the generated JavaScript glue and a gzip-compressed WebAssembly
module. Serve the output over HTTP (rather than opening the file directly):

```sh
python3 -m http.server 8000 --directory web/dist
```

Then open `http://localhost:8000/playground.html`.

The wasm-bindgen CLI version must match the `wasm-bindgen` crate version in
Cargo.lock. When that lockfile version changes, update the install command in
`.github/workflows/ci.yml` and this guide in the same commit.

## Use the same component crate in an app

Keep the UI dependency shared. Select native or browser eframe features by
target so browser builds do not enable X11 or Wayland window backends:

```toml
[dependencies]
opencodepers-ui = { git = "https://github.com/opencodepers/opencodepers-ui", tag = "v0.2.0" }

[target.'cfg(not(target_arch = "wasm32"))'.dependencies]
eframe = { version = "0.38", default-features = false, features = ["default_fonts", "glow", "x11", "wayland"] }

[target.'cfg(target_arch = "wasm32")'.dependencies]
eframe = { version = "0.38", default-features = false, features = ["default_fonts", "glow"] }
wasm-bindgen = "0.2"
wasm-bindgen-futures = "0.4"
web-sys = { version = "0.3", features = ["Window", "Document", "Element", "Node", "HtmlCanvasElement"] }
```

The browser entry point starts the same app on a canvas with Eframe's
WebRunner. This is the small pattern used in `crates/showcase/src/main.rs`:

```rust
#[cfg(target_arch = "wasm32")]
fn main() {
    use wasm_bindgen::JsCast as _;

    wasm_bindgen_futures::spawn_local(async {
        let document = web_sys::window()
            .and_then(|window| window.document())
            .expect("browser document is available");
        let canvas = document
            .get_element_by_id("app")
            .and_then(|element| element.dyn_into::<web_sys::HtmlCanvasElement>().ok())
            .expect("the page contains a canvas with id=app");

        eframe::WebRunner::new()
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(|cc| {
                    let theme = opencodepers_ui::Theme::new(
                        opencodepers_ui::GROVE,
                        opencodepers_ui::Mode::Dark,
                        opencodepers_ui::Density::Compact,
                    );
                    opencodepers_ui::install(&cc.egui_ctx, &theme);
                    Ok(Box::new(MyApp::new(&cc.egui_ctx)))
                }),
            )
            .await
            .expect("start the browser application");
    });
}
```

Keep the native entry point under `#[cfg(not(target_arch = "wasm32"))]`.
The app's `eframe::App` implementation, components and project state can be
shared as long as their dependencies also compile for wasm.

## Keep platform services outside the UI crate

The UI kit deliberately has no filesystem, networking, database or browser
API dependency. It renders controls and reports user actions; the application
decides what those actions do.

For example, do not make a shared button call `std::fs` directly. Route the
operation through an app-owned service:

```rust
trait ProjectStorage {
    fn save_project(&self, name: &str, bytes: &[u8]) -> Result<(), String>;
}
```

Provide a native implementation using the filesystem and a browser
implementation using browser storage or a server API. Keep those adapters
behind target-specific modules:

```rust
#[cfg(not(target_arch = "wasm32"))]
mod storage_native;

#[cfg(target_arch = "wasm32")]
mod storage_web;
```

The same pattern applies to:

- File open/save: native paths on desktop; browser file input, downloads or
  File System Access API in the browser.
- Preferences and recent projects: native config directories on desktop;
  IndexedDB or server-backed settings in the browser.
- Network services: shared app-level traits with native and browser clients.
- Background work: native threads on desktop; Web Workers or async browser
  tasks where the browser requires them.
- GPU and rendering: choose a renderer supported by the target; do not assume
  a native Vulkan/DirectX context exists in a browser.

These are application adapters, not UI components. Avoid adding
`web-sys`, `wasm-bindgen` or browser storage dependencies to
`opencodepers-ui` itself.

## Browser-specific design checks

The web target is not only a compile switch. Test the actual editor in a
browser at common desktop and laptop sizes, plus a narrow viewport. In
particular:

- Keep the viewport canvas flexible and allow side panels to collapse or
  resize. Do not assume a desktop window has a fixed minimum width.
- Test keyboard shortcuts with browser and operating-system shortcuts;
  avoid capturing browser-wide shortcuts unless the editor has focus.
- Test pointer capture, mouse wheel, touch gestures and trackpad zoom on the
  canvas and inside nested scroll areas.
- Make long-running generation, simulation and export operations yield to the
  browser event loop. A blocking CPU loop can freeze the whole page.
- Provide visible progress and cancellation for expensive work.
- Check asset loading paths, fonts, downloads and save/restore without assuming
  the process has a writable local working directory.
- Test browser zoom and high-DPI displays; the showcase already keeps text at
  a legible point size on high-density displays.

## What this browser target is — and is not

This builds the egui interface into a WebAssembly-powered canvas. It does not
turn egui widgets into native HTML inputs or React components. That is
intentional for the editor-style apps: the same Rust layout and interaction
code is reused across desktop and browser builds.

Use a separate DOM layer only when a feature genuinely needs browser-native
elements (for example, authentication forms, semantic document content or a
complex native file picker). Keep it as a small host integration around the
shared Rust editor rather than recreating the design system a second time.

## Continuous integration

The CI workflow builds `web/dist/playground.html` for every pull request and
stores it as the `opencodepers-ui-browser-playground` artifact. This checks
the full WASM compile and wasm-bindgen packaging path, in addition to the
native format, Clippy, test and showcase checks.
