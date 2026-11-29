/* Waves TB–TF — Tables H2H ladder (none XL→lite|wall · lite→mid · mid→deep). Requires EraTablesAPI. */
(function () {
  'use strict';

  function A() {
    return window.EraTablesAPI || {};
  }

  const KEY = 'era_tables_wave_ladder';
  const state = {
    listObject: null,
    checkboxes: {},
    cfScales: [],
    crosstab: null,
    customFormats: {},
    midDeep: true,
    wallsBanner: true,
  };

  function load() {
    try {
      Object.assign(state, JSON.parse(localStorage.getItem(KEY) || '{}'));
    } catch (_) {}
  }
  function save() {
    try {
      localStorage.setItem(KEY, JSON.stringify(state));
    } catch (_) {}
  }

  function status(msg, err) {
    if (A().setAuthStatus) A().setAuthStatus(msg, !!err);
  }

  function honesty(title, message) {
    if (window.EraOfficeShell && EraOfficeShell.confirmAction) {
      void EraOfficeShell.confirmAction({ title: title, message: message });
    } else {
      status(title + ': ' + message, true);
    }
  }

  /* ── TB: XL/Epic lite + walls ── */
  function insertListObject() {
    const range = (A().currentSelectionRange && A().currentSelectionRange()) || 'A1:C10';
    state.listObject = { range: range, name: 'Table1' };
    save();
    status('ListObject lite on ' + range + ' (≠ Excel structured refs engine)', false);
  }

  function insertFormCheckbox() {
    const addr = A().getActiveAddr ? A().getActiveAddr() : 'A1';
    state.checkboxes[addr] = !(state.checkboxes[addr]);
    save();
    if (A().commitCell) A().commitCell(addr, state.checkboxes[addr] ? 'TRUE' : 'FALSE');
    status('Form checkbox lite @ ' + addr + ' (no ActiveX)', false);
  }

  function crosstabWizard() {
    const api = A();
    const range = window.prompt('Crosstab source range (lite ≠ Pivot cache)', 'A1:C20');
    if (!range) return;
    const rowField = window.prompt('Row field column letter', 'A') || 'A';
    const valField = window.prompt('Value field column letter', 'C') || 'C';
    const cells = (api.getSheetState && api.getSheetState().cells) || {};
    const groups = {};
    Object.keys(cells).forEach((addr) => {
      const p = api.parseAddr && api.parseAddr(addr);
      if (!p) return;
      const letter = api.colLetter ? api.colLetter(p.col) : String.fromCharCode(65 + p.col);
      if (letter !== rowField.toUpperCase()) return;
      const key = String((cells[addr] && cells[addr].value) || '').trim() || '(blank)';
      const valAddr = (api.makeAddr && api.makeAddr(api.parseAddr(valField + '1') ? api.parseAddr(valField + '1').col : 2, p.row)) || valField + p.row;
      const n = parseFloat((cells[valAddr] && cells[valAddr].value) || '0');
      groups[key] = (groups[key] || 0) + (isNaN(n) ? 0 : n);
    });
    state.crosstab = { range: range, groups: groups };
    save();
    let out = 'Crosstab lite (≠ Excel Pivot):\n';
    Object.keys(groups)
      .sort()
      .forEach((k) => {
        out += k + '\t' + groups[k] + '\n';
      });
    honesty('Crosstab wizard', out + '\nNot a PivotTable cache / calculated fields engine.');
  }

  function customNumberFormat() {
    const fmt = window.prompt('Custom number format lite (e.g. 0.00," AZN";#,##0)', '0.00');
    if (fmt == null) return;
    const addr = A().getActiveAddr ? A().getActiveAddr() : 'A1';
    state.customFormats[addr] = fmt;
    save();
    if (A().setNumberFormat) A().setNumberFormat(fmt);
    status('Custom format lite on ' + addr, false);
  }

  function cfColorScale() {
    const range = window.prompt('Color scale range', 'A1:A20');
    if (!range) return;
    state.cfScales.push({ range: range, kind: '3-color' });
    save();
    applyCfScales();
    status('CF color scale lite on ' + range + ' (≠ Excel CF engine)', false);
  }

  function applyCfScales() {
    const api = A();
    if (!api.getSheetState || !api.parseAddr || !api.makeAddr) return;
    const cells = api.getSheetState().cells || {};
    state.cfScales.forEach((rule) => {
      const parts = String(rule.range).toUpperCase().split(':');
      const a = api.parseAddr(parts[0]);
      const b = api.parseAddr(parts[1] || parts[0]);
      if (!a || !b) return;
      const vals = [];
      for (let r = Math.min(a.row, b.row); r <= Math.max(a.row, b.row); r++) {
        for (let c = Math.min(a.col, b.col); c <= Math.max(a.col, b.col); c++) {
          const addr = api.makeAddr(c, r);
          const n = parseFloat((cells[addr] && cells[addr].value) || '');
          if (!isNaN(n)) vals.push({ addr: addr, n: n });
        }
      }
      if (!vals.length) return;
      const min = Math.min.apply(
        null,
        vals.map((v) => v.n)
      );
      const max = Math.max.apply(
        null,
        vals.map((v) => v.n)
      );
      const span = max - min || 1;
      vals.forEach((v) => {
        const t = (v.n - min) / span;
        const td = document.querySelector('td[data-addr="' + v.addr + '"]');
        if (!td) return;
        const g = Math.round(80 + t * 140);
        const r = Math.round(220 - t * 140);
        td.style.background = 'rgb(' + r + ',' + g + ',120)';
      });
    });
  }

  function wall(feature) {
    honesty(
      'ERA wall — ' + feature + ' (closed / out of scope)',
      'Closed wall — not in the ERA Tables product contour (air-gap / sovereign).\n' +
        'Out of scope: VBA · Power Query · LAMBDA/LET · external workbook links · Solver · Add-ins/COM · legacy shared-workbook track changes.\n' +
        'Use contour formulas, Drive co-edit, or Solo local .erat instead.'
    );
  }

  function passwordEncryptHonesty() {
    honesty(
      'Password encrypt file',
      'Lite honesty: file encryption uses contour KMS/OS paths when provisioned — not Excel Crypto / CryptoPro twin.\n' +
        'Solo: OS file ACLs; Platform: Drive ACL. No password-in-.xlsx claim.'
    );
  }

  function iterativeHonesty() {
    honesty(
      'Iterative calculation',
      'Circular refs resolve to #CIRC! (detect). Iteration / convergence engine is not enabled — Wave TB honesty.'
    );
  }

  function arrayHonesty() {
    honesty(
      'FILTER / UNIQUE / SORT (Wave NX–NC)',
      'Deep honesty: FILTER/UNIQUE/SORT return the first / scalar value in era-tables-core — not Excel/Sheets dynamic-array spill.\n' +
        'Insert =FILTER(A1:A10,B1:B10) for first match. Full spill engine is out of scope.'
    );
  }

  function validationCustom() {
    const formula = window.prompt('Custom validation formula (lite)', '=A1>0');
    if (formula == null) return;
    const TA = window.EraTablesWaveTA && EraTablesWaveTA.state;
    if (TA && TA.validationRules) {
      TA.validationRules.push({ kind: 'formula', spec: formula, col: null });
    }
    status('Custom validation formula lite stored (client gate)', false);
  }

  function chartPrintFidelity() {
    status('Chart print: SVG included in print CSS (≠ DrawingML chart XML fidelity)', false);
    if (window.EraScenarioDepth) EraScenarioDepth.printDocument();
    else window.print();
  }

  /* ── TC–TF: mid/deep thickeners ── */
  function deepenAbout() {
    honesty(
      'ERA Tables depth (Waves TA–TF)',
      'Scenario depth ladder complete for non-wall rows (honest mid/deep).\n' +
        '• Formulas: curated gov set + XLOOKUP/CHOOSE/OFFSET/AND/OR — not 400+ Excel quirks\n' +
        '• Charts/CF/Pivot: SVG / highlight / crosstab lite — not Excel engines\n' +
        '• Co-edit: fan-out last-write lab — not OT/CRDT\n' +
        '• Closed walls (OOS): VBA · PQ · LAMBDA · Solver · Add-ins · external links · track-changes'
    );
  }

  function conflictDeep() {
    status(
      'Conflict honesty (deep): OpLog last-write; banner on concurrent edit — not Excel shared-workbook merge',
      false
    );
    const ban = document.getElementById('teBanner');
    if (ban) {
      ban.innerHTML =
        '<span>ERA Tables — collaborative sheets in your contour (not Excel). Co-edit: <strong>fan-out / last-write lab</strong> (not OT/CRDT). Waves TA–TF depth ladder applied; closed walls (OOS): VBA/PQ/LAMBDA.</span>';
    }
  }

  function recalcNoteDeep() {
    honesty(
      'Recalc engine',
      'Dependency-aware eval with circular #CIRC! detect (era-tables-core). Multi-pass cache — still ≠ Excel iterative quirks / dirty-graph parity.'
    );
  }

  const handlers = {
    'insert.listObject': insertListObject,
    'insert.formCheckbox': insertFormCheckbox,
    // insert.crosstab → wave_nx.js writeCrosstabToSheet (sheet write, not honesty dialog)
    'insert.xlookup': () => A().insertFormula && A().insertFormula('=XLOOKUP(A1,A1:A10,B1:B10,"")'),
    'insert.choose': () => A().insertFormula && A().insertFormula('=CHOOSE(1,"a","b")'),
    'insert.offset': () => A().insertFormula && A().insertFormula('=OFFSET(A1,1,0)'),
    'insert.and': () => A().insertFormula && A().insertFormula('=AND(A1>0,B1>0)'),
    'insert.or': () => A().insertFormula && A().insertFormula('=OR(A1>0,B1>0)'),
    'insert.abs': () => A().insertFormula && A().insertFormula('=ABS(A1)'),
    'insert.mod': () => A().insertFormula && A().insertFormula('=MOD(A1,2)'),
    'format.customNumber': customNumberFormat,
    'format.cfScale': cfColorScale,
    'data.validationCustom': validationCustom,
    'data.wallSolver': () => wall('Solver / optimization'),
    'data.wallPQ': () => wall('Power Query / Get & Transform'),
    'charts.printFidelity': chartPrintFidelity,
    'review.passwordEncrypt': passwordEncryptHonesty,
    'review.wallTrackChanges': () => wall('Track changes (legacy shared workbook)'),
    'formulas.wallLambda': () => wall('LAMBDA / LET'),
    'formulas.wallExternal': () => wall('External workbook links'),
    'formulas.iterativeHonesty': iterativeHonesty,
    'formulas.recalcNote': recalcNoteDeep,
    'engine.wallVba': () => wall('VBA / macros / XLSM'),
    'engine.wallAddins': () => wall('Add-ins / COM / Office.js'),
    'help.depthLadder': deepenAbout,
    'collab.conflictDeep': conflictDeep,
    // NX–NC extras owned by wave_nx.js (named fn · FILTER seed · crosstab write · Drive banner)
  };

  function wire() {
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
        fn(btn);
      },
      true
    );
  }

  function init() {
    load();
    wire();
    if (A().addPaintHook) A().addPaintHook(applyCfScales);
    conflictDeep();
  }

  window.EraTablesWaveLadder = { handlers: handlers, init: init, state: state };
  init();
})();
