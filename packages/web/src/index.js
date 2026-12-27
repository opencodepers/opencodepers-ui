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

export function mountOpenCodePersUI(root = document) {
  if (!root || !root.addEventListener || !root.querySelectorAll) {
    throw new TypeError("mountOpenCodePersUI expects a Document or Element root");
  }

  const onClick = (event) => {
    const target = event.target;
    if (!target || !target.closest) return;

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

  root.addEventListener("click", onClick);
  root.addEventListener("keydown", onKeyDown);
  root.addEventListener("pointerdown", onPointerDown);
  root.addEventListener("pointermove", onPointerMove);
  root.addEventListener("pointerup", onPointerUp);
  root.addEventListener("pointercancel", onPointerUp);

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

export const version = "0.1.0";
