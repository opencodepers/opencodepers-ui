/**
 * OpenCodePers Web UI behaviour.
 * Components are semantic HTML and CSS. This optional module adds accessible
 * tabs, collapsible sections and pointer/keyboard-resizable splitters.
 */

function byId(root, id) {
  if (!id) return null;
  if (typeof root.getElementById === "function") return root.getElementById(id);
  const escaped = globalThis.CSS && globalThis.CSS.escape
    ? globalThis.CSS.escape(id)
    : id.replace(/[^a-zA-Z0-9_-]/g, "\\$&");
  return root.querySelector ? root.querySelector("#" + escaped) : null;
}

function activateTab(tab, tabsRoot, root, moveFocus = false) {
  if (!tab.dataset.opTarget) return;
  const buttons = Array.from(tabsRoot.querySelectorAll('[role="tab"][data-op-target]'));
  for (const item of buttons) {
    const active = item === tab;
    item.setAttribute("aria-selected", String(active));
    item.tabIndex = active ? 0 : -1;
    item.classList.toggle("is-active", active);
    const panelId = item.dataset.opTarget.replace(/^#/, "");
    const panel = byId(root, panelId);
    if (panel) panel.hidden = !active;
  }
  if (moveFocus) tab.focus();
}


function emit(root, name, detail) {
  const document = root.nodeType === 9 ? root : root.ownerDocument;
  const EventType = document?.defaultView?.CustomEvent || globalThis.CustomEvent;
  if (!EventType) return;
  root.dispatchEvent(new EventType(name, { bubbles: true, detail }));
}

function visibleCommands(palette) {
  return Array.from(palette.querySelectorAll("[data-op-command]"))
    .filter((item) => !item.hidden && !item.disabled);
}

function setActiveCommand(palette, item) {
  const items = visibleCommands(palette);
  for (const candidate of palette.querySelectorAll("[data-op-command]")) {
    const active = candidate === item;
    candidate.setAttribute("aria-selected", String(active));
    candidate.classList.toggle("is-active", active);
  }
  if (item) {
    if (!item.id) item.id = "op-command-" + String(item.dataset.opCommand || "item").replace(/[^a-zA-Z0-9_-]/g, "-");
    const search = palette.querySelector("[data-op-command-search]");
    if (search) search.setAttribute("aria-activedescendant", item.id);
  } else {
    palette.querySelector("[data-op-command-search]")?.removeAttribute("aria-activedescendant");
  }
  return items.indexOf(item);
}

function filterCommands(palette) {
  const query = (palette.querySelector("[data-op-command-search]")?.value || "")
    .trim()
    .toLocaleLowerCase();
  let first = null;
  let matchCount = 0;
  for (const item of palette.querySelectorAll("[data-op-command]")) {
    const haystack = [
      item.textContent,
      item.dataset.opCommand,
      item.dataset.opKeywords,
      item.dataset.opCategory
    ].filter(Boolean).join(" ").toLocaleLowerCase();
    const match = !query || haystack.includes(query);
    item.hidden = !match;
    item.setAttribute("aria-hidden", String(!match));
    item.setAttribute("aria-disabled", String(Boolean(item.disabled)));
    if (match) matchCount += 1;
    if (match && !item.disabled && !first) first = item;
  }
  setActiveCommand(palette, first);
  const empty = palette.querySelector("[data-op-command-empty]");
  if (empty) empty.hidden = matchCount > 0;
  return first;
}

function closeCommandPalette(palette, restoreFocus = true) {
  if (!palette) return;
  const trigger = palette._opTrigger;
  if (typeof palette.close === "function" && palette.open) {
    try { palette.close(); } catch { palette.hidden = true; }
  } else {
    palette.hidden = true;
  }
  palette.removeAttribute("data-op-open");
  const search = palette.querySelector("[data-op-command-search]");
  if (search) {
    search.value = "";
    search.removeAttribute("aria-activedescendant");
  }
  filterCommands(palette);
  if (restoreFocus && trigger?.isConnected) trigger.focus();
}

function openCommandPalette(root, trigger) {
  const targetId = trigger.getAttribute("aria-controls");
  const palette = byId(root, targetId) || root.querySelector("[data-op-command-palette]");
  if (!palette) return;
  palette._opTrigger = trigger;
  palette.hidden = false;
  palette.setAttribute("data-op-open", "true");
  if (typeof palette.showModal === "function" && !palette.open) {
    try { palette.showModal(); } catch { /* already open or embedded in a dialog */ }
  }
  filterCommands(palette);
  const search = palette.querySelector("[data-op-command-search]");
  if (search) {
    search.focus();
    search.select?.();
  }
}

function runCommand(root, palette, item) {
  if (!item || item.disabled || item.getAttribute("aria-disabled") === "true") return;
  const key = item.dataset.opCommand;
  if (!key) return;
  emit(root, "opcommand", { key, element: item });
  closeCommandPalette(palette);
}

function filterAssets(browser, query) {
  const needle = query.trim().toLocaleLowerCase();
  let count = 0;
  for (const item of browser.querySelectorAll("[data-op-asset-item], .op-asset-card")) {
    const text = [
      item.textContent,
      item.dataset.opAssetName,
      item.dataset.opAssetKind,
      item.dataset.opAssetTags
    ].filter(Boolean).join(" ").toLocaleLowerCase();
    const match = !needle || text.includes(needle);
    item.hidden = !match;
    item.setAttribute("aria-hidden", String(!match));
    if (match) count += 1;
  }
  const empty = browser.querySelector("[data-op-asset-empty]");
  if (empty) empty.hidden = count !== 0;
  const countLabel = browser.querySelector("[data-op-asset-count]");
  if (countLabel) countLabel.textContent = String(count);
  return count;
}

function selectAsset(root, browser, item) {
  for (const candidate of browser.querySelectorAll("[data-op-asset-item], .op-asset-card")) {
    const selected = candidate === item;
    candidate.setAttribute("aria-selected", String(selected));
    candidate.classList.toggle("is-selected", selected);
  }
  const key = item.dataset.opAssetItem || item.dataset.opAssetId || item.id || "";
  emit(root, "opassetselect", { key, element: item });
}


function tableCellValue(row, key) {
  const cell = Array.from(row.querySelectorAll("[data-op-cell]"))
    .find((candidate) => candidate.dataset.opCell === key);
  return cell?.dataset.opValue ?? cell?.textContent?.trim() ?? "";
}

function sortTable(root, table, button) {
  const key = button.dataset.opSort;
  if (!key) return;
  const direction = button.dataset.opDirection === "ascending" ? "descending" : "ascending";
  const type = button.dataset.opSortType || "text";
  const body = table.tBodies?.[0] || table.querySelector("tbody");
  if (!body) return;
  const rows = Array.from(body.querySelectorAll("[data-op-row], tr"));
  rows.sort((a, b) => {
    const one = tableCellValue(a, key);
    const two = tableCellValue(b, key);
    let result = type === "number"
      ? Number(one) - Number(two)
      : one.localeCompare(two, undefined, { numeric: true, sensitivity: "base" });
    if (!Number.isFinite(result)) result = 0;
    return direction === "ascending" ? result : -result;
  });
  const fragment = body.ownerDocument.createDocumentFragment();
  rows.forEach((row) => fragment.appendChild(row));
  body.appendChild(fragment);
  table.querySelectorAll("[data-op-sort]").forEach((item) => {
    const active = item === button;
    item.dataset.opDirection = active ? direction : "none";
    item.setAttribute("aria-pressed", String(active));
    const heading = item.closest("th");
    if (heading) heading.setAttribute("aria-sort", active ? direction : "none");
  });
  emit(root, "opsortchange", { key, direction, type, table });
}

function filterTable(table, query) {
  const needle = query.trim().toLocaleLowerCase();
  let count = 0;
  for (const row of table.querySelectorAll("[data-op-row], tbody tr")) {
    const text = [row.textContent, row.dataset.opSearch, row.dataset.opRow]
      .filter(Boolean).join(" ").toLocaleLowerCase();
    const match = !needle || text.includes(needle);
    row.hidden = !match;
    if (match) count += 1;
  }
  const empty = table.querySelector("[data-op-table-empty]");
  if (empty) empty.hidden = count !== 0;
  const countLabel = table.querySelector("[data-op-table-count]");
  if (countLabel) countLabel.textContent = String(count);
  return count;
}

const SVG_NS = "http://www.w3.org/2000/svg";

function curveCoordinates(point, curve) {
  const viewBox = (curve.getAttribute("viewBox") || "0 0 400 180").trim().split(/\s+/).map(Number);
  const width = viewBox[2] || 400;
  const height = viewBox[3] || 180;
  const padding = Number(curve.dataset.opCurvePadding || 16);
  return {
    x: padding + Number(point.dataset.opX || 0) * (width - padding * 2),
    y: height - padding - Number(point.dataset.opY || 0) * (height - padding * 2)
  };
}

function redrawCurve(curve) {
  const path = curve.querySelector("[data-op-curve-path]");
  if (!path) return [];
  const points = Array.from(curve.querySelectorAll("[data-op-curve-point]"))
    .sort((a, b) => Number(a.dataset.opX || 0) - Number(b.dataset.opX || 0));
  const commands = points.map((point, index) => {
    const position = curveCoordinates(point, curve);
    point.setAttribute("cx", String(position.x));
    point.setAttribute("cy", String(position.y));
    return (index === 0 ? "M " : "L ") + position.x.toFixed(2) + " " + position.y.toFixed(2);
  });
  path.setAttribute("d", commands.join(" "));
  return points;
}

function selectCurvePoint(root, curve, point) {
  curve.querySelectorAll("[data-op-curve-point]").forEach((candidate) => {
    const active = candidate === point;
    candidate.setAttribute("aria-selected", String(active));
    candidate.classList.toggle("is-selected", active);
  });
  point?.focus?.();
  emit(root, "opcurvepointselect", {
    key: point?.dataset.opCurvePoint || null,
    x: Number(point?.dataset.opX || 0),
    y: Number(point?.dataset.opY || 0),
    curve
  });
}

function updateCurvePoint(root, curve, point, x, y, previous) {
  const points = redrawCurve(curve);
  const index = points.indexOf(point);
  const lower = index > 0 ? Number(points[index - 1].dataset.opX || 0) + 0.001 : 0;
  const upper = index >= 0 && index + 1 < points.length
    ? Number(points[index + 1].dataset.opX || 1) - 0.001
    : 1;
  const nextX = Math.max(lower, Math.min(upper, x));
  const nextY = Math.max(0, Math.min(1, y));
  point.dataset.opX = String(nextX);
  point.dataset.opY = String(nextY);
  redrawCurve(curve);
  emit(root, "opcurvepointchange", {
    key: point.dataset.opCurvePoint || point.id || null,
    previous,
    x: nextX,
    y: nextY,
    curve
  });
}

function curvePointFromClient(curve, clientX, clientY) {
  const svg = curve.matches("svg") ? curve : curve.querySelector("svg");
  if (!svg) return null;
  const viewBox = (svg.getAttribute("viewBox") || "0 0 400 180").trim().split(/\s+/).map(Number);
  const minX = viewBox[0] || 0;
  const minY = viewBox[1] || 0;
  const width = viewBox[2] || 400;
  const height = viewBox[3] || 180;
  const rect = svg.getBoundingClientRect();
  if (rect.width <= 0 || rect.height <= 0) return null;
  const scale = Math.min(rect.width / width, rect.height / height);
  const offsetX = (rect.width - width * scale) / 2;
  const offsetY = (rect.height - height * scale) / 2;
  const localX = (clientX - rect.left - offsetX) / scale + minX;
  const localY = (clientY - rect.top - offsetY) / scale + minY;
  const padding = Number(curve.dataset.opCurvePadding || 16);
  return {
    x: Math.max(0, Math.min(1, (localX - minX - padding) / Math.max(1, width - padding * 2))),
    y: Math.max(0, Math.min(1, 1 - (localY - minY - padding) / Math.max(1, height - padding * 2)))
  };
}

function addCurvePoint(root, curve, clientX, clientY) {
  const position = curvePointFromClient(curve, clientX, clientY);
  if (!position) return;
  const { x, y } = position;
  const points = Array.from(curve.querySelectorAll("[data-op-curve-point]"));
  if (points.length >= 256 || points.some((point) => Math.abs(Number(point.dataset.opX) - x) < 0.002)) return;
  const svg = curve.matches("svg") ? curve : curve.querySelector("svg");
  if (!svg) return;
  const point = curve.ownerDocument.createElementNS(SVG_NS, "circle");
  const nextId = points.reduce((maximum, candidate) => {
    const value = Number(candidate.dataset.opCurvePoint);
    return Number.isFinite(value) ? Math.max(maximum, value) : maximum;
  }, 0) + 1;
  point.dataset.opCurvePoint = String(nextId);
  point.dataset.opX = String(x);
  point.dataset.opY = String(y);
  point.setAttribute("r", curve.dataset.opCurveRadius || "5");
  point.setAttribute("tabindex", "0");
  point.setAttribute("role", "slider");
  point.setAttribute("aria-label", "Curve point " + nextId);
  svg.appendChild(point);
  redrawCurve(curve);
  selectCurvePoint(root, curve, point);
  emit(root, "opcurvepointadd", { key: String(nextId), x, y, curve });
}


function rampStops(ramp) {
  return Array.from(ramp.querySelectorAll("[data-op-ramp-stop]"))
    .sort((a, b) => Number(a.dataset.opPosition || 0) - Number(b.dataset.opPosition || 0));
}

function paintRamp(ramp) {
  const stops = rampStops(ramp);
  const track = ramp.querySelector("[data-op-ramp-track]");
  if (!track) return stops;
  if (stops.length) {
    const interpolation = ramp.dataset.opRampInterpolation || "rgb";
    let gradient;
    if (interpolation === "constant") {
      gradient = [];
      const firstColor = stops[0].dataset.opColor || "#ffffff";
      gradient.push(firstColor + " 0%");
      for (let index = 1; index < stops.length; index += 1) {
        const previousColor = stops[index - 1].dataset.opColor || "#ffffff";
        const currentColor = stops[index].dataset.opColor || "#ffffff";
        const position = Math.max(0, Math.min(1, Number(stops[index].dataset.opPosition || 0))) * 100;
        gradient.push(previousColor + " " + position.toFixed(2) + "%");
        gradient.push(currentColor + " " + position.toFixed(2) + "%");
      }
      gradient.push((stops[stops.length - 1].dataset.opColor || "#ffffff") + " 100%");
    } else {
      gradient = stops.map((stop) => {
        const color = stop.dataset.opColor || "#ffffff";
        const position = Math.max(0, Math.min(1, Number(stop.dataset.opPosition || 0))) * 100;
        return color + " " + position.toFixed(2) + "%";
      });
    }
    track.style.background = "linear-gradient(90deg, " + gradient.join(", ") + ")";
  }
  stops.forEach((stop, index) => {
    const position = Math.max(0, Math.min(1, Number(stop.dataset.opPosition || 0)));
    stop.style.left = (position * 100) + "%";
    stop.style.setProperty("--op-stop-color", stop.dataset.opColor || "#ffffff");
    stop.setAttribute("aria-label", "Colour stop " + (index + 1) + " at " + Math.round(position * 100) + "%");
    stop.setAttribute("aria-valuenow", String(Math.round(position * 100)));
  });
  return stops;
}

function selectRampStop(root, ramp, stop) {
  ramp.querySelectorAll("[data-op-ramp-stop]").forEach((candidate) => {
    const active = candidate === stop;
    candidate.setAttribute("aria-selected", String(active));
    candidate.classList.toggle("is-selected", active);
  });
  const color = ramp.querySelector("[data-op-ramp-color]");
  const position = ramp.querySelector("[data-op-ramp-position]");
  if (color) color.value = stop?.dataset.opColor || "#ffffff";
  if (position) position.value = String(Number(stop?.dataset.opPosition || 0));
  emit(root, "oprampstopselect", {
    key: stop?.dataset.opRampStop || null,
    position: Number(stop?.dataset.opPosition || 0),
    color: stop?.dataset.opColor || null,
    ramp
  });
}

function updateRampStop(root, ramp, stop, position, previous) {
  const stops = rampStops(ramp);
  const index = stops.indexOf(stop);
  const low = index > 0 ? Number(stops[index - 1].dataset.opPosition || 0) + 0.001 : 0;
  const high = index + 1 < stops.length
    ? Number(stops[index + 1].dataset.opPosition || 1) - 0.001
    : 1;
  const next = Math.max(low, Math.min(high, position));
  stop.dataset.opPosition = String(next);
  paintRamp(ramp);
  const positionInput = ramp.querySelector("[data-op-ramp-position]");
  if (positionInput && ramp.contains(stop.ownerDocument.activeElement)) positionInput.value = String(next);
  emit(root, "oprampstopchange", {
    key: stop.dataset.opRampStop || stop.id || null,
    previous,
    position: next,
    color: stop.dataset.opColor || null,
    ramp
  });
}

function mixRampColors(left, right, amount) {
  const parse = (value) => {
    const hex = (value || "#ffffff").replace("#", "");
    const expanded = hex.length === 3
      ? hex.split("").map((part) => part + part).join("")
      : hex.slice(0, 6);
    return [0, 2, 4].map((index) => parseInt(expanded.slice(index, index + 2), 16) || 0);
  };
  const a = parse(left);
  const b = parse(right);
  return "#" + a.map((value, index) => Math.round(value + (b[index] - value) * amount)
    .toString(16).padStart(2, "0")).join("");
}

function sampleRampColor(stops, position, interpolation) {
  if (!stops.length) return "#ffffff";
  if (position <= Number(stops[0].dataset.opPosition || 0)) return stops[0].dataset.opColor || "#ffffff";
  const last = stops[stops.length - 1];
  if (position >= Number(last.dataset.opPosition || 1)) return last.dataset.opColor || "#ffffff";
  for (let index = 0; index < stops.length - 1; index += 1) {
    const left = stops[index];
    const right = stops[index + 1];
    const a = Number(left.dataset.opPosition || 0);
    const b = Number(right.dataset.opPosition || 1);
    if (position >= a && position <= b) {
      if (interpolation === "constant") return left.dataset.opColor || "#ffffff";
      return mixRampColors(left.dataset.opColor, right.dataset.opColor, (position - a) / Math.max(0.001, b - a));
    }
  }
  return last.dataset.opColor || "#ffffff";
}

function addRampStop(root, ramp, clientX) {
  const track = ramp.querySelector("[data-op-ramp-track]");
  if (!track) return;
  const rect = track.getBoundingClientRect();
  if (rect.width <= 0) return;
  const position = Math.max(0, Math.min(1, (clientX - rect.left) / rect.width));
  const stops = rampStops(ramp);
  if (stops.length >= 64 || stops.some((stop) => Math.abs(Number(stop.dataset.opPosition || 0) - position) < 0.001)) return;
  const color = sampleRampColor(stops, position, ramp.dataset.opRampInterpolation || "rgb");
  const id = stops.reduce((maximum, stop) => {
    const value = Number(stop.dataset.opRampStop);
    return Number.isFinite(value) ? Math.max(maximum, value) : maximum;
  }, 0) + 1;
  const stop = ramp.ownerDocument.createElement("button");
  stop.type = "button";
  stop.dataset.opRampStop = String(id);
  stop.dataset.opPosition = String(position);
  stop.dataset.opColor = color;
  stop.setAttribute("aria-selected", "false");
  stop.setAttribute("aria-label", "Colour stop " + id);
  ramp.querySelector("[data-op-ramp-track]").appendChild(stop);
  paintRamp(ramp);
  selectRampStop(root, ramp, stop);
  emit(root, "oprampstopadd", { key: String(id), position, color, ramp });
}

function clampFrame(frame, start, end) {
  const low = Number.isFinite(start) ? start : 0;
  const high = Number.isFinite(end) ? Math.max(low, end) : low;
  return Math.max(low, Math.min(high, Math.round(frame)));
}

export function mountOpenCodePersUI(root = document) {
  if (!root || !root.addEventListener || !root.querySelectorAll) {
    throw new TypeError("mountOpenCodePersUI expects a Document or Element root");
  }

  const onClick = (event) => {
    const target = event.target;
    if (!target || !target.closest) return;

    const commandOpen = target.closest("[data-op-command-open]");
    if (commandOpen && root.contains(commandOpen)) {
      openCommandPalette(root, commandOpen);
      return;
    }

    const paletteBackdrop = target.closest("[data-op-command-palette]");
    if (paletteBackdrop && target === paletteBackdrop) {
      closeCommandPalette(paletteBackdrop);
      return;
    }

    const commandClose = target.closest("[data-op-command-close]");
    if (commandClose && root.contains(commandClose)) {
      closeCommandPalette(commandClose.closest("[data-op-command-palette]"));
      return;
    }

    const command = target.closest("[data-op-command]");
    if (command && root.contains(command)) {
      const palette = command.closest("[data-op-command-palette]");
      if (palette) runCommand(root, palette, command);
      return;
    }

    const rampStop = target.closest("[data-op-ramp-stop]");
    if (rampStop && root.contains(rampStop)) {
      const ramp = rampStop.closest("[data-op-color-ramp]");
      if (ramp) selectRampStop(root, ramp, rampStop);
      return;
    }

    const sortButton = target.closest("[data-op-sort]");
    if (sortButton && root.contains(sortButton)) {
      const table = sortButton.closest("[data-op-table]");
      if (table) sortTable(root, table, sortButton);
      return;
    }

    const tableRow = target.closest("[data-op-row], tbody tr");
    if (tableRow && root.contains(tableRow)) {
      const table = tableRow.closest("[data-op-table]");
      if (table) {
        table.querySelectorAll("[data-op-row], tbody tr").forEach((row) => {
          row.setAttribute("aria-selected", String(row === tableRow));
        });
        emit(root, "optablerowselect", {
          key: tableRow.dataset.opRow || tableRow.id || null,
          row: tableRow,
          table
        });
      }
      return;
    }

    const curvePoint = target.closest("[data-op-curve-point]");
    if (curvePoint && root.contains(curvePoint)) {
      const curve = curvePoint.closest("[data-op-curve-editor]");
      if (curve) selectCurvePoint(root, curve, curvePoint);
      return;
    }

    const assetView = target.closest("[data-op-asset-view]");
    if (assetView && root.contains(assetView)) {
      const browser = assetView.closest("[data-op-asset-browser]");
      if (browser) {
        const view = assetView.dataset.opAssetView === "list" ? "list" : "grid";
        browser.dataset.opAssetView = view;
        browser.querySelectorAll("[data-op-asset-view]").forEach((button) => {
          button.setAttribute("aria-pressed", String(button === assetView));
        });
        const items = browser.querySelector("[data-op-asset-items]");
        if (items) items.dataset.opAssetView = view;
        emit(root, "opassetviewchange", { view, browser });
      }
      return;
    }

    const graphNode = target.closest("[data-op-node], .op-node");
    if (graphNode && root.contains(graphNode) && !target.closest("[data-op-port]")) {
      const canvas = graphNode.closest("[data-op-node-canvas]");
      if (canvas) {
        canvas.querySelectorAll("[data-op-node], .op-node").forEach((item) => {
          item.setAttribute("aria-selected", String(item === graphNode));
        });
        emit(root, "opgraphnodeselect", {
          key: graphNode.dataset.opNode || graphNode.id,
          node: graphNode
        });
      }
      return;
    }

    const assetItem = target.closest("[data-op-asset-item], .op-asset-card");
    if (assetItem && root.contains(assetItem)) {
      const browser = assetItem.closest("[data-op-asset-browser]");
      if (browser) selectAsset(root, browser, assetItem);
      return;
    }

    const graphPort = target.closest("[data-op-port]");
    if (graphPort && root.contains(graphPort)) {
      const canvas = graphPort.closest("[data-op-node-canvas]");
      const owner = graphPort.closest("[data-op-node], .op-node");
      if (canvas && owner) {
        const endpoint = {
          node: owner.dataset.opNode || owner.id,
          port: graphPort.dataset.opPort || graphPort.id,
          direction: graphPort.dataset.opDirection || "input",
          kind: graphPort.dataset.opKind || "any"
        };
        const pending = canvas._opPendingPort;
        if (!pending) {
          canvas._opPendingPort = { element: graphPort, endpoint };
          graphPort.setAttribute("aria-pressed", "true");
        } else {
          const compatible = pending.endpoint.direction !== endpoint.direction &&
            pending.endpoint.node !== endpoint.node &&
            (pending.endpoint.kind === "any" || endpoint.kind === "any" ||
             pending.endpoint.kind === endpoint.kind);
          pending.element.removeAttribute("aria-pressed");
          canvas._opPendingPort = null;
          if (compatible) {
            const from = pending.endpoint.direction === "output" ? pending.endpoint : endpoint;
            const to = pending.endpoint.direction === "input" ? pending.endpoint : endpoint;
            emit(root, "opgraphconnect", { from, to, canvas });
          }
        }
      }
      return;
    }

    const keyframe = target.closest("[data-op-timeline-key], .op-timeline__key");
    if (keyframe && root.contains(keyframe)) {
      const timeline = keyframe.closest("[data-op-timeline]");
      const frame = Number(keyframe.dataset.opFrame || 0);
      timeline?.querySelectorAll("[data-op-timeline-key], .op-timeline__key").forEach((item) => {
        item.setAttribute("aria-selected", String(item === keyframe));
      });
      if (timeline) {
        const readout = timeline.querySelector("[data-op-frame-readout]");
        if (readout) readout.textContent = String(frame).padStart(3, "0");
      }
      emit(root, "opkeyframeselect", {
        track: keyframe.dataset.opTrack || null,
        key: keyframe.dataset.opTimelineKey || keyframe.id || null,
        frame,
        element: keyframe
      });
      return;
    }

    const dismissToast = target.closest("[data-op-toast-dismiss]");
    if (dismissToast && root.contains(dismissToast)) {
      const toast = dismissToast.closest("[data-op-toast], .op-toast");
      if (toast) {
        emit(root, "optoastdismiss", { id: toast.dataset.opToast || toast.id || null });
        toast.remove();
      }
      return;
    }

    const sectionToggle = target.closest("[data-op-section-toggle]");
    if (sectionToggle && root.contains(sectionToggle)) {
      const panel = byId(root, sectionToggle.getAttribute("aria-controls"));
      if (panel) {
        const expanded = sectionToggle.getAttribute("aria-expanded") !== "false";
        sectionToggle.setAttribute("aria-expanded", String(!expanded));
        panel.hidden = expanded;
      }
      return;
    }

    const mobileTab = target.closest("[data-op-mobile-target]");
    if (mobileTab && root.contains(mobileTab)) {
      const workspace = mobileTab.closest("[data-op-mobile-workspace]") ||
        root.querySelector("[data-op-mobile-workspace]");
      const targetId = mobileTab.dataset.opMobileTarget;
      const panel = byId(root, targetId);
      if (workspace && panel) {
        workspace.querySelectorAll(":scope > [data-op-mobile-panel]").forEach((item) => {
          const active = item === panel;
          item.toggleAttribute("data-op-mobile-active", active);
        });
        const nav = mobileTab.closest("[data-op-mobile-nav]");
        if (nav) {
          nav.querySelectorAll("[data-op-mobile-target]").forEach((item) => {
            const active = item === mobileTab;
            item.setAttribute("aria-selected", String(active));
          });
        }
      }
      return;
    }

    const tab = target.closest('[role="tab"][data-op-target]');
    if (tab && root.contains(tab)) {
      const tabsRoot = tab.closest("[data-op-tabs]");
      if (tabsRoot) activateTab(tab, tabsRoot, root);
    }
  };

  const onKeyDown = (event) => {
    const target = event.target;
    if (!target || !target.closest) return;

    const rampStop = target.closest("[data-op-ramp-stop]");
    if (rampStop) {
      const ramp = rampStop.closest("[data-op-color-ramp]");
      if (ramp) {
        const stops = rampStops(ramp);
        const index = stops.indexOf(rampStop);
        const current = Number(rampStop.dataset.opPosition || 0);
        if ((event.key === "Delete" || event.key === "Backspace") && stops.length > 2) {
          event.preventDefault();
          emit(root, "oprampstopdelete", {
            key: rampStop.dataset.opRampStop || rampStop.id || null,
            position: current,
            color: rampStop.dataset.opColor || null,
            ramp
          });
          rampStop.remove();
          const nextStops = paintRamp(ramp);
          selectRampStop(root, ramp, nextStops[Math.max(0, index - 1)]);
          return;
        }
        if (event.key === "ArrowLeft" || event.key === "ArrowRight") {
          event.preventDefault();
          const step = event.shiftKey ? 0.001 : 0.01;
          const next = current + (event.key === "ArrowRight" ? step : -step);
          updateRampStop(root, ramp, rampStop, next, current);
          return;
        }
      }
    }

    const curvePoint = target.closest("[data-op-curve-point]");
    if (curvePoint) {
      const curve = curvePoint.closest("[data-op-curve-editor]");
      if (curve) {
        const currentX = Number(curvePoint.dataset.opX || 0);
        const currentY = Number(curvePoint.dataset.opY || 0);
        if ((event.key === "Delete" || event.key === "Backspace") &&
            curve.querySelectorAll("[data-op-curve-point]").length > 2) {
          event.preventDefault();
          emit(root, "opcurvepointdelete", {
            key: curvePoint.dataset.opCurvePoint || curvePoint.id || null,
            x: currentX,
            y: currentY,
            curve
          });
          curvePoint.remove();
          redrawCurve(curve);
          return;
        }
        const step = event.shiftKey ? 0.01 : 0.001;
        const dx = event.key === "ArrowLeft" ? -step : event.key === "ArrowRight" ? step : 0;
        const dy = event.key === "ArrowDown" ? -step : event.key === "ArrowUp" ? step : 0;
        if (dx || dy) {
          event.preventDefault();
          updateCurvePoint(root, curve, curvePoint, currentX + dx, currentY + dy, {
            x: currentX,
            y: currentY
          });
          return;
        }
      }
    }

    const selectedKey = target.closest("[data-op-timeline-key], .op-timeline__key");
    if (selectedKey) {
      const lane = selectedKey.closest("[data-op-timeline-lane], .op-timeline__lane");
      const timeline = selectedKey.closest("[data-op-timeline]");
      const start = Number(lane?.dataset.opFrameStart || timeline?.dataset.opFrameStart || 1);
      const end = Number(lane?.dataset.opFrameEnd || timeline?.dataset.opFrameEnd || 240);
      const current = Number(selectedKey.dataset.opFrame || start);
      if (event.key === "Delete" || event.key === "Backspace") {
        event.preventDefault();
        emit(root, "opkeyframedelete", {
          track: selectedKey.dataset.opTrack || lane?.dataset.opTrack || null,
          key: selectedKey.dataset.opTimelineKey || selectedKey.id || null,
          frame: current,
          element: selectedKey
        });
        selectedKey.remove();
        return;
      }
      if (event.key === "ArrowLeft" || event.key === "ArrowRight") {
        event.preventDefault();
        const step = event.shiftKey ? 10 : 1;
        const frame = clampFrame(current + (event.key === "ArrowRight" ? step : -step), start, end);
        selectedKey.dataset.opFrame = String(frame);
        selectedKey.style.left = ((frame - start) / Math.max(1, end - start) * 100) + "%";
        emit(root, "opkeyframechange", {
          track: selectedKey.dataset.opTrack || lane?.dataset.opTrack || null,
          key: selectedKey.dataset.opTimelineKey || selectedKey.id || null,
          previousFrame: current,
          frame,
          element: selectedKey
        });
        return;
      }
    }

    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "p") {
      const trigger = root.querySelector("[data-op-command-open]");
      if (trigger) {
        event.preventDefault();
        openCommandPalette(root, trigger);
        return;
      }
    }

    const palette = target.closest("[data-op-command-palette]") ||
      root.querySelector("[data-op-command-palette][data-op-open]");
    if (palette && palette.hasAttribute("data-op-open")) {
      if (event.key === "Escape") {
        event.preventDefault();
        closeCommandPalette(palette);
        return;
      }
      if (["ArrowDown", "ArrowUp", "Home", "End"].includes(event.key)) {
        const items = visibleCommands(palette);
        if (items.length) {
          const current = items.findIndex((item) => item.getAttribute("aria-selected") === "true");
          let next = current < 0 ? 0 : current;
          if (event.key === "ArrowDown") next = Math.min(items.length - 1, next + 1);
          if (event.key === "ArrowUp") next = Math.max(0, next - 1);
          if (event.key === "Home") next = 0;
          if (event.key === "End") next = items.length - 1;
          setActiveCommand(palette, items[next]);
          event.preventDefault();
        }
        return;
      }
      if (event.key === "Enter") {
        const active = visibleCommands(palette)
          .find((item) => item.getAttribute("aria-selected") === "true");
        if (active) {
          event.preventDefault();
          runCommand(root, palette, active);
        }
        return;
      }
    }

    const tab = target.closest('[role="tab"][data-op-target]');
    if (tab) {
      const tabsRoot = tab.closest("[data-op-tabs]");
      if (tabsRoot) {
        const tabs = Array.from(tabsRoot.querySelectorAll('[role="tab"][data-op-target]:not([disabled])'));
        const index = tabs.indexOf(tab);
        let next = index;
        if (event.key === "ArrowRight") next = (index + 1) % tabs.length;
        else if (event.key === "ArrowLeft") next = (index - 1 + tabs.length) % tabs.length;
        else if (event.key === "Home") next = 0;
        else if (event.key === "End") next = tabs.length - 1;
        if (next !== index && tabs[next]) {
          event.preventDefault();
          activateTab(tabs[next], tabsRoot, root, true);
        }
      }
    }

    const splitter = target.closest("[data-op-splitter]");
    if (!splitter) return;
    const parent = splitter.parentElement;
    if (!parent || !parent.classList.contains("op-split-layout")) return;

    const axis = parent.dataset.opAxis === "y" ? "y" : "x";
    const min = Number(splitter.dataset.opMin || 120);
    const extent = axis === "x" ? parent.clientWidth : parent.clientHeight;
    const max = Number(splitter.dataset.opMax || Math.max(min, extent - 120));
    const computed = parseFloat(getComputedStyle(parent).getPropertyValue("--op-split-before"));
    let value = Number(splitter.getAttribute("aria-valuenow")) || computed || extent / 3;

    if (event.key === "Home") value = min;
    else if (event.key === "End") value = max;
    else if (event.key === "ArrowLeft" && axis === "x") value -= event.shiftKey ? 1 : 12;
    else if (event.key === "ArrowRight" && axis === "x") value += event.shiftKey ? 1 : 12;
    else if (event.key === "ArrowUp" && axis === "y") value -= event.shiftKey ? 1 : 12;
    else if (event.key === "ArrowDown" && axis === "y") value += event.shiftKey ? 1 : 12;
    else return;

    event.preventDefault();
    value = Math.max(min, Math.min(max, value));
    parent.style.setProperty("--op-split-before", value + "px");
    splitter.setAttribute("aria-valuenow", String(Math.round(value)));
  };

  let drag = null;
  let rampDrag = null;
  let curveDrag = null;
  let keyDrag = null;
  let nodeDrag = null;
  let graphPan = null;

  const applyGraphTransform = (canvas, x, y, zoom) => {
    canvas.dataset.opPanX = String(x);
    canvas.dataset.opPanY = String(y);
    canvas.dataset.opZoom = String(zoom);
    canvas.style.setProperty("--op-graph-pan-x", x + "px");
    canvas.style.setProperty("--op-graph-pan-y", y + "px");
    canvas.style.setProperty("--op-graph-zoom", String(zoom));
  };

  const onWheel = (event) => {
    const canvas = event.target?.closest?.("[data-op-node-canvas]");
    if (!canvas || !root.contains(canvas)) return;
    event.preventDefault();
    const rect = canvas.getBoundingClientRect();
    const x = Number(canvas.dataset.opPanX || 0);
    const y = Number(canvas.dataset.opPanY || 0);
    const zoom = Number(canvas.dataset.opZoom || 1);
    const pointerX = event.clientX - rect.left;
    const pointerY = event.clientY - rect.top;
    const worldX = (pointerX - x) / zoom;
    const worldY = (pointerY - y) / zoom;
    const nextZoom = Math.max(0.35, Math.min(2.5, zoom * Math.exp(-event.deltaY * 0.001)));
    const nextX = pointerX - worldX * nextZoom;
    const nextY = pointerY - worldY * nextZoom;
    applyGraphTransform(canvas, nextX, nextY, nextZoom);
    emit(root, "opgraphviewchange", { panX: nextX, panY: nextY, zoom: nextZoom, canvas });
  };

  const onPointerDown = (event) => {
    const target = event.target;
    if (!target || !target.closest) return;

    const rampStop = target.closest("[data-op-ramp-stop]");
    if (rampStop && event.button === 0) {
      const ramp = rampStop.closest("[data-op-color-ramp]");
      if (ramp) {
        const previous = Number(rampStop.dataset.opPosition || 0);
        rampDrag = { ramp, stop: rampStop, pointerId: event.pointerId, previous };
        selectRampStop(root, ramp, rampStop);
        if (rampStop.setPointerCapture) rampStop.setPointerCapture(event.pointerId);
        event.preventDefault();
      }
      return;
    }

    const curvePoint = target.closest("[data-op-curve-point]");
    if (curvePoint && event.button === 0) {
      const curve = curvePoint.closest("[data-op-curve-editor]");
      if (curve) {
        const previous = {
          x: Number(curvePoint.dataset.opX || 0),
          y: Number(curvePoint.dataset.opY || 0)
        };
        curveDrag = { curve, point: curvePoint, pointerId: event.pointerId, previous };
        selectCurvePoint(root, curve, curvePoint);
        if (curvePoint.setPointerCapture) curvePoint.setPointerCapture(event.pointerId);
        event.preventDefault();
      }
      return;
    }

    const key = target.closest("[data-op-timeline-key], .op-timeline__key");
    if (key && event.button === 0) {
      const lane = key.closest("[data-op-timeline-lane], .op-timeline__lane");
      const timeline = key.closest("[data-op-timeline]");
      if (lane && timeline) {
        keyDrag = {
          key,
          lane,
          timeline,
          pointerId: event.pointerId,
          start: Number(lane.dataset.opFrameStart || timeline.dataset.opFrameStart || 1),
          end: Number(lane.dataset.opFrameEnd || timeline.dataset.opFrameEnd || 240)
        };
        key.setAttribute("aria-grabbed", "true");
        key.focus?.();
        if (key.setPointerCapture) key.setPointerCapture(event.pointerId);
        event.preventDefault();
      }
      return;
    }

    const nodeHeader = target.closest("[data-op-node-drag], .op-node__header");
    const node = nodeHeader?.closest("[data-op-node], .op-node");
    const graph = node?.closest("[data-op-node-canvas]") ||
      target.closest("[data-op-node-canvas]");
    if (nodeHeader && node && graph && event.button === 0) {
      const rect = node.getBoundingClientRect();
      const canvasZoom = Number(graph.dataset.opZoom || 1);
      graph.querySelectorAll("[data-op-node], .op-node").forEach((item) => {
        const selected = item === node;
        item.setAttribute("aria-selected", String(selected));
      });
      nodeDrag = {
        node,
        graph,
        pointerId: event.pointerId,
        startX: event.clientX,
        startY: event.clientY,
        left: Number.parseFloat(node.style.left) ||
          (rect.left - graph.getBoundingClientRect().left - Number(graph.dataset.opPanX || 0)) / canvasZoom,
        top: Number.parseFloat(node.style.top) ||
          (rect.top - graph.getBoundingClientRect().top - Number(graph.dataset.opPanY || 0)) / canvasZoom,
        zoom: canvasZoom
      };
      node.setAttribute("data-op-dragging", "true");
      if (nodeHeader.setPointerCapture) nodeHeader.setPointerCapture(event.pointerId);
      emit(root, "opgraphnodeselect", { key: node.dataset.opNode || node.id, node });
      event.preventDefault();
      return;
    }

    const graphCanvas = target.closest("[data-op-node-canvas]");
    if (graphCanvas && (event.button === 1 || (event.button === 0 && event.altKey))) {
      const rect = graphCanvas.getBoundingClientRect();
      graphPan = {
        canvas: graphCanvas,
        pointerId: event.pointerId,
        startX: event.clientX,
        startY: event.clientY,
        panX: Number(graphCanvas.dataset.opPanX || 0),
        panY: Number(graphCanvas.dataset.opPanY || 0)
      };
      if (graphCanvas.setPointerCapture) graphCanvas.setPointerCapture(event.pointerId);
      event.preventDefault();
      return;
    }

    const splitter = target.closest("[data-op-splitter]");
    if (!splitter || event.button !== 0) return;
    const parent = splitter.parentElement;
    if (!parent || !parent.classList.contains("op-split-layout")) return;

    const axis = parent.dataset.opAxis === "y" ? "y" : "x";
    const rect = parent.getBoundingClientRect();
    const min = Number(splitter.dataset.opMin || 120);
    const extent = axis === "x" ? rect.width : rect.height;
    const max = Number(splitter.dataset.opMax || Math.max(min, extent - 120));
    const coordinate = axis === "x" ? event.clientX : event.clientY;
    const computed = parseFloat(getComputedStyle(parent).getPropertyValue("--op-split-before"));
    const initial = Number(splitter.getAttribute("aria-valuenow")) || computed || extent / 3;

    drag = {
      splitter,
      parent,
      axis,
      min,
      max,
      start: coordinate,
      initial,
      pointerId: event.pointerId
    };
    if (splitter.setPointerCapture) splitter.setPointerCapture(event.pointerId);
    splitter.focus();
    event.preventDefault();
  };

  const onPointerMove = (event) => {
    if (rampDrag && event.pointerId === rampDrag.pointerId) {
      const track = rampDrag.ramp.querySelector("[data-op-ramp-track]");
      const rect = track?.getBoundingClientRect();
      if (rect && rect.width > 0) {
        const position = (event.clientX - rect.left) / rect.width;
        updateRampStop(root, rampDrag.ramp, rampDrag.stop, position, rampDrag.previous);
      }
      return;
    }

    if (curveDrag && event.pointerId === curveDrag.pointerId) {
      const position = curvePointFromClient(curveDrag.curve, event.clientX, event.clientY);
      if (position) {
        updateCurvePoint(
          root,
          curveDrag.curve,
          curveDrag.point,
          position.x,
          position.y,
          curveDrag.previous
        );
      }
      return;
    }

    if (drag && event.pointerId === drag.pointerId) {
      const coordinate = drag.axis === "x" ? event.clientX : event.clientY;
      const next = Math.max(drag.min, Math.min(drag.max, drag.initial + coordinate - drag.start));
      drag.parent.style.setProperty("--op-split-before", next + "px");
      drag.splitter.setAttribute("aria-valuenow", String(Math.round(next)));
      return;
    }

    if (keyDrag && event.pointerId === keyDrag.pointerId) {
      const rect = keyDrag.lane.getBoundingClientRect();
      if (rect.width <= 0) return;
      const fraction = Math.max(0, Math.min(1, (event.clientX - rect.left) / rect.width));
      const frame = clampFrame(
        keyDrag.start + fraction * (keyDrag.end - keyDrag.start),
        keyDrag.start,
        keyDrag.end
      );
      const previous = Number(keyDrag.key.dataset.opFrame || keyDrag.start);
      if (frame !== previous) {
        keyDrag.key.dataset.opFrame = String(frame);
        keyDrag.key.style.left = ((frame - keyDrag.start) / Math.max(1, keyDrag.end - keyDrag.start) * 100) + "%";
        const playhead = keyDrag.timeline.querySelector("[data-op-timeline-playhead]");
        if (playhead) playhead.style.setProperty("--op-playhead", ((frame - keyDrag.start) / Math.max(1, keyDrag.end - keyDrag.start) * 100) + "%");
        emit(root, "opkeyframechange", {
          track: keyDrag.key.dataset.opTrack || keyDrag.lane.dataset.opTrack || null,
          key: keyDrag.key.dataset.opTimelineKey || keyDrag.key.id || null,
          previousFrame: previous,
          frame,
          element: keyDrag.key
        });
      }
      return;
    }

    if (nodeDrag && event.pointerId === nodeDrag.pointerId) {
      const left = nodeDrag.left + (event.clientX - nodeDrag.startX) / nodeDrag.zoom;
      const top = nodeDrag.top + (event.clientY - nodeDrag.startY) / nodeDrag.zoom;
      nodeDrag.node.style.left = left + "px";
      nodeDrag.node.style.top = top + "px";
      emit(root, "opgraphnodechange", {
        key: nodeDrag.node.dataset.opNode || nodeDrag.node.id,
        x: left,
        y: top,
        node: nodeDrag.node
      });
      return;
    }

    if (graphPan && event.pointerId === graphPan.pointerId) {
      const x = graphPan.panX + event.clientX - graphPan.startX;
      const y = graphPan.panY + event.clientY - graphPan.startY;
      applyGraphTransform(graphPan.canvas, x, y, Number(graphPan.canvas.dataset.opZoom || 1));
    }
  };

  const onPointerUp = (event) => {
    if (rampDrag && event.pointerId === rampDrag.pointerId) {
      if (rampDrag.stop.releasePointerCapture) rampDrag.stop.releasePointerCapture(event.pointerId);
      rampDrag = null;
      return;
    }
    if (curveDrag && event.pointerId === curveDrag.pointerId) {
      if (curveDrag.point.releasePointerCapture) {
        curveDrag.point.releasePointerCapture(event.pointerId);
      }
      curveDrag = null;
      return;
    }
    if (drag && event.pointerId === drag.pointerId) {
      if (drag.splitter.releasePointerCapture) {
        drag.splitter.releasePointerCapture(drag.pointerId);
      }
      drag = null;
      return;
    }
    if (keyDrag && event.pointerId === keyDrag.pointerId) {
      keyDrag.key.removeAttribute("aria-grabbed");
      if (keyDrag.key.releasePointerCapture) keyDrag.key.releasePointerCapture(event.pointerId);
      keyDrag = null;
      return;
    }
    if (nodeDrag && event.pointerId === nodeDrag.pointerId) {
      nodeDrag.node.removeAttribute("data-op-dragging");
      nodeDrag = null;
      return;
    }
    if (graphPan && event.pointerId === graphPan.pointerId) {
      if (graphPan.canvas.releasePointerCapture) graphPan.canvas.releasePointerCapture(event.pointerId);
      graphPan = null;
    }
  };

  const onInput = (event) => {
    const target = event.target;
    if (!target || !target.matches) return;
    if (target.matches("[data-op-command-search]")) {
      const palette = target.closest("[data-op-command-palette]");
      if (palette) filterCommands(palette);
      return;
    }
    if (target.matches("[data-op-ramp-interpolation]")) {
      const ramp = target.closest("[data-op-color-ramp]");
      if (ramp) {
        ramp.dataset.opRampInterpolation = target.value === "constant" ? "constant" : "rgb";
        paintRamp(ramp);
        emit(root, "oprampinterpolationchange", {
          interpolation: ramp.dataset.opRampInterpolation,
          ramp
        });
      }
      return;
    }
    if (target.matches("[data-op-ramp-color]")) {
      const ramp = target.closest("[data-op-color-ramp]");
      const stop = ramp?.querySelector('[data-op-ramp-stop][aria-selected="true"]');
      if (ramp && stop) {
        const previous = stop.dataset.opColor || "#ffffff";
        stop.dataset.opColor = target.value;
        paintRamp(ramp);
        emit(root, "oprampstopchange", {
          key: stop.dataset.opRampStop || null,
          previous: { color: previous },
          position: Number(stop.dataset.opPosition || 0),
          color: target.value,
          ramp
        });
      }
      return;
    }
    if (target.matches("[data-op-ramp-position]")) {
      const ramp = target.closest("[data-op-color-ramp]");
      const stop = ramp?.querySelector('[data-op-ramp-stop][aria-selected="true"]');
      if (ramp && stop && Number.isFinite(Number(target.value))) {
        updateRampStop(
          root,
          ramp,
          stop,
          Number(target.value),
          Number(stop.dataset.opPosition || 0)
        );
      }
      return;
    }
    if (target.matches("[data-op-table-search]")) {
      const table = target.closest("[data-op-table]");
      if (table) filterTable(table, target.value || "");
      return;
    }
    if (target.matches("[data-op-asset-search]")) {
      const browser = target.closest("[data-op-asset-browser]");
      if (browser) filterAssets(browser, target.value || "");
      return;
    }
    if (target.matches("[data-op-frame]")) {
      const timeline = target.closest("[data-op-timeline]");
      const frame = Number(target.value);
      if (timeline && Number.isFinite(frame)) {
        const readout = timeline.querySelector("[data-op-frame-readout]");
        if (readout) readout.textContent = String(frame).padStart(3, "0");
        emit(root, "opframechange", { frame, timeline });
      }
    }
  };

  const onChange = (event) => {
    const target = event.target;
    if (!target || !target.matches) return;
    if (target.matches("[data-op-asset-search]")) {
      const browser = target.closest("[data-op-asset-browser]");
      if (browser) filterAssets(browser, target.value || "");
    }
    if (target.matches("[data-op-frame]")) {
      const timeline = target.closest("[data-op-timeline]");
      if (timeline) {
        const frame = Number(target.value);
        emit(root, "opframechange", { frame, timeline });
      }
    }
  };

  const onDoubleClick = (event) => {
    const ramp = event.target?.closest?.("[data-op-color-ramp]");
    if (ramp && root.contains(ramp)) {
      if (event.target.closest("[data-op-ramp-stop]")) return;
      addRampStop(root, ramp, event.clientX);
      return;
    }
    const curve = event.target?.closest?.("[data-op-curve-editor]");
    if (!curve || !root.contains(curve)) return;
    if (event.target.closest("[data-op-curve-point]")) return;
    addCurvePoint(root, curve, event.clientX, event.clientY);
  };

  root.addEventListener("click", onClick);
  root.addEventListener("dblclick", onDoubleClick);
  root.addEventListener("input", onInput);
  root.addEventListener("change", onChange);
  root.addEventListener("keydown", onKeyDown);
  root.addEventListener("pointerdown", onPointerDown);
  root.addEventListener("pointermove", onPointerMove);
  root.addEventListener("pointerup", onPointerUp);
  root.addEventListener("wheel", onWheel, { passive: false });
  root.addEventListener("pointercancel", onPointerUp);

  root.querySelectorAll("[data-op-color-ramp]").forEach((ramp) => {
    const stops = paintRamp(ramp);
    if (stops.length) selectRampStop(root, ramp, stops[0]);
  });
  root.querySelectorAll("[data-op-table]").forEach((table) => {
    const search = table.querySelector("[data-op-table-search]");
    filterTable(table, search?.value || "");
  });
  root.querySelectorAll("[data-op-curve-editor]").forEach((curve) => redrawCurve(curve));
  root.querySelectorAll("[data-op-command-palette]").forEach((palette) => {
    palette.hidden = !palette.hasAttribute("data-op-open");
    filterCommands(palette);
  });
  root.querySelectorAll("[data-op-asset-browser]").forEach((browser) => {
    const search = browser.querySelector("[data-op-asset-search]");
    filterAssets(browser, search?.value || "");
    const items = browser.querySelector("[data-op-asset-items]");
    if (items && browser.dataset.opAssetView) items.dataset.opAssetView = browser.dataset.opAssetView;
  });
  root.querySelectorAll("[data-op-section-toggle]").forEach((button) => {
    const panel = byId(root, button.getAttribute("aria-controls"));
    if (panel && button.getAttribute("aria-expanded") === "false") panel.hidden = true;
  });
  root.querySelectorAll("[data-op-tabs]").forEach((tabsRoot) => {
    const selected = tabsRoot.querySelector('[role="tab"][aria-selected="true"][data-op-target]')
      || tabsRoot.querySelector('[role="tab"][data-op-target]');
    if (selected) activateTab(selected, tabsRoot, root);
  });

  return () => {
    root.removeEventListener("click", onClick);
    root.removeEventListener("dblclick", onDoubleClick);
    root.removeEventListener("input", onInput);
    root.removeEventListener("change", onChange);
    root.removeEventListener("keydown", onKeyDown);
    root.removeEventListener("pointerdown", onPointerDown);
    root.removeEventListener("pointermove", onPointerMove);
    root.removeEventListener("pointerup", onPointerUp);
    root.removeEventListener("wheel", onWheel);
    root.removeEventListener("pointercancel", onPointerUp);
    if (drag && drag.splitter.releasePointerCapture) {
      drag.splitter.releasePointerCapture(drag.pointerId);
    }
    drag = null;
    rampDrag = null;
    curveDrag = null;
    keyDrag?.key.removeAttribute("aria-grabbed");
    nodeDrag?.node.removeAttribute("data-op-dragging");
    graphPan = null;
    keyDrag = null;
    nodeDrag = null;
  };
}


/**
 * Mirror an existing Primer-style data-color-mode attribute into OpenCodePers.
 * Returns a cleanup function that disconnects the observer.
 */
export function syncOpenCodePersMode(uiRoot, sourceElement) {
  if (!uiRoot || !uiRoot.setAttribute) {
    throw new TypeError("syncOpenCodePersMode expects an element root");
  }
  const owner = uiRoot.nodeType === 9 ? uiRoot : uiRoot.ownerDocument;
  const source = sourceElement || (owner && owner.documentElement);
  if (!source || !source.getAttribute) return () => {};

  const apply = () => {
    const mode = source.getAttribute("data-color-mode");
    if (mode === "dark" || mode === "light" || mode === "auto") {
      uiRoot.setAttribute("data-op-mode", mode);
    }
  };
  apply();

  if (!globalThis.MutationObserver) return () => {};
  const observer = new MutationObserver(apply);
  observer.observe(source, { attributes: true, attributeFilter: ["data-color-mode"] });
  return () => observer.disconnect();
}

export const version = "0.3.0";
