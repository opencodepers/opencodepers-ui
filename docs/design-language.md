# OpenCodePers design language

A shared visual and interaction system for native Rust/egui creative tools.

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
- Keep the native egui crate authoritative; the browser showcase demonstrates
  the same Rust implementation compiled for WebAssembly.
- Preserve the public API unless a migration is explicitly documented.
- Add contrast and behaviour tests for new token or component states.
- Capture showcase screenshots for meaningful visual changes.
