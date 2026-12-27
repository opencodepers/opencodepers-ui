# Adopting opencodepers-ui

How to move an existing egui 0.38 desktop app onto the kit, pinned to a
release tag. Each step builds and runs on its own.

## 0. Requirements

| | |
|---|---|
| Rust | 1.85 or newer (the kit uses edition 2024) |
| egui | **0.38**, exactly. Two egui versions cannot share widgets. |
| eframe | 0.38 for the showcase; the crate itself only needs `egui`. |

Check your app's `egui` and `eframe` versions first (`cargo tree -i egui`).

## 1. Pin the kit by tag

In your app's `Cargo.toml`:

```toml
[dependencies]
egui = { version = "0.38", default-features = false }
# ... your other dependencies
opencodepers-ui = { git = "https://github.com/opencodepers/opencodepers-ui", tag = "v0.2.0" }
```

Notes:

- Keep `egui = "0.38"` in your own manifest too, at the same 0.38.x line
  (currently 0.38.1). If your app used a git revision of egui, pin the same
  revision as the kit's `Cargo.lock`.
- A tag is immutable. To upgrade later, change the tag string (for example to
  `v0.2.1`) and run `cargo update -p opencodepers-ui`; nothing else changes.
- Forks or local checkouts can use `path = "../opencodepers-ui/crates/opencodepers-ui"`.
- The first build fetches the repository once and caches it under
  `~/.cargo/git`. CI machines need network access for that first build.

Then run `cargo build` before changing any code. If it fails, it is almost
always a second egui version; fix that first.

## 2. Before and after: a small window

Before — an egui 0.38 `eframe::App` with hand-rolled widgets and colours:

```rust
struct App {
    name: String,
    snap: bool,
    spread: f64,
    message: Option<String>,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Rename layer");
            ui.horizontal(|ui| {
                ui.label("Name");
                ui.text_edit_singleline(&mut self.name);
            });
            ui.checkbox(&mut self.snap, "Snap to grid");
            ui.add(egui::Slider::new(&mut self.spread, 5.0..=80.0).text("Spread"));
            if ui.button("Save").clicked() {
                self.message = Some(format!("Saved {}", self.name));
            }
            if let Some(m) = &self.message {
                ui.colored_label(egui::Color32::LIGHT_GREEN, m);
            }
        });
    }
}
```

After — the same window built from the kit:

```rust
use opencodepers_ui::*;

struct App {
    name: String,
    snap: bool,
    spread: f64,
    message: Option<String>,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let p = ui.theme().palette;
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(p.surface).inner_margin(16))
            .show(ui, |ui| {
                ui.label(egui::RichText::new("Rename layer").font(fonts::semibold(16.0)).color(p.text));
                ui.add(TextInput::new(&mut self.name).label("Name"));
                ui.add(Checkbox::new(&mut self.snap).label("Snap to grid"));
                ui.add(Slider::new(&mut self.spread, 5.0..=80.0).inline("Spread").unit("°"));
                if ui.add(Button::primary("Save")).clicked() {
                    self.message = Some(format!("Saved {}", self.name));
                }
                if let Some(m) = &self.message {
                    Banner::new(m).tone(BannerTone::Accent).show(ui);
                }
            });
    }
}
```

The labels, roles, keyboard behaviour and contrast now come from the kit.
Components that need no label argument (checkbox, slider, radio and radio
group) take `.label("..")` or `.inline("..")` so screen readers still name
them.

## 3. Install the theme once, and on every change

Call `install` before the first frame, from the eframe creation closure:

```rust
fn main() -> eframe::Result {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "My app",
        options,
        Box::new(|cc| {
            opencodepers_ui::install(
                &cc.egui_ctx,
                &opencodepers_ui::Theme::new(GROVE, Mode::Dark, Density::Compact),
            );
            Ok(Box::new(App::default()))
        }),
    )
}
```

`install` is cheap and idempotent: it loads the fonts once, stores the theme,
and restyles egui's own widgets (labels, menus, scroll bars, text styles).
When the user changes accent, density or mode, call `install` again with the
new `Theme`; the next frame is repainted in it. In the showcase this is done
by comparing the theme before and after the frame:

```rust
let after = self.theme();
if after != before {
    install(ui.ctx(), &after);
    ui.ctx().request_repaint();
}
```

## 4. Swap accent, density and theme

All three are fields of `Theme`; nothing in your code names a colour directly.

```rust
use opencodepers_ui::*;

// App identity: CORE, GROVE, STREAM, MUSLIN, OPENEMBER, or your own Accent value.
let accent = STREAM;

// Mode.
let mode = Mode::Light;

// Density: Comfortable, Compact or Dense.
let density = Density::Compact;

install(ui.ctx(), &Theme::new(accent, mode, density));
```

To let the user pick the accent, add the `AccentPicker` component:

```rust
const ACCENTS: [Accent; 5] = [CORE, GROVE, STREAM, MUSLIN, OPENEMBER];
let mut index = 0usize; // remember it in your app state
ui.add(AccentPicker::new(&mut index, &ACCENTS).label("App accent").names(true));
install(ui.ctx(), &Theme::new(ACCENTS[index], mode, density));
```

To apply a different theme to one part of the window (a dense sidebar, for
example), use `theme::scope`:

```rust
opencodepers_ui::theme::scope(ui, ui.theme().with_density(Density::Dense), |ui| {
    // widgets here read the dense metrics
});
```

### A custom accent

