import test from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

const source = new URL("../src/", import.meta.url);
const [tokens, components, behaviourSource, index, demo] = await Promise.all([
  readFile(new URL("tokens.css", source), "utf8"),
  readFile(new URL("components.css", source), "utf8"),
  readFile(new URL("index.js", source), "utf8"),
  import("../src/index.js"),
  readFile(new URL("../demo/index.html", import.meta.url), "utf8")
]);

test("web neutral palette matches the Rust semantic palette", async () => {
  const rust = await readFile(
    new URL("../../../crates/opencodepers-ui/src/tokens.rs", import.meta.url),
    "utf8"
  );
  for (const hex of [
    "1f1f1f", "292929", "3a3a3a", "454545", "171717",
    "303030", "414141", "858585", "f5f5f5",
    "e8e8e8", "f8f8f8", "d1d1d1"
  ]) {
    assert.ok(tokens.toLowerCase().includes(hex), "CSS should include " + hex);
    assert.ok(rust.toLowerCase().includes(hex), "Rust should include " + hex);
  }
});

test("all product accents and density modes are available", () => {
  for (const accent of ["core", "grove", "stream", "muslin", "openember"]) {
    assert.ok(tokens.includes('data-op-accent="' + accent + '"'));
  }
  for (const density of ["comfortable", "compact", "dense"]) {
    assert.ok(tokens.includes('data-op-density="' + density + '"'));
  }
});

test("web component stylesheet includes the shared editor anatomy", () => {
  for (const selector of [
    ".op-topbar", ".op-workspace", ".op-rail", ".op-panel",
    ".op-editor-region", ".op-viewport", ".op-toolbar",
    ".op-property-row", ".op-tabs", ".op-table", ".op-statusbar",
    ".op-splitter", ".op-tree-row", ".op-asset-card", ".op-node",
    ".op-timeline", ".op-curve-editor", ".op-toast", ".op-switch",
    ".op-segmented", ".op-command-palette", ".op-node-layer",
    ".op-timeline__key", ".op-toast__dismiss"
  ]) {
    assert.ok(components.includes(selector), "Missing " + selector);
  }
});

test("web behaviour exposes mount and cleanup without runtime dependencies", () => {
  assert.equal(typeof index.mountOpenCodePersUI, "function");
  assert.equal(typeof index.syncOpenCodePersMode, "function");
  assert.equal(index.version, "0.3.0");
  assert.ok(demo.includes("data-op-mobile-target"));
  assert.ok(demo.includes("data-op-tabs"));
});

test("browser product accents match the Rust accent constants", async () => {
  const rust = await readFile(
    new URL("../../../crates/opencodepers-ui/src/tokens.rs", import.meta.url),
    "utf8"
  );
  const accents = [
    ["core", "1473e6", "94c8ff", "1473E6", "94C8FF"],
    ["grove", "12805c", "7cddb4", "12805C", "7CDDB4"],
    ["stream", "5c5ce0", "c0c0ff", "5C5CE0", "C0C0FF"],
    ["muslin", "b8307a", "ffb0d4", "B8307A", "FFB0D4"],
    ["openember", "bc4c00", "ffb38a", "BC4C00", "FFB38A"]
  ];
  for (const [name, fill, text, rustFill, rustText] of accents) {
    const start = tokens.indexOf('data-op-accent="' + name + '"');
    assert.notEqual(start, -1, "Missing " + name + " accent");
    const block = tokens.slice(start, start + 260).toLowerCase();
    assert.ok(block.includes("--op-accent-fill: #" + fill));
    assert.ok(block.includes("--op-accent-text: #" + text));
    assert.ok(rust.includes("0x" + rustFill));
    assert.ok(rust.includes("0x" + rustText));
  }
});

test("browser editor layout responds to narrow screens and reduced motion", () => {
  assert.ok(components.includes("@media (max-width: 760px)"));
  assert.ok(components.includes("[data-op-mobile-active=\"true\"]"));
  assert.ok(components.includes("@media (prefers-reduced-motion: reduce)"));
  const behaviour = index.mountOpenCodePersUI.toString();
  assert.ok(behaviour.includes("setPointerCapture"));
  assert.ok(behaviour.includes("ArrowRight"));
});

