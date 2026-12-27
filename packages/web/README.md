# @opencodepers/ui-web

The browser-side implementation of the OpenCodePers design system.

It sits beside the Rust/egui crate:

- Native desktop apps use opencodepers-ui.
- Rust/egui applications compiled to WebAssembly use the same Rust components in the browser.
- DOM-based web applications use this package with HTML, CSS and a small optional JavaScript behaviour layer.

The DOM renderer mirrors semantic palette roles, product accents, density
modes, typography roles, focus treatment and editor-region anatomy from the
Rust crate. The package itself has no framework or runtime dependency.

## Install from GitHub

The npm package metadata lives at the repository root:

~~~sh
npm install github:opencodepers/opencodepers-ui#main
~~~

Pin a release tag for a production application instead of tracking a moving branch.

## Use without a bundler

~~~html
<link rel="stylesheet" href="./node_modules/@opencodepers/ui-web/packages/web/src/index.css">

<div class="op-ui" data-op-ui data-op-mode="dark"
     data-op-accent="grove" data-op-density="compact">
  <button class="op-button op-button--primary" type="button">Generate</button>
  <span class="op-badge op-badge--success">Ready</span>
</div>

<script type="module">
  import { mountOpenCodePersUI } from "./node_modules/@opencodepers/ui-web/packages/web/src/index.js";
  mountOpenCodePersUI(document);
</script>
~~~

With a bundler, use the package exports:

~~~js
import "@opencodepers/ui-web/styles.css";
import { mountOpenCodePersUI, syncOpenCodePersMode } from "@opencodepers/ui-web";

const unmount = mountOpenCodePersUI(document);
const unwatchTheme = syncOpenCodePersMode(document.body);
// Call both cleanup functions when the app is unmounted.
~~~

Call the returned function when removing the mounted application root.

### React / Next.js

The package has no React runtime dependency. Render the same semantic HTML in
your framework and attach its optional delegated behaviours from an effect:

~~~jsx
import { useEffect, useRef } from "react";
import "@opencodepers/ui-web/styles.css";
import { mountOpenCodePersUI } from "@opencodepers/ui-web";

export function Workspace() {
  const root = useRef(null);

  useEffect(() => {
    if (!root.current) return;
    return mountOpenCodePersUI(root.current);
  }, []);

  return (
    <div ref={root} className="op-ui" data-op-ui
         data-op-mode="dark" data-op-accent="grove"
         data-op-density="compact">
      <button className="op-button op-button--primary" type="button">
        Generate
      </button>
    </div>
  );
}
~~

## Theme and density

Set attributes on the root .op-ui or [data-op-ui] element:

- data-op-mode: dark, light or auto
- data-op-accent: core, grove, stream, muslin or openember
- data-op-density: comfortable, compact or dense

Apps can override semantic variables for their own accent or extra roles. Avoid raw colours in individual shared components.

## Components

The stylesheet includes app shells, responsive workspace grids, editor regions, rails, panels, headers, toolbars, buttons, fields, property rows, collapsible sections, tabs, badges, tables, status bars, empty states, dialogs, splitters, menus and progress bars.

The optional behaviour module adds keyboard-operable tabs, collapsible sections, mobile panel switching and pointer/keyboard-resizable splitters. Project editing, simulation, graph evaluation, file I/O, rendering and undo remain application responsibilities.

## Design rules

Let the viewport or document own the largest region. Prefer separators and restrained surface changes to nested cards. Use sentence case, aligned numeric values and tabular figures. Dense mode is for information-heavy inspectors and tables, not for making every hit target smaller. Respect reduced motion and keyboard focus.
