/**
 * ERA Office — scenario depth helpers (Wave A).
 * Shared by Drive / Docs / Tables / Presentations (Browser + Solo + Corporate).
 */
(function (global) {
  "use strict";

  var DRAFT_PREFIX = "era_office_draft:";
  var RECENT_KEY = "era_office_recent_v1";
  var PENDING_TEMPLATE_KEY = "era_pending_template";
  var MAX_RECENT = 20;
  var DRAFT_TTL_MS = 7 * 24 * 60 * 60 * 1000;

  function templatesBase() {
    if (global.__ERA_TEMPLATES_BASE__) return String(global.__ERA_TEMPLATES_BASE__);
    // Browser (workspace /office-assets) and Solo bridge share the same mount.
    return "/office-assets/templates/";
  }

  async function fetchJson(url) {
    var res = await fetch(url, { credentials: "same-origin" });
    if (!res.ok) throw new Error("HTTP " + res.status + " for " + url);
    return res.json();
  }

  async function loadManifest() {
    return fetchJson(templatesBase() + "manifest.json");
  }

  async function loadTemplate(entry) {
    var data = await fetchJson(templatesBase() + entry.file);
    return { entry: entry, data: data };
  }

  function setPendingTemplate(kind, id) {
    try {
      sessionStorage.setItem(
        PENDING_TEMPLATE_KEY,
        JSON.stringify({ kind: kind, id: id, at: Date.now() })
      );
    } catch (_) {}
  }

  function takePendingTemplate(expectedKind) {
    try {
      var raw = sessionStorage.getItem(PENDING_TEMPLATE_KEY);
      if (!raw) return null;
      sessionStorage.removeItem(PENDING_TEMPLATE_KEY);
      var p = JSON.parse(raw);
      if (expectedKind && p.kind !== expectedKind) return null;
      if (Date.now() - (p.at || 0) > 5 * 60 * 1000) return null;
      return p;
    } catch (_) {
      return null;
    }
  }

  function draftKey(kind, docId) {
    return DRAFT_PREFIX + kind + ":" + (docId || "local");
  }

  function saveDraft(kind, docId, payload) {
    try {
      var key = draftKey(kind, docId);
      localStorage.setItem(
        key,
        JSON.stringify({
          kind: kind,
          docId: docId || null,
          savedAt: Date.now(),
          payload: payload,
        })
      );
    } catch (_) {}
  }

  function loadDraft(kind, docId) {
    try {
      var raw = localStorage.getItem(draftKey(kind, docId));
      if (!raw) return null;
      var d = JSON.parse(raw);
      if (!d || !d.savedAt || Date.now() - d.savedAt > DRAFT_TTL_MS) {
        localStorage.removeItem(draftKey(kind, docId));
        return null;
      }
      return d;
    } catch (_) {
      return null;
    }
  }

  function clearDraft(kind, docId) {
    try {
      localStorage.removeItem(draftKey(kind, docId));
    } catch (_) {}
  }

  function listDrafts(kind) {
    var out = [];
    try {
      for (var i = 0; i < localStorage.length; i++) {
        var k = localStorage.key(i);
        if (!k || k.indexOf(DRAFT_PREFIX) !== 0) continue;
        var raw = localStorage.getItem(k);
        if (!raw) continue;
        var d = JSON.parse(raw);
        if (kind && d.kind !== kind) continue;
        if (Date.now() - (d.savedAt || 0) > DRAFT_TTL_MS) continue;
        out.push(d);
      }
    } catch (_) {}
    out.sort(function (a, b) {
      return (b.savedAt || 0) - (a.savedAt || 0);
    });
    return out;
  }

  function pushRecent(item) {
    try {
      var list = [];
      try {
        list = JSON.parse(localStorage.getItem(RECENT_KEY) || "[]") || [];
      } catch (_) {
        list = [];
      }
      var key = (item.kind || "") + ":" + (item.id || item.path || item.title || "");
      list = list.filter(function (x) {
        var k = (x.kind || "") + ":" + (x.id || x.path || x.title || "");
        return k !== key;
      });
      list.unshift({
        kind: item.kind,
        id: item.id || null,
        path: item.path || null,
        title: item.title || "Без названия",
        at: Date.now(),
        href: item.href || null,
      });
      if (list.length > MAX_RECENT) list = list.slice(0, MAX_RECENT);
      localStorage.setItem(RECENT_KEY, JSON.stringify(list));
    } catch (_) {}
  }

  function listRecent(limit) {
    try {
      var list = JSON.parse(localStorage.getItem(RECENT_KEY) || "[]") || [];
      if (limit && list.length > limit) return list.slice(0, limit);
      return list;
    } catch (_) {
      return [];
    }
  }

  function showBanner(host, opts) {
    if (!host) return null;
    var existing = host.querySelector(".era-sd-banner");
    if (existing) existing.remove();
    var el = document.createElement("div");
    el.className = "era-sd-banner";
    el.setAttribute("role", "status");
    el.style.cssText =
      "display:flex;gap:12px;align-items:center;flex-wrap:wrap;padding:8px 12px;" +
      "background:#fff8e6;border-bottom:1px solid #e6d5a8;font:13px/1.4 system-ui,sans-serif;color:#333;";
    var msg = document.createElement("span");
    msg.textContent = opts.message || "";
    el.appendChild(msg);
    (opts.actions || []).forEach(function (a) {
      var btn = document.createElement("button");
      btn.type = "button";
      btn.textContent = a.label;
      btn.style.cssText =
        "padding:4px 10px;border:1px solid #c9b48a;border-radius:4px;background:#fff;cursor:pointer;";
      btn.addEventListener("click", function () {
        a.onClick && a.onClick();
      });
      el.appendChild(btn);
    });
    if (opts.dismissible !== false) {
      var close = document.createElement("button");
      close.type = "button";
      close.textContent = "×";
      close.setAttribute("aria-label", "Закрыть");
      close.style.cssText =
        "margin-left:auto;border:0;background:transparent;font-size:18px;cursor:pointer;line-height:1;";
      close.addEventListener("click", function () {
        el.remove();
      });
      el.appendChild(close);
    }
    host.insertBefore(el, host.firstChild);
    return el;
  }

  function showCompatReport(host, warnings) {
    if (!host || !warnings || !warnings.length) return null;
    return showBanner(host, {
      message: "Импорт: " + warnings.length + " предупрежд. — " + warnings.slice(0, 3).join("; "),
      actions: [
        {
          label: "Подробнее",
          onClick: function () {
            alert("Совместимость импорта:\n\n• " + warnings.join("\n• "));
          },
        },
      ],
    });
  }

  function printDocument() {
    try {
      global.print();
    } catch (e) {
      alert("Печать недоступна: " + (e && e.message ? e.message : e));
    }
  }

  /** PDF via browser print dialog (Save as PDF). Same path Browser/Solo/Corp. No server PDF. */
  function exportPdfHint() {
    var msg =
      "PDF: в диалоге печати выберите «Сохранить как PDF» / «Microsoft Print to PDF».\n\n" +
      "Отдельный серверный PDF не используется (print pipeline).";
    try {
      alert(msg);
    } catch (_) {}
    printDocument();
  }

  function formatRecentTime(ts) {
    if (!ts) return "";
    try {
      return new Date(ts).toLocaleString();
    } catch (_) {
      return "";
    }
  }

  global.EraScenarioDepth = {
    templatesBase: templatesBase,
    loadManifest: loadManifest,
    loadTemplate: loadTemplate,
    setPendingTemplate: setPendingTemplate,
    takePendingTemplate: takePendingTemplate,
    saveDraft: saveDraft,
    loadDraft: loadDraft,
    clearDraft: clearDraft,
    listDrafts: listDrafts,
    pushRecent: pushRecent,
    listRecent: listRecent,
    showBanner: showBanner,
    showCompatReport: showCompatReport,
    printDocument: printDocument,
    exportPdfHint: exportPdfHint,
    formatRecentTime: formatRecentTime,
    PENDING_TEMPLATE_KEY: PENDING_TEMPLATE_KEY,
  };
})(typeof window !== "undefined" ? window : globalThis);
