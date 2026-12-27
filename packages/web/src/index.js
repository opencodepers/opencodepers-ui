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
  for (const item of palette.querySelectorAll("[data-op-command]")) {
    const haystack = [
      item.textContent,
      item.dataset.opCommand,
      item.dataset.opKeywords,
      item.dataset.opCategory
    ].filter(Boolean).join(" ").toLocaleLowerCase();
    const match = !query || haystack.includes(query);
    item.hidden = !match || item.disabled;
    item.setAttribute("aria-hidden", String(item.hidden));
    if (match && !item.disabled && !first) first = item;
  }
  setActiveCommand(palette, first);
  const empty = palette.querySelector("[data-op-command-empty]");
  if (empty) empty.hidden = Boolean(first);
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

    const assetItem = target.closest("[data-op-asset-item], .op-asset-card");
    if (assetItem && root.contains(assetItem)) {
      const browser = assetItem.closest("[data-op-asset-browser]");
      if (browser) selectAsset(root, browser, assetItem);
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
  const onPointerDown = (event) => {
    const target = event.target;
    const splitter = target && target.closest ? target.closest("[data-op-splitter]") : null;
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
    if (!drag || event.pointerId !== drag.pointerId) return;
    const coordinate = drag.axis === "x" ? event.clientX : event.clientY;
    const next = Math.max(drag.min, Math.min(drag.max, drag.initial + coordinate - drag.start));
    drag.parent.style.setProperty("--op-split-before", next + "px");
    drag.splitter.setAttribute("aria-valuenow", String(Math.round(next)));
  };

  const onPointerUp = (event) => {
    if (!drag || event.pointerId !== drag.pointerId) return;
    if (drag.splitter.releasePointerCapture) {
      drag.splitter.releasePointerCapture(drag.pointerId);
    }
    drag = null;
  };

  const onInput = (event) => {
    const target = event.target;
    if (!target || !target.matches) return;
    if (target.matches("[data-op-command-search]")) {
      const palette = target.closest("[data-op-command-palette]");
      if (palette) filterCommands(palette);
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

  root.addEventListener("click", onClick);
  root.addEventListener("input", onInput);
  root.addEventListener("change", onChange);
  root.addEventListener("keydown", onKeyDown);
  root.addEventListener("pointerdown", onPointerDown);
  root.addEventListener("pointermove", onPointerMove);
  root.addEventListener("pointerup", onPointerUp);
  root.addEventListener("pointercancel", onPointerUp);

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
    root.removeEventListener("input", onInput);
    root.removeEventListener("change", onChange);
    root.removeEventListener("keydown", onKeyDown);
    root.removeEventListener("pointerdown", onPointerDown);
    root.removeEventListener("pointermove", onPointerMove);
    root.removeEventListener("pointerup", onPointerUp);
    root.removeEventListener("pointercancel", onPointerUp);
    if (drag && drag.splitter.releasePointerCapture) {
      drag.splitter.releasePointerCapture(drag.pointerId);
    }
    drag = null;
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

export const version = "0.2.0";
