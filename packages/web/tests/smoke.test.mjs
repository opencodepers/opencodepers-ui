import test from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

const source = new URL("../src/", import.meta.url);
const [tokens, components, index] = await Promise.all([
  readFile(new URL("tokens.css", source), "utf8"),
  readFile(new URL("components.css", source), "utf8"),
  readFile(new URL("index.js", source), "utf8")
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
    ".op-splitter"
  ]) {
    assert.ok(components.includes(selector), "Missing " + selector);
  }
});

test("web behaviour exposes mount and cleanup without runtime dependencies", () => {
  assert.ok(index.includes("export function mountOpenCodePersUI"));
  assert.ok(index.includes("return () =>"));
  assert.ok(index.includes("data-op-mobile-target"));
});
