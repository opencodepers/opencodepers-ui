# Workspace examples

The shared library should not force Grove, Stream, Muslin and OpenEmber into
one layout. They share visual rules and editor behaviours; the arrangement
changes to suit the work.

These are layout references, not fixed templates. Apps can add, remove,
resize and save editors as their workflows mature.

## Shared application shell

```text
┌ OpenCodePers / App name ─ Project ───────────────────── Saved ─ Theme ┐
│ File  Edit  View       Workspace tabs                    Density  Help │
├───────────────────────────────────────────────────────────────────────┤
│ Context toolbar: tool groups, actions, mode and viewport controls     │
├──────────────┬──────────────────────────────────────┬─────────────────┤
│              │                                      │                 │
│  Outliner /  │                                      │   Properties /  │
│  AssetBrowser│        Primary canvas / viewport     │   Inspector     │
│              │                                      │                 │
│              │                                      │                 │
├──────────────┴──────────────────────────────────────┴─────────────────┤
│ Timeline / console / simulation controls (only when useful)            │
├───────────────────────────────────────────────────────────────────────┤
│ Status: tool hint / selection / frame / performance                GPU │
└───────────────────────────────────────────────────────────────────────┘
```

The viewport should own the majority of the space. Panel boundaries use
subtle surface changes and thin separators, not floating card decoration.
Use DockSpace for nested horizontal/vertical splits and tabbed editor regions;
persist its DockNode tree in workspace preferences. A workspace can hide or
resize any region, while each application draws the actual panel content.

## Grove — vegetation workspace

```text
┌ Grove / Oak study ─────────────────────────────────────────────────────┐
│ Generate  Shape  Branching  Foliage  Materials  Wind  Output             │
├───────────────┬───────────────────────────────────┬────────────────────┤
│ SCENE         │                                   │ TREE PROPERTIES    │
│ ▾ English Oak │                                   │ Species  [Oak   ▾] │
│   Trunk       │                                   │ Seed     [1042] ↻  │
│   Branches    │          Tree viewport            │                    │
│   Twigs       │                                   │ TRUNK              │
│   Leaves      │     grid · transform gizmo        │ Height   [ 8.4 m ] │
│   Ground      │                                   │ Radius   [0.34 m ] │
│   Wind        │                                   │                    │
├───────────────┴───────────────────────────────────┴────────────────────┤
│ Wind preview   ◀ Play     Frame 024 ──────────────── LOD 0 / 3         │
└───────────────────────────────────────────────────────────────────────┘
```

Use DockSpace to arrange Outliner, Viewport, Inspector and Timeline regions.
Inside those regions use the shared TreeView, Toolbar, VectorInput, ColorInput,
NumberInput, Slider, RangeInput, CurveEditor, Toggle, SectionHeader, Splitter
and Timeline. Keep transform triplets aligned,
allow material colour edits in-place, and use ColorRampEditor for bark/leaf
colour transitions, seasonal palettes and procedural material masks. Use
labelled timeline markers for growth milestones or seasonal states. ToastHost
reports completed exports,
failed bakes and long-running generation without covering the viewport.
Grove needs a persistent scene outliner and directly editable procedural
parameters. Use CurveEditor for branch taper, wind response, growth rates and
other continuous procedural profiles.

## Stream — node and procedural workspace

```text
┌ Stream / Untitled graph ───────────────────────────────────────────────┐
│ Graph  Geometry  Attributes  Simulate  Render             Run  ▶       │
├───────────────┬───────────────────────────────────┬────────────────────┤
│ NODE LIBRARY  │                                   │ NODE PROPERTIES    │
│ Search nodes  │    [Mesh] ── [Transform] ──┐      │ Transform          │
│ Geometry      │                            ├─[Output] Position       │
│ Curves        │    [Noise] ── [Scatter] ───┘      │ X [0.0] Y [1.0] Z  │
│ Simulation    │                                   │ Rotation / Scale   │
├───────────────┴───────────────────────────────────┴────────────────────┤
│ Console   0 warnings    0 errors             Execution 12 ms           │
└───────────────────────────────────────────────────────────────────────┘
```

Stream should put the node canvas first. CurveEditor is useful for float
ramps, remapping profiles and simulation force curves. The node library and property
inspector are docked editors. Use AssetBrowser in list mode for large node
libraries and grid mode for visual presets or reusable graph assets. A console or execution history belongs below
the graph, not in a permanent stack of dashboard cards. Use CommandPalette
for searchable graph actions and node creation, and ToastHost for compile,
cache and export results. Keep command keys stable so keyboard shortcuts and
palette entries invoke the same app action.

## Muslin — garment workspace

```text
┌ Muslin / Jacket prototype ─────────────────────────────────────────────┐
│ 2D Pattern  3D Garment  Fabric  Simulation                  Simulate ▶  │
├───────────────┬──────────────────────────┬─────────────────────────────┤
│ PATTERN PIECES│                          │ FABRIC / PHYSICS             │
│ ▸ Front       │                          │ Fabric   [Cotton twill ▾]   │
│ ▸ Back        │   2D pattern workspace   │ Weight   [240 gsm]          │
│ ▸ Sleeve      │                          │ Stretch  [0.18]             │
│ ▸ Collar      ├──────────────────────────┤                             │
│               │       3D garment         │ COLLISION                    │
│ SEAMS         │                          │ Thickness [ 4 mm ]          │
│ Stitch lines  │                          │ Self collision [on]         │
├───────────────┴──────────────────────────┴─────────────────────────────┤
│ Simulation   ▶  Pause     Quality [Production ▾]      Frame 086 / 240   │
└───────────────────────────────────────────────────────────────────────┘
```

