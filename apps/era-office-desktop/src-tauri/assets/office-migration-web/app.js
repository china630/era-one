/* ERA Migration Studio (Phase F) — SSOT under ui/office-migration/web/
 * Solo: mirror later into desktop assets; CLI already writes studio-report.json.
 * Honesty: migrate → Era Script only. No VBA execute.
 */
(function () {
  const $ = (id) => document.getElementById(id);
  const status = (msg, kind) => {
    const el = $("status");
    el.textContent = msg;
    el.className = kind || "";
  };

  function b64utf8(text) {
    const bytes = new TextEncoder().encode(text);
    let bin = "";
    bytes.forEach((b) => {
      bin += String.fromCharCode(b);
    });
    return btoa(bin);
  }

  $("btnMigrate").addEventListener("click", async () => {
    const api = $("api").value.replace(/\/$/, "");
    const token = $("token").value.trim();
    const filename = $("filename").value.trim() || "demo.bas";
    const source = $("source").value;
    const frm = $("frm").value.trim();
    if (!source.trim()) {
      status("Paste .bas source or studio-report.json", "err");
      return;
    }
    // If user pasted a studio-report, just render it.
    try {
      const maybe = JSON.parse(source);
      if (maybe && maybe.title && String(maybe.title).includes("Migration Studio")) {
        $("out").textContent = JSON.stringify(maybe, null, 2);
        status("Rendered local studio-report (no API call)", "ok");
        return;
      }
    } catch (_) {
      /* treat as VBA source */
    }
    status("Migrating…");
    const body = {
      source_b64: b64utf8(source),
      filename,
      llm: null,
      forms: [],
    };
    if (frm) {
      body.forms.push({ name: "frmExport.frm", source: frm });
    }
    try {
      const res = await fetch(api + "/api/v1/migrate/vba", {
        method: "POST",
        headers: {
          "content-type": "application/json",
          Authorization: "Bearer " + token,
        },
        body: JSON.stringify(body),
      });
      const text = await res.text();
      let data;
      try {
        data = JSON.parse(text);
      } catch {
        data = { raw: text };
      }
      if (!res.ok) {
        $("out").textContent = JSON.stringify(data, null, 2);
        status("HTTP " + res.status, "err");
        return;
      }
      $("out").textContent = JSON.stringify(data, null, 2);
      const pct = data.manifest && data.manifest.coverage_pct;
      status(
        "OK — " +
          (data.honesty || "migrate-only") +
          (pct != null ? " · coverage " + Number(pct).toFixed(1) + "%" : ""),
        "ok"
      );
    } catch (e) {
      status(String(e.message || e), "err");
      $("out").textContent = String(e);
    }
  });

  $("btnLoadReport").addEventListener("click", () => {
    try {
      const data = JSON.parse($("source").value);
      $("out").textContent = JSON.stringify(data, null, 2);
      status("studio-report loaded", "ok");
    } catch (e) {
      status("Not valid JSON: " + e.message, "err");
    }
  });
})();
