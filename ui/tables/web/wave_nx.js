/* Waves NX–NC Tables — real dual-target extras (not honesty-only). Requires EraTablesAPI. */
(function () {
  'use strict';

  function A() {
    return window.EraTablesAPI || {};
  }

  function status(msg, err) {
    if (A().setAuthStatus) A().setAuthStatus(msg, !!err);
  }

  function commit(addr, value, formula) {
    const raw = formula || value || '';
    if (A().commitCell) {
      A().commitCell(addr, raw);
      return;
    }
    const st = A().getSheetState && A().getSheetState();
    if (!st) return;
    if (!st.cells) st.cells = {};
    const isF = String(raw).startsWith('=');
    st.cells[addr] = { value: isF ? '' : raw, formula: isF ? raw : '' };
  }

  function seedFilterDemo() {
    commit('A1', 'alpha', '');
    commit('A2', 'beta', '');
    commit('A3', 'alpha', '');
    commit('B1', 'TRUE', '');
    commit('B2', 'FALSE', '');
    commit('B3', 'TRUE', '');
    commit('C1', '', '=FILTER(A1:A3,B1:B3)');
    commit('C2', '', '=UNIQUE(A1:A3)');
    commit('C3', '', '=SORT(A1:A3)');
    status(
      'FILTER/UNIQUE/SORT seeded (scalar/first match — ≠ Excel dynamic arrays). Recalc via WS/Solo cells envelope.',
      false
    );
    if (A().paintGridValues) A().paintGridValues();
    if (A().scheduleRefresh) A().scheduleRefresh();
  }

  function defineNamedFunction() {
    const name = window.prompt('Named function name (≠ LAMBDA)', 'DOUBLE');
    if (!name) return;
    const body = window.prompt('Body with ARG1..ARGn (e.g. ARG1*2)', 'ARG1*2');
    if (body == null) return;
    if (A().setNamedFunction) A().setNamedFunction(name, body);
    const fn = String(name).toUpperCase();
    commit('D1', '7', '');
    commit('E1', '', '=' + fn + '(D1)');
    status('Named function ' + fn + '() persisted + sample =' + fn + '(D1)', false);
    if (A().paintGridValues) A().paintGridValues();
    if (A().scheduleRefresh) A().scheduleRefresh();
  }

  function writeCrosstabToSheet() {
    const api = A();
    const range = window.prompt('Crosstab source range', 'A1:C20');
    if (!range) return;
    const rowField = (window.prompt('Row field column letter', 'A') || 'A').toUpperCase();
    const valField = (window.prompt('Value field column letter', 'C') || 'C').toUpperCase();
    const outStart = (window.prompt('Write results starting at', 'G1') || 'G1').toUpperCase();
    const cells = (api.getSheetState && api.getSheetState().cells) || {};
    const bounds = api.parseRangeStr ? api.parseRangeStr(range) : null;
    const rowCol = api.parseAddr ? api.parseAddr(rowField + '1') : null;
    const valCol = api.parseAddr ? api.parseAddr(valField + '1') : null;
    if (!rowCol || !valCol) {
      status('Bad row/value column', true);
      return;
    }
    const groups = {};
    if (bounds && api.makeAddr) {
      for (let r = bounds.r1; r <= bounds.r2; r++) {
        const keyAddr = api.makeAddr(rowCol.col, r);
        const valAddr = api.makeAddr(valCol.col, r);
        const key = String((cells[keyAddr] && cells[keyAddr].value) || '').trim() || '(blank)';
        const n = parseFloat((cells[valAddr] && cells[valAddr].value) || '0');
        groups[key] = (groups[key] || 0) + (isNaN(n) ? 0 : n);
      }
    } else {
      Object.keys(cells).forEach((addr) => {
        const p = api.parseAddr && api.parseAddr(addr);
        if (!p) return;
        const letter = api.colLetter ? api.colLetter(p.col) : String.fromCharCode(65 + p.col);
        if (letter !== rowField) return;
        const key = String((cells[addr] && cells[addr].value) || '').trim() || '(blank)';
        const valAddr =
          (api.makeAddr && api.makeAddr(valCol.col, p.row)) || valField + p.row;
        const n = parseFloat((cells[valAddr] && cells[valAddr].value) || '0');
        groups[key] = (groups[key] || 0) + (isNaN(n) ? 0 : n);
      });
    }
    const out = api.parseAddr && api.parseAddr(outStart);
    if (!out) {
      status('Bad output cell', true);
      return;
    }
    commit(outStart, 'Row', '');
    const hdr2 = api.makeAddr ? api.makeAddr(out.col + 1, out.row) : 'H1';
    commit(hdr2, 'Sum', '');
    let r = out.row + 1;
    Object.keys(groups)
      .sort()
      .forEach((k) => {
        const a1 = api.makeAddr ? api.makeAddr(out.col, r) : 'G' + r;
        const a2 = api.makeAddr ? api.makeAddr(out.col + 1, r) : 'H' + r;
        commit(a1, k, '');
        commit(a2, String(groups[k]), '');
        r++;
      });
    if (api.paintGridValues) api.paintGridValues();
    showPanel(
      'Pivot lite / crosstab',
      'Wrote ' +
        Object.keys(groups).length +
        ' group(s) at ' +
        outStart +
        (bounds ? ' from ' + bounds.key : '') +
        '. ≠ Excel Pivot cache / calculated fields.'
    );
    status('Crosstab written to sheet @ ' + outStart, false);
  }

  function driveSyncBanner() {
    let ban = document.getElementById('eraTablesDriveBanner');
    if (!ban) {
      ban = document.createElement('div');
      ban.id = 'eraTablesDriveBanner';
      ban.setAttribute(
        'style',
        'padding:.4rem .75rem;background:#e8f5e9;border-bottom:1px solid #c8e6c9;font-size:.85rem;'
      );
      const host = document.getElementById('teBanner') || document.body.firstChild;
      if (host && host.parentNode) host.parentNode.insertBefore(ban, host.nextSibling);
      else document.body.insertBefore(ban, document.body.firstChild);
    }
    const solo = document.body.classList.contains('era-solo');
    ban.innerHTML = solo
      ? '<strong>Solo FS</strong> — local .erat (≠ WPS multi-account cloud). Use File → Save.'
      : '<strong>ERA Drive ACL</strong> — Platform sync / versions (≠ WPS cloud). Share via File → Share.';
    if (A().openShare && !solo) {
      try {
        A().openShare();
      } catch (_) {}
    }
    status(solo ? 'Solo FS path (not WPS cloud)' : 'Drive ACL path opened', false);
  }

  function showPanel(title, body) {
    let el = document.getElementById('eraTablesNxPanel');
    if (!el) {
      el = document.createElement('aside');
      el.id = 'eraTablesNxPanel';
      el.setAttribute(
        'style',
        'position:fixed;right:12px;bottom:12px;max-width:320px;z-index:40;background:#fff;border:1px solid #ccc;border-radius:6px;padding:.75rem;box-shadow:0 4px 16px rgba(0,0,0,.12);font-size:.85rem;'
      );
      document.body.appendChild(el);
    }
    el.innerHTML =
      '<strong>' +
      title +
      '</strong><p style="margin:.4rem 0 0">' +
      body +
      '</p><button type="button" class="era-btn" style="margin-top:.5rem" id="eraNxPanelClose">Close</button>';
    const btn = document.getElementById('eraNxPanelClose');
    if (btn) btn.onclick = () => el.remove();
  }

  const handlers = {
    'formulas.namedFunction': defineNamedFunction,
    'formulas.filterScalar': seedFilterDemo,
    'formulas.arrayHonesty': seedFilterDemo,
    'data.pivotLite': writeCrosstabToSheet,
    'data.crosstab': writeCrosstabToSheet,
    'insert.crosstab': writeCrosstabToSheet,
    'collab.wpsCloud': driveSyncBanner,
  };

  document.addEventListener(
    'click',
    function (ev) {
      const btn = ev.target && ev.target.closest && ev.target.closest('[data-cmd]');
      if (!btn) return;
      const cmd = btn.getAttribute('data-cmd');
      const fn = handlers[cmd];
      if (!fn) return;
      ev.preventDefault();
      ev.stopPropagation();
      fn();
    },
    true
  );

  status(
    'Tables Wave NX–NC dual-target ready (named fn · FILTER seed · crosstab write · Drive banner)',
    false
  );
  window.EraTablesWaveNX = { handlers: handlers };
})();