Muslin benefits from paired 2D and 3D editors inside DockSpace, linked
selections and properties that respond to the active pattern piece or fabric. Use
AssetBrowser grid mode for fabric swatches, trim, patterns and garment presets,
and list mode for technical fabric libraries. CurveEditor can expose fabric
stretch response and pressure profiles. Timeline
markers can label simulation milestones, pattern changes and fitting states;
the application remains responsible for advancing the simulation clock.

## OpenEmber — simulation workspace

```text
┌ OpenEmber / Smoke test ─────────────────────────────────────────────────┐
│ Emitter  Fuel  Temperature  Smoke  Fire  Cache             Bake  ▶     │
├──────────────┬──────────────────────────────────┬──────────────────────┤
│ SCENE        │                                  │ SIMULATION           │
│ ▾ Scene      │                                  │ Resolution [High ▾]  │
│   Emitter    │       Simulation viewport       │ Temperature [1200 K] │
│   Collider   │                                  │ Buoyancy   [1.2]     │
│   Camera     │                                  │ Vorticity  [0.35]    │
│              │   bounds · preview · gizmos     │                      │
├──────────────┴──────────────────────────────────┴──────────────────────┤
│ Cache   ▶  Frame 000 ─────────────────────────────── 240     18.4 GB   │
└───────────────────────────────────────────────────────────────────────┘
```

OpenEmber should use DockSpace for the simulation viewport, cache timeline
and parameter inspector. Its simulation controls and cache timeline matter
more than a large outliner. AssetBrowser can switch to list mode for cache files and grid mode
for emitter presets or material libraries. Keep resolution, playback, bake state and memory usage visible
without covering the simulation. Use Timeline for frame scrubbing and cache
markers, CurveEditor for buoyancy and dissipation profiles, and ColorRampEditor
for temperature-to-colour, flame and smoke transfer ramps;
use ToastHost for bake progress outcomes, cache failures and
persistent warnings. Use the shared StatusBar for frame, cache state and concise memory/GPU
readouts. Use ProfilerPanel for recent frame time, GPU time, memory histories
and threshold breaches; use badges for success and warning states.



## Background tasks and command discovery

Use the CommandPalette for stable app commands such as creating nodes,
switching workspaces, changing viewport modes or exporting. Do not build a
second command system for keyboard shortcuts; route both palette entries and
shortcuts through the same command IDs.

Use ToastHost for work that completes outside the current pointer interaction:
exports, simulation bakes, graph compilation, autosave and asset imports.
Use timed success notices for routine completion and persistent messages only
for issues that need an explicit acknowledgement. Keep detailed logs in the
console or task editor rather than putting long traces in a toast.

## Dense data editor pattern

For asset lists, geometry attributes, simulation caches and object registries,
use a table or outliner rather than a grid of cards:

```text
┌ OBJECTS ─────────────────────────────────────────────────────────────────┐
│ Filter objects…                                      Add   View options │
├──────────────────┬──────────┬───────────┬────────────┬──────────────────┤
│ Object           │ Type     │ Vertices  │ Materials  │ State            │
├──────────────────┼──────────┼───────────┼────────────┼──────────────────┤
│ English Oak      │ Mesh     │    12,480 │ Oak bark   │ Ready            │
│ Scots Pine       │ Mesh     │     8,120 │ Pine bark  │ Ready            │
│ Ground Scatter   │ Instances│     2,400 │ Meadow     │ Live             │
└──────────────────┴──────────┴───────────┴────────────┴──────────────────┘
│ 3 objects selected                              20,600 geometry elements         │
└─────────────────────────────────────────────────────────────────────────┘
```

Use DataTable for sortable technical lists and TreeView for hierarchical
scene structure. Typed table cells cover numeric geometry counts, boolean
flags and semantic Ready/Live/Warning states without converting everything
to strings. The two patterns solve different problems: tables compare
records; trees express containment and parent/child relationships. Keep
numeric columns aligned and use the StatusBar for aggregate counts and
performance readouts.

## What stays consistent

- Menu bars, toolbars, panel headers, splitters and status bars.
- Semantic colour roles, typography, spacing and the three density modes.
- Keyboard focus, tooltips, undo conventions and clear disabled states.
- Property rows, value scrubbing, toggles, tabs, lists and disclosure.
- Dark and light modes, reduced motion and accessible contrast.

## What changes by app

- Which editors exist and how they are arranged.
- The main canvas: viewport, node graph, 2D pattern or simulation preview.
- Contextual tool groups and inspector sections.
- Timelines, consoles, asset browsers, caches and simulation controls.
- App accent colour and domain-specific icons.

A shared component library should make the common parts feel related while
leaving each application free to solve its own workflow.
