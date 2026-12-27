# Next batch

## Added on the Spectrum + Blender design branch

The library now includes:

- Grouped Toolbar with explicit More-menu overflow.
- CommandPalette with category/description search, disabled entries,
  keyboard navigation and app-owned command execution.
- Popover for anchored secondary settings.
- EditorTabBar with app-owned add/close events, active tabs and drag reordering.
- DockSpace with nested horizontal/vertical splits, per-region tabs and resizable editor panels.
- VectorInput with independently mixed X/Y/Z values.
- ColorInput and ColorRampEditor for material colours, alpha-aware ramps and simulation transfer colours.
- AssetBrowser with searchable list/grid modes, sorting, optional thumbnails
  and stable-key selection.
- DataTable with typed text/number/boolean/status cells, per-column visibility, all-cell filtering and ranked multi-column sorting.
- Timeline with transport, frame scrubbing, clickable markers and keyboard controls.
- TimelineTrackEditor with named lanes, draggable keyframes and interpolation metadata.
- CurveEditor with editable points and Linear, Smooth and Step interpolation.
- NodeCanvas with movable nodes, typed sockets, compatible wire creation, selectable/deletable wires, pan/zoom, Shift-click multi-selection, marquee selection and fit/focus navigation.
- ToastHost for timed and persistent background notifications.
- ProfilerPanel with selectable metric histories, current/average/peak readouts and warning/critical thresholds.
- StatusBar for contextual help, selection and performance state.
- NumberInput mixed values and reset-to-default inspector helpers.
- TreeView for hierarchical outliners.

The showcase contains working examples for commands, asset browsing, timeline
and notifications. Grove uses the shared toolbar, scene tree, transforms,
colour field and seed reset helper.

## Still open

Prioritised for information-heavy creative applications:

1. Width-aware toolbar overflow and drag-customisable tool shelves.
2. Cross-stack panel drag/drop, detachable/floating windows and workspace layout presets; DockSpace already provides nested splits and resizable tabbed regions.
3. Inspector helpers for axis locks, linked scale, mixed-value summaries,
   reset indicators and multi-object editing patterns.
4. AssetBrowser drag-to-viewport handoff, collection navigation, favourites,
   thumbnail loading/caching and metadata inspectors.
5. DataTable typed custom cell delegates.
6. Curve editor extensions: Bezier handles, tangent modes, channels and ranges.
7. Extend NodeCanvas with collapsed nodes, reroute nodes, connection editing, node search and socket collections.
8. Profiler extensions: GPU counters, memory breakdowns, capture/export and per-system diagnostics.

Then: keyframe value editing, keyframe easing/interpolation previews,
asset metadata inspectors and app-specific workspace templates.

DataTable keeps the legacy string-row constructor alongside typed cell rows.
Custom per-cell delegates and row context actions remain future work.
