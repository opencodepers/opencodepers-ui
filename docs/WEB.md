# Browser builds

There are two supported browser renderers. Pick the one that suits the
software rather than forcing every app into one rendering model.

| Renderer | Best for | Technology |
|---|---|---|
| WASM canvas | Reusing the exact Rust editor on desktop and web | The same egui components compiled to WebAssembly through Eframe WebRunner |
| DOM web package | Browser-first interfaces, HTML forms and React/Next.js pages | Semantic HTML, CSS design tokens and a small optional JavaScript behaviour layer |

Both follow the same product accents, semantic palette roles, density modes,
typography roles, focus treatment and editor-region anatomy. Their widgets
are separate renderers; the DOM package is not a React wrapper around egui.

For Grove, Stream, Muslin and OpenEmber, use the WASM path when the browser
version should behave like the desktop editor. Use the DOM package for
browser-native surfaces, responsive application shells, account/settings
pages or web-only workflows.

## What is shared in Rust

The Rust crate stays framework-free and egui-only:

- `opencodepers-ui` widgets, themes, spacing, typography and icons.
- Workspace composition: DockSpace, Splitter, EditorTabBar and StatusBar.
- Editor interactions: TreeView, AssetBrowser, DataTable, NodeCanvas,
  CurveEditor, Timeline and TimelineTrackEditor.
- App state and domain logic that can compile to `wasm32-unknown-unknown`.

An `eframe::App` implementation can be the same on desktop and WASM. Only the
entry point and services that talk to the operating system need platform
specific code.

## Build the WASM canvas version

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

## Use the same component crate in an eframe app

Keep the UI dependency shared. Select native or browser eframe features by
target so browser builds do not enable X11 or Wayland window backends:

```toml
[dependencies]
opencodepers-ui = { git = "https://github.com/opencodepers/opencodepers-ui", tag = "v0.3.0" }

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

## Use the DOM web package

Install the framework-free companion package from the repository:

```sh
npm install github:opencodepers/opencodepers-ui#main
```

With Vite, Next.js or another bundler:

```js
import "@opencodepers/ui-web/styles.css";
import { mountOpenCodePersUI, syncOpenCodePersMode } from "@opencodepers/ui-web";

const uiRoot = document.querySelector("[data-op-ui]");
const unmount = mountOpenCodePersUI(uiRoot);
const unwatchTheme = syncOpenCodePersMode(uiRoot);
```

The root page uses semantic HTML classes and data attributes:

```html
<div class="op-ui" data-op-ui data-op-mode="dark"
     data-op-accent="grove" data-op-density="compact">
  <section class="op-app op-app--viewport">
    <header class="op-topbar">
      <span class="op-brand">Grove</span>
    </header>
    <main class="op-workspace op-workspace--canvas">
      <section class="op-editor-region">
        <div class="op-editor__body">
          <!-- The application owns the canvas or DOM editor content. -->
        </div>
      </section>
    </main>
  </section>
</div>
```

For React, call the behaviour mount from an effect and return its cleanup
function. The package has no React dependency; React only renders the HTML:

```jsx
import { useEffect, useRef } from "react";
import "@opencodepers/ui-web/styles.css";
import { mountOpenCodePersUI } from "@opencodepers/ui-web";

export function GroveShell() {
  const root = useRef(null);

  useEffect(() => {
    if (!root.current) return;
    return mountOpenCodePersUI(root.current);
  }, []);

  return (
    <div ref={root} className="op-ui"
         data-op-ui data-op-mode="dark"
         data-op-accent="grove" data-op-density="compact">
      <button className="op-button op-button--primary" type="button">
        Generate
      </button>
    </div>
  );
}
```

The package includes the responsive workspace shell, panels, rails, controls,
property rows, tabs, tables, badges, dialogs, splitters, status bars and
mobile panel switching. Its optional DOM behaviour layer also supports command
palettes, searchable asset browsers, node-canvas pan/zoom and socket events,
keyframe manipulation, sortable/filterable tables, editable curve graphs and
dismissible toasts. These interactions emit app-owned custom events rather
than assuming a project model or execution engine. See [packages/web/README.md](../packages/web/README.md) and
[the live DOM demo](../packages/web/demo/index.html).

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

## What the two browser renderers are — and are not

The WASM target builds egui into a WebAssembly-powered canvas. It does not
turn egui widgets into native HTML inputs. That is intentional when you want
to reuse the exact Rust editor layout and interactions.

The DOM package is the browser-native companion. Its HTML controls and
responsive CSS work naturally with React, Next.js or plain HTML, but it does
not execute Rust component code. Both renderers share design tokens and
product styling, while keeping platform-appropriate interaction semantics.

## Continuous integration

The CI workflow runs the DOM package's Node tests and syntax check, and builds
`web/dist/playground.html` for every pull request. The WASM page is stored as
the `opencodepers-ui-browser-playground` artifact. This checks both browser
renderers in addition to native format, Clippy, unit tests and the showcase.