test("browser editor interactions cover command, asset, timeline and graph workflows", () => {
  for (const feature of [
    "data-op-command-search", "opcommand", "data-op-asset-search",
    "opassetselect", "opassetviewchange", "opkeyframeselect",
    "opkeyframechange", "opkeyframedelete", "opgraphnodechange",
    "opgraphconnect", "opgraphviewchange", "optoastdismiss",
    "opsortchange", "optablerowselect", "opcurvepointchange",
    "opcurvepointadd", "opcurvepointdelete",
    "oprampstopchange", "oprampstopadd", "oprampstopdelete"
  ]) {
    assert.ok(behaviourSource.includes(feature), "Missing web interaction: " + feature);
  }
  assert.ok(behaviourSource.includes("showModal"));
  assert.ok(behaviourSource.includes("setPointerCapture"));
});

test("web demo exposes the app-owned event contract", () => {
  assert.ok(demo.includes("opcommand"));
  assert.ok(demo.includes("opassetselect"));
  assert.ok(demo.includes("opkeyframechange"));
  assert.ok(demo.includes("data-op-node-canvas"));
});

test("command palette and asset browser emit app-owned interactions", () => {
  assert.ok(behaviourSource.includes("function filterCommands"));
  assert.ok(behaviourSource.includes("function filterAssets"));
  assert.ok(behaviourSource.includes("function runCommand"));
  assert.ok(behaviourSource.includes("data-op-command-close"));
  assert.ok(behaviourSource.includes("opassetviewchange"));
});

test("node canvas and timeline interactions remain app-owned", () => {
  assert.ok(behaviourSource.includes("const applyGraphTransform"));
  assert.ok(behaviourSource.includes("opgraphnodechange"));
  assert.ok(behaviourSource.includes("opgraphconnect"));
  assert.ok(behaviourSource.includes("opkeyframeselect"));
  assert.ok(behaviourSource.includes("opkeyframedelete"));
});

test("web interactions support cleanup and use the shared DOM event contract", () => {
  assert.ok(behaviourSource.includes('root.removeEventListener("input", onInput)'));
  assert.ok(behaviourSource.includes('root.removeEventListener("wheel", onWheel)'));
  assert.ok(behaviourSource.includes('root.removeEventListener("pointerup", onPointerUp)'));
  assert.ok(behaviourSource.includes('new EventType(name, { bubbles: true, detail })'));
});

test("DOM technical tables and curve editor expose sortable editable controls", () => {
  for (const feature of [
    "function sortTable", "function filterTable", "function redrawCurve",
    "function addCurvePoint", "function updateCurvePoint",
    "data-op-table-search", "data-op-curve-editor", "data-op-curve-point"
  ]) {
    assert.ok(behaviourSource.includes(feature), "Missing editor behaviour: " + feature);
  }
  assert.ok(demo.includes('data-op-sort="current"'));
  assert.ok(demo.includes('data-op-curve-point="2"'));
  assert.ok(demo.includes("opcurvepointchange"));
  assert.ok(demo.includes("opsortchange"));
});

test("curve point mapping accounts for responsive SVG letterboxing", () => {
  assert.ok(behaviourSource.includes("function curvePointFromClient"));
  assert.ok(behaviourSource.includes("Math.min(rect.width / width, rect.height / height)"));
  assert.ok(behaviourSource.includes("opcurvepointchange"));
});

test("web colour ramps support stop selection movement and editing contracts", () => {
  for (const feature of [
    "function rampStops", "function paintRamp", "function selectRampStop",
    "function updateRampStop", "function addRampStop",
    "data-op-color-ramp", "data-op-ramp-stop", "data-op-ramp-color",
    "oprampstopselect", "oprampstopchange", "oprampstopadd", "oprampstopdelete",
    "oprampinterpolationchange"
  ]) {
    assert.ok(behaviourSource.includes(feature), "Missing colour ramp behaviour: " + feature);
  }
  assert.ok(demo.includes('data-op-ramp-stop="2"'));
  assert.ok(demo.includes("Material colour ramp"));
});

test("web colour ramp supports RGB and constant interpolation", () => {
  assert.ok(behaviourSource.includes('interpolation === "constant"'));
  assert.ok(behaviourSource.includes('target.matches("[data-op-ramp-interpolation]")'));
  assert.ok(demo.includes('<option value="constant">Constant</option>'));
  assert.ok(demo.includes("oprampinterpolationchange"));
});
