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

const uiRoot = document.querySelector("[data-op-ui]");
const unmount = mountOpenCodePersUI(uiRoot);
const unwatchTheme = syncOpenCodePersMode(uiRoot);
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

The optional behaviour module adds keyboard-operable tabs, collapsible sections,
mobile panel switching and pointer/keyboard-resizable splitters. It also wires
the browser-native editor interactions below; the app still owns its data and
domain operations.

### Interactive editor patterns

| Pattern | Markup hooks | Events emitted from the mounted root |
|---|---|---|
| Command palette | `data-op-command-open`, `data-op-command-palette`, `data-op-command-search`, `data-op-command` | `opcommand` with `{ key, element }` |
| Asset browser | `data-op-asset-browser`, `data-op-asset-search`, `data-op-asset-item`, `data-op-asset-view` | `opassetselect`, `opassetviewchange` |
| Node canvas | `data-op-node-canvas`, `data-op-node`, `data-op-node-drag`, `data-op-port` | `opgraphnodeselect`, `opgraphnodechange`, `opgraphconnect`, `opgraphviewchange` |
| Timeline | `data-op-timeline`, `data-op-timeline-lane`, `data-op-timeline-key`, `data-op-frame` | `opframechange`, `opkeyframeselect`, `opkeyframechange`, `opkeyframedelete` |
| Technical table | `data-op-table`, `data-op-table-search`, `data-op-sort`, `data-op-cell` | `opsortchange`, `optablerowselect` |
| Curve editor | `data-op-curve-editor`, `data-op-curve-point`, `data-op-curve-path` | `opcurvepointselect`, `opcurvepointchange`, `opcurvepointadd`, `opcurvepointdelete` |
| Colour ramp | `data-op-color-ramp`, `data-op-ramp-track`, `data-op-ramp-stop`, `data-op-ramp-color`, `data-op-ramp-position` | `oprampstopselect`, `oprampstopchange`, `oprampstopadd`, `oprampstopdelete` |
| Notifications | `data-op-toast`, `data-op-toast-dismiss` | `optoastdismiss` |

Listen on the root element (or its owner document) and update your own project
state when an event fires. Event details contain stable app keys and the
relevant frame, port or element data. The behaviour layer changes only
presentation and direct manipulation; it does not evaluate a graph, edit
simulation data, persist keyframes or execute commands.

Command palettes support Ctrl/Cmd+P, text filtering, Up/Down/Home/End,
Enter and Escape. Asset browsers filter by name, type and tags and can switch
between grid and list layouts. Node canvases support Alt-drag or middle-drag
to pan, wheel zoom around the pointer, dragging node headers, and compatible
output-to-input socket clicks. Timeline keys can be selected, dragged,
nudged with arrow keys and removed with Delete. Curve points can be added by
double-clicking the graph, dragged, nudged and deleted while at least two
control points remain. Technical tables support typed text/number sorting,
row selection and filtering. Colour ramps support RGB or constant interpolation,
stop insertion, selection, dragging, keyboard nudging and deletion while
preserving at least two stops. Dismiss buttons remove toast elements after
emitting the dismissal event.

The behaviour module uses delegated event listeners. The cleanup function
returned by `mountOpenCodePersUI` removes those listeners, so call it when
the app region unmounts.

## Design rules

Let the viewport or document own the largest region. Prefer separators and restrained surface changes to nested cards. Use sentence case, aligned numeric values and tabular figures. Dense mode is for information-heavy inspectors and tables, not for making every hit target smaller. Respect reduced motion and keyboard focus.