```rust
pub const TERRANE: Accent = Accent {
    name: "Terrane",
    fill: 0x8A6116,    // filled controls; white text on it must reach 4.5:1
    on_dark: 0xF0B84A, // accent lines and text on dark panels; 4.5:1 on dark surfaces
};
```

Run the contrast test after adding one (see `docs/theming.md`).

### Theme tokens in your own code

When you draw custom UI, read from the theme instead of hard-coding values:

```rust
let theme = ui.theme();
let p = theme.palette; // text, text_muted, text_faint, surface, well, accent, accent_text, danger_text(), ..
let m = theme.metrics; // control, pad, gap, icon, font, panel_pad, label_col, toggle_h ..
ui.label(egui::RichText::new("Branches").color(p.text_muted).font(theme.font(TextRole::Detail)));
ui.add_space(m.gap);
```

## 5. Gotchas

### egui must be 0.38

The kit draws with egui 0.38's API (`Panel::top(...).show(ui, ..)` receives
`&mut Ui`, `App::ui` is the entry point, `egui::Modal`, `Popup`, `Id::unique`,
`Role::Splitter`). Check:

- If `cargo build` reports `expected &mut Ui, found &Context` or duplicate
  `egui` crates, one dependency still pins another egui minor version. Run
  `cargo tree -i egui` and unify.
- Depend on the kit without enabling egui features it does not use; the kit
  sets `egui = { version = "0.38", default-features = false }`. Your app's
  own egui features (for example `default_fonts` in eframe) still apply
  because Cargo unifies features.
- `egui_kittest = "0.38"` if you want tests like the kit's own.

### Fonts

`install` replaces the context's font set with Inter and Source Code
Pro (and a mono face for `TextRole::Code`). Text rendered by your app in
those families switches font on the first frame, so:

- Text metrics and wrapping change a little. Give fixed-width labels a few
  extra points if they were measured for egui's default font.
- If your app needs glyphs the bundled fonts do not cover (CJK, for example),
  turn the font replacement off and keep your own fonts. In `Cargo.toml`:

  ```toml
  opencodepers-ui = { git = "https://github.com/opencodepers/opencodepers-ui", tag = "v0.2.0", default-features = false }
  ```

  The `fonts::regular/medium/semibold/mono` helpers still return `FontId`s
  with the right families; install your font files under the family names the
  kit expects (see `crates/opencodepers-ui/src/fonts.rs`), or use
  `egui::FontFamily::Proportional` in your own `RichText`.
- Do not call `ctx.set_fonts` after `install` unless you mean to replace the
  kit's fonts too; the next `install` call will load them again.

### Panel spacing

`install` also sets egui's global style, not just the kit's widgets:
`item_spacing` and `button_padding` follow the density's `gap` and `pad`,
`interact_size` follows `control`, `icon_width` follows `icon`,
`animation_time` follows `reduced_motion`, and `selectable_labels` is off.

What that means in practice:

- Hand-spaced horizontal rows get tighter at Compact and Dense. Where you
  hard-coded numbers, read `ui.theme().metrics` instead (`m.gap`, `m.pad`,
  `m.control`, `m.panel_pad`), and the layout follows density automatically.
- Panels (`egui::Panel::top/bottom/left/right`, `CentralPanel`) are not
  created by the kit. Give them `Frame::new().fill(p.canvas)` or
  `fill(p.surface)` yourself; otherwise egui's default panel fill shows.
- `Theme::apply` sets visuals for egui's own widgets, so a plain
  `ui.checkbox` or `ui.text_edit_singleline` inherits the kit's colours and
  corner radius even before you replace it with `Checkbox` / `TextInput`.
- `reduced_motion = true` on the theme turns off hover/state animation,
  section animation and the spinner, and sets egui's `animation_time` to 0.
  Popups still open instantly.
- `style.spacing.scroll` is set by the theme, so plain `egui::ScrollArea`s
  also get the slim solid scroll bar. Use `Scroll` when you want the framed
  well, max size or forced offset as well.

### Popups and modals

`Modal` and `ContextMenu` draw in egui layers above your window; show them
from the same `Ui` that produced the triggering response (`Modal::show` takes
`ui.ctx()`). A modal with a title shared by two windows needs `.id((..))`
so the two do not fight over one open state.

### Accessibility

Components expose roles and names through egui's accesskit tree. Wrap
labelled controls with `property_row(ui, "Height", |ui| ..)` to get the
aligned label column and a named control. Plain `ui.label` text next to a
control is not read as its name.

## 6. Checklist

- [ ] `egui = "0.38"` in the app manifest, and `cargo tree -i egui` shows one version.
- [ ] `opencodepers-ui = { git = "..", tag = "v0.2.0" }`.
- [ ] `install(&cc.egui_ctx, &Theme::new(..))` on start and on every theme change.
- [ ] Fonts: either keep the bundled ones, or `default-features = false` and supply your own.
- [ ] Hard-coded spacing replaced with `ui.theme().metrics` where density should apply.
- [ ] Panels given `Frame::new().fill(p.canvas / p.surface)`.
- [ ] `cargo test` passes; run `cargo clippy --all-targets -- -D warnings`.

## 7. Upgrading later

1. Read `CHANGELOG.md` for the new tag.
2. Change the tag in `Cargo.toml`.
3. `cargo update -p opencodepers-ui` then `cargo build`.
4. The kit keeps existing public items working across minor releases; the
   changelog lists any addition.
