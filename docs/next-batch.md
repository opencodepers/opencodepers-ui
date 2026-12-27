# Next batch

## Added on the Spectrum + Blender design branch

The branch includes grouped Toolbar with explicit More-menu overflow,
VectorInput with per-axis mixed state, ColorInput, selectable/sortable
virtualised DataTable, StatusBar, anchored Popover, and reset-to-default
inspector helpers. NumberInput can display and commit mixed multi-selection
values. TreeView covers hierarchical outliners and keyboard focus.

The component showcase now includes live popover, mixed-value and reset
examples, and Grove uses the shared toolbar, scene tree, transforms, colour
field and seed reset helper.

## Still open

Prioritised for information-heavy creative applications:

1. Width-aware toolbar overflow and drag-customisable tool shelves.
2. Inspector helpers for axis locking, linked scale, mixed-value summaries
   and multi-object edit propagation patterns.
3. Toast host for stacked, timed task notifications.
4. Command palette with searchable actions and shortcuts.
5. Typed DataTable cells, multi-column sorting, column visibility, filtering
   and row context actions.
6. Dockable/floating panel management and workspace save/restore.

Then: curve editor, timeline primitives, node-editor canvas foundations,
asset browser patterns and profiler/diagnostics panels.

The first DataTable supports string cells with numeric/text comparison;
richer typed rendering and custom cell delegates remain future work.
