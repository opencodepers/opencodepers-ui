# OpenCodePers design language

A shared visual and interaction system for native Rust/egui tools and DOM-based browser frontends.

The design language combines two complementary references:

- **Adobe Spectrum 2:** disciplined component anatomy, clear hierarchy,
  accessible states, consistent spacing and predictable behaviour.
- **Blender:** practical editor workspaces, compact information layouts,
  direct manipulation, resizable regions and tool-focused interfaces.

This is an original OpenCodePers system. Do not reproduce either product's
screens, icons, proprietary assets or exact component styling.

## Product principles

1. **Work comes first.** The canvas, viewport, graph or document owns the
   available space. Interface chrome exists to support the work.
2. **Clarity before decoration.** Use typography, alignment, spacing and
   restrained surface contrast. Do not add gradients, glass effects or
   decorative cards.
3. **Dense, not cramped.** Every density mode remains legible and controls
   retain comfortable hit targets for their context.
4. **Consistent, not identical.** Shared components behave and look related;
   each application can compose a workspace suited to its domain.
5. **Direct and reversible.** Prefer live previews, immediate feedback and
   undoable actions over confirmation dialogs.
6. **Accessible by default.** Keyboard navigation, focus, contrast, labels,
   tooltips and reduced motion are part of the component contract.

## Visual foundation

### Surfaces

- Canvas: outer application background and gaps between editors.
- Surface: editor and panel body.
- Control: buttons and interactive controls.
- Well: recessed inputs, fields and viewport backgrounds.
- Overlay: menus, popovers, tooltips and dialogs.

Use only semantic palette roles from `Palette`. Never hard-code a colour
inside a component. Neutrals should do most of the visual work; an app accent
is reserved for primary actions, selection and meaningful emphasis.

### Shape and separation

Use compact, consistent corner radii. Prefer a thin separator or a subtle
surface shift to a stack of rounded cards. Floating overlays may be more
distinct than docked editors, but should still use the same token system.

### Typography

Inter is the interface family; Source Code Pro is reserved for technical
values and monospaced content. Use `TextRole` and `Metrics`, not arbitrary
font sizes and spacing. Use sentence case.

### Density

- **Comfortable:** room for discovery, onboarding and less frequent workflows.
- **Compact:** default for most creative application panels.
- **Dense:** high-information inspectors, outliners and technical controls.

Density changes dimensions and spacing, not just font size. Dense mode must
never become a way to hide poor layout decisions.


## Information-dense editor rules

Creative software needs many controls without making every control equally
prominent. Use this hierarchy:

1. **Editor boundary:** the region's header, viewport/canvas, optional toolbar,
   and contextual footer.
2. **Section:** a collapsible property group with a short title and optional
   reset or context action.
3. **Property row:** a stable label column followed by a value/control column.
4. **Inline detail:** units, ranges, warnings, counts and secondary metadata.

Keep high-frequency controls close to the viewport. Put less-used settings in
collapsible groups, not in modal dialogs. Avoid large page titles inside the
workspace once the user is editing.

### 3D inspector conventions

- Use the icon rail for major property contexts: object, modifier, material,
  world, render and output.
- Keep the inspector content vertically scrollable; do not shrink the type to
  fit all properties.
- Align numeric values and units. Keep axis triplets together as X/Y/Z.
- Reset actions belong in the relevant section header or beside the value.
- Show mixed values explicitly when several objects are selected; never imply
  every object has one identical value when it does not.
- Use semantic status badges for ready, warning and failed states. Do not use
  app accent colours for every status.
- Tables should use stable row identity, aligned numeric columns, restrained
  row separators and a clear selected row.
- Show only the most useful live performance metrics in the status area:
  frame, selected count, memory, render time or GPU time. More detail belongs
  in a dedicated profiler/editor.

### Editor region anatomy

A useful editor region has a predictable anatomy:

- Header: editor name, context selector and small actions.
- Toolbar: groups of related commands, with clear separators.
- Main content: viewport, graph, pattern canvas, table or inspector.
- Sidebar: optional contextual tools, overlays or secondary controls.
- Footer: current tool hint, selection summary, playback state or diagnostics.

Not every region needs every part. Do not force a toolbar or footer into a
small inspector just because the pattern exists.

### Surface and component emphasis

- Canvas and recessed wells are distinct from docked editor surfaces.
- Docked regions use thin dividers; floating popovers and dialogs get stronger
  separation and their own elevation.
- Primary actions are rare. Most toolbar actions should be subtle icon buttons.
- Selected rows use the accent wash and an explicit selected state.
- Success, warning and danger use semantic status roles; accent remains the
  product identity and active selection colour.
- The 6-point control radius and 8-point overlay radius soften components
  without turning a dense workspace into a dashboard of pills.

## Workspace patterns

The library should provide reusable primitives and patterns for:

- Application/menu bar and contextual toolbars.
- Dockable editor regions and splitters.
- Viewport chrome and tool shelves.
- Property inspectors with aligned rows and collapsible groups.
- Outliners and virtualised data lists.
- Timelines, curve editors and node canvases.
- Asset browsers, command palettes and status bars.

These are composition patterns, not mandatory full application shells. Apps
should choose only the editors they need.

## Component contract

Every component should define anatomy and sizing across all density modes;
default, hover, pressed, focused, selected, disabled and error states where
relevant; keyboard behaviour and accessible name; tooltip and shortcut
behaviour where relevant; light and dark appearance; and a concise live
example in the showcase.

Before adding a component, check whether an existing primitive or composition
already solves the need. Avoid parallel components with slightly different
semantics.

## Implementation rules

- Keep colours, spacing, radii, type and motion in the token/theme layer.
- Components consume semantic tokens and never know which app uses them.
- App identity belongs in `Accent`, not in bespoke component overrides.
- Treat Rust/egui and DOM/CSS as two renderers of the same design language.
  egui apps compiled to WebAssembly keep the Rust renderer; DOM-based apps use
  the companion web package. Keep palette roles, accents, density, type roles,
  radii and component anatomy in parity.
- Preserve the public API unless a migration is explicitly documented.
- Add contrast and behaviour tests for new token or component states.
- Capture showcase screenshots for meaningful visual changes.
