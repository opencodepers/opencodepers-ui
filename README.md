# opencodepers-ui

The OpenCodePers design system for native desktop apps, built on
[egui](https://github.com/emilk/egui) 0.38. It is a Rust crate (Stream, Grove
and Muslin are Rust apps, so there is no npm package).

## Try it

```sh
cargo run --release -p showcase      # native playground
python3 web/build.py                 # one-file browser build in web/dist/
```

The browser build needs `rustup target add wasm32-unknown-unknown` and
`cargo install wasm-bindgen-cli --version <version in Cargo.lock>`.

## Install

From a local checkout next to your app:

```toml
opencodepers-ui = { path = "../opencodepers-ui/crates/opencodepers-ui" }
```

Once this repository is on GitHub (pin a tag or revision for releases):

```toml
opencodepers-ui = { git = "https://github.com/opencodepers/opencodepers-ui" }
```

Your app must use **egui 0.38**. Two egui versions cannot share widgets.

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
with Source Sans 3 and Source Code Pro. If your app ships its own fonts (CJK coverage,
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

- [UX guide](docs/ux.md): layout, interaction, wording, accessibility
- [Typography](docs/typography.md)
- [Components](docs/components.md): APIs, examples, keyboard behaviour
- [Theming and density](docs/theming.md)
- [Next batch](docs/next-batch.md)

## Checks

```sh
cargo test -p opencodepers-ui
cargo clippy --all-targets
```

## Licence

MIT. Fonts are SIL OFL 1.1.
