# Web adoption

OpenCodePers has two rendering paths and one design language.

- Native desktop apps use opencodepers-ui in Rust/egui.
- egui applications compiled to WebAssembly use the same Rust components in the browser.
- DOM-based web frontends use @opencodepers/ui-web for HTML, CSS and optional browser behaviours.

Do not create a third visual language for the browser. Match semantic roles, product accents, density, typography, spacing, focus and editor anatomy.

## DOM package

The framework-free package lives in packages/web. It has no framework runtime dependency and can be used in vanilla JavaScript, React, Vue, Svelte or server-rendered HTML. It provides browser-native interactions for tabs, splitters, command palettes, asset browsers, node graphs, keyframe lanes and notification dismissal.

~~~sh
npm install github:opencodepers/opencodepers-ui#main
~~~

~~~html
<link rel="stylesheet" href="./node_modules/@opencodepers/ui-web/packages/web/src/index.css">

<main class="op-ui" data-op-ui data-op-mode="dark"
      data-op-accent="openember" data-op-density="compact">
  <header class="op-topbar">
    <a class="op-brand" href="#">
      <span class="op-brand-mark">O</span> OpenEmber
    </a>
    <div class="op-topbar__tools">
      <button class="op-button" type="button">Open</button>
      <button class="op-button op-button--primary" type="button">Bake</button>
    </div>
  </header>

  <section class="op-workspace op-workspace--two-panels">
    <nav class="op-rail">...</nav>
    <aside class="op-panel op-panel--browser">...</aside>
    <section class="op-editor-region">
      <header class="op-editor__header">
        <h2 class="op-editor__title">Viewport</h2>
      </header>
      <div class="op-editor__body op-viewport"><canvas></canvas></div>
    </section>
  </section>
  <footer class="op-statusbar">Ready</footer>
</main>

<script type="module">
  import { mountOpenCodePersUI } from "./node_modules/@opencodepers/ui-web/packages/web/src/index.js";
  mountOpenCodePersUI(document);
</script>
~~~

For a bundler, use import @opencodepers/ui-web/styles.css and import mountOpenCodePersUI from the package root.

## Token mapping

Set data-op-mode, data-op-accent and data-op-density on the root. These correspond to the Rust Mode, Accent and Density types. Components use semantic CSS variables such as --op-surface, --op-control, --op-well, --op-text-muted and --op-accent-text. Shared components must not hard-code app colours.

The Rust palette remains the reference. A web smoke test checks the shared neutral values against crates/opencodepers-ui/src/tokens.rs.

## Workspace rules

- Give the viewport or document the largest region.
- Use a rail for top-level editor contexts, not every individual action.
- Panels have a header, scrollable body and optional footer. Keep the inspector label column stable.
- Use grouped toolbars and subtle dividers. Reserve filled buttons for primary actions.
- Put dense technical settings in collapsible sections. Keep units and numeric values aligned.
- On narrow screens, show the active editor with an explicit panel switcher. Do not shrink an entire desktop workspace into unusable columns.
- Respect prefers-reduced-motion and keyboard focus.

## Applying the system to the apps

**Grove and Stream:** their egui/WASM builds can keep the same Rust UI in the browser. Use the DOM package only for browser chrome or pages outside the egui canvas. Avoid wrapping a second toolbar or panel system around an already complete egui workspace.

**Muslin and OpenEmber:** their web frontends are DOM-based. Gradually replace duplicated layout-only chrome with the op-* primitives while keeping their existing solver, WebGL renderer, project model and app actions. Migrate one region at a time. Do not rewrite the working simulation or rendering layer to change the visual system.

The reference browser workspace is packages/web/demo/index.html.


## Current application adoption work

The first DOM integrations are being reviewed separately so their existing
browser regression suites remain independent:

- Muslin Web: https://github.com/opencodepers/muslin/pull/17
- OpenEmber Web: https://github.com/opencodepers/openember/pull/35

Both pin this package to a fixed commit, load the shared token and Primer bridge
stylesheets, synchronise dark/light mode, and copy the package into their
production web output. Their solver and rendering code remains untouched.
