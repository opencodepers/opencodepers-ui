# opencodepers-ui

The OpenCodePers design system for native desktop and browser apps. It has
two matching renderers: the Rust/egui crate for desktop and egui/WebAssembly
apps, and the framework-free @opencodepers/ui-web package for DOM-based web
frontends such as Muslin Web and OpenEmber Web. Both use the same semantic
palette, product accents, density scale, typography roles and editor anatomy.

## Try it

```sh
cargo run --release -p showcase      # native playground
python3 web/build.py                 # one-file browser build in web/dist/
```

The browser build uses the same Rust components compiled to WebAssembly. It
needs `rustup target add wasm32-unknown-unknown` and a `wasm-bindgen-cli`
version matching Cargo.lock. See [the web build guide](docs/WEB.md) for using
the same component set in browser versions of Grove, Stream, Muslin and
OpenEmber.

## Web UI

The DOM web package is available from the repository root as
@opencodepers/ui-web. It includes semantic CSS tokens, responsive editor
layouts, controls, inspector rows, tabs, tables, status bars and optional
keyboard/pointer behaviours. It has no runtime framework dependency.

See [Web adoption](docs/web-adoption.md) and the browser reference at
[packages/web/demo/index.html](packages/web/demo/index.html).

## Install

From a local checkout next to your app:

```toml
opencodepers-ui = { path = "../opencodepers-ui/crates/opencodepers-ui" }
```

From GitHub, pinned to a release tag (recommended):

```toml
opencodepers-ui = { git = "https://github.com/opencodepers/opencodepers-ui", tag = "v0.2.0" }
```

Or track a branch: `git = "https://github.com/opencodepers/opencodepers-ui", branch = "main"`.

Your app must use **egui 0.38**. Two egui versions cannot share widgets.
Moving an existing app onto the kit? Follow [docs/ADOPTION.md](docs/ADOPTION.md).

## Components

42 components in the current design branch, including controls for
high-density creative applications:

| Group | Components |
|---|---|
| Actions | Button, IconButton, Toolbar, CommandPalette |
| Numeric and text | TextInput, NumberInput, VectorInput, RangeInput, Slider |
| Selection | Checkbox, Toggle, Radio / RadioGroup, Segmented, Dropdown, Tabs, AccentPicker |
| Data and panels | AssetBrowser, NodeCanvas, ListRow, TreeView, DataTable, SectionHeader, Scroll, Splitter, Modal, ContextMenu, Popover |
| Workspace | DockSpace, EditorTabBar |
| Animation and curves | Timeline, TimelineTrackEditor, CurveEditor |
| Appearance | ColorInput, ColorRamp |
| Feedback and status | Badge, ProgressBar, Spinner, Banner, StatusBar, ToastHost, Tooltip |
| Diagnostics | ProfilerPanel |

## Use

```rust
use opencodepers_ui::*;

// At start-up, and again whenever the user changes theme or density.
install(&cc.egui_ctx, &Theme::new(GROVE, Mode::Dark, Density::Compact));

// In your UI code.
ui.add(Button::primary("Grow tree").icon(Icon::Play));
ui.add(Slider::new(&mut spread, 5.0..=80.0).unit("°").inline("Spread"));
```

Import from the root (`opencodepers_ui::Button`) or from the component's own
module (`opencodepers_ui::components::button::Button`). Unused components are
removed by the linker.

`install` styles egui's own widgets too, and replaces the context's font set
with Inter and Source Code Pro. If your app ships its own fonts (CJK coverage,
for example), turn that off with `default-features = false`; your fonts stay
as they are.

## Architecture

| Layer | Where | Rule |
|---|---|---|
| Core | `tokens`, `theme`, `fonts`, `icons`, `primitives` | the only place with colours, sizes and durations |
| Components | `components/*` | read the theme; no app knowledge |
| Themes | `Accent` values | change tokens, never component code |

The only runtime dependency is `egui`.

## Docs

- [Adoption guide](docs/ADOPTION.md): move a Rust app onto the kit by git tag, step by step
- [Web adoption](docs/web-adoption.md): use the matching browser renderer in DOM apps
- [Web build guide](docs/WEB.md): compile the same egui component system for browsers
- [Design language](docs/design-language.md): Spectrum 2 clarity + Blender workspace principles
- [Workspace examples](docs/workspace-examples.md): suggested layouts for the creative apps
- [UX guide](docs/ux.md): layout, interaction, wording, accessibility
- [Typography](docs/typography.md)
- [Components](docs/components.md): APIs, examples, keyboard behaviour
- [Theming and density](docs/theming.md)
- [Changelog](CHANGELOG.md)
- [Screenshots](docs/shots/showcase/)
- [Next batch](docs/next-batch.md)

## Checks

```sh
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked -p opencodepers-ui
cargo build --locked -p showcase
```

Screenshots (`docs/shots/showcase/`) come from `xtask/shots`, a standalone
maintainer tool. It renders headlessly through egui_kittest's wgpu backend
(CPU adapter; on Linux install `mesa-vulkan-drivers`):

```sh
cargo run --manifest-path xtask/shots/Cargo.toml -- docs/shots/showcase
```

## Licence

MIT. Fonts are SIL OFL 1.1.
