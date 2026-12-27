# Next batch

## Added on the Spectrum + Blender design branch

The branch now includes the shared grouped Toolbar, VectorInput, ColorInput,
DataTable and StatusBar components, alongside TreeView from the earlier pass.

The showcase demonstrates the new controls at Comfortable, Compact and Dense
sizes. Grove now uses the shared toolbar, hierarchical scene tree, transform
vectors, foliage colour input and the reusable status strip.

## Still open

Prioritised for information-heavy creative applications:

1. Anchored popovers and floating property panels.
2. Inspector helpers: reset-to-default indicators, mixed-value state,
   vector lock controls and multi-object editing feedback.
3. Width-aware toolbar overflow and drag-customisable tool shelves.
4. Toast host for stacked, timed task notifications.
5. Command palette with searchable actions and shortcuts.
6. Typed DataTable cells, multi-column sorting, column visibility and row
   context actions.

Then: curve editor, timeline primitives, node-editor canvas foundations,
asset browser patterns and workspace save/restore.

The current TreeView is a compact outliner, not a fully virtualised scene graph.
The first DataTable supports string cells with numeric/text comparison; richer
typed rendering and custom cell delegates remain future work.
