/* Wave TA — Tables H2H lite UI (TA1–TA4 + chrome). Requires window.EraTablesAPI from app.js. */
(function () {
  'use strict';

  function api() {
    return window.EraTablesAPI || {};
  }

  function A() {
    return api();
  }

  const state = {
    pageSetup: { margin: '12mm', orientation: 'portrait', fit: '100' },
    printTitlesRows: '',
    printHeader: '',
    printFooter: '',
    showFormulas: false,
    splitOn: false,
    gridlinesHidden: false,
    cfRules: [],
    validationRules: [],
    fnAutocomplete: false,
    imageOverlay: null,
  };

  const FN_TEMPLATES = {
    'insert.isblank': '=ISBLANK(A1)',
    'insert.counta': '=COUNTA(A1:A10)',
    'insert.ifs': '=IFS(A1>0,"pos",A1<0,"neg",TRUE,"zero")',
    'insert.iferror': '=IFERROR(A1/B1,0)',
    'insert.left': '=LEFT(A1,3)',
    'insert.concat': '=CONCAT(A1," ",B1)',
    'insert.upper': '=UPPER(A1)',
    'insert.today': '=TODAY()',
    'insert.year': '=YEAR(A1)',
    'insert.power': '=POWER(A1,2)',
    'insert.vlookup': '=VLOOKUP(A1,A1:B10,2,FALSE)',
    'insert.index': '=INDEX(A1:B10,1,1)',
    'insert.match': '=MATCH(A1,A1:A10,0)',
    'insert.sumifs': '=SUMIFS(C1:C10,A1:A10,"x")',
    'insert.countifs': '=COUNTIFS(A1:A10,">0")',
    'insert.median': '=MEDIAN(A1:A10)',
    'insert.pmt': '=PMT(0.05/12,36,10000)',
    'insert.sumproduct': '=SUMPRODUCT(A1:A3,B1:B3)',
    'insert.ifna': '=IFNA(A1,"N/A")',
    'insert.networkdays': '=NETWORKDAYS(A1,B1)',
  };

  const CELL_STYLE_PRESETS = {
    Title: { bold: true, align: 'center', font_size: 14 },
    Input: { align: 'left', wrap: false },
    Good: { bold: false, align: 'left' },
    Bad: { bold: false, align: 'left' },
    Neutral: { bold: false, align: 'left' },
  };

  const STYLE_COLORS = { Good: '#e6f4ea', Bad: '#fce8e6', Neutral: '#f1f3f4', Title: '#e8f0fe', Input: '#fff' };

  function ensurePrintStyleTag() {
    let el = document.getElementById('eraTaPrintCss');
    if (!el) {
      el = document.createElement('style');
      el.id = 'eraTaPrintCss';
      document.head.appendChild(el);
    }
    return el;
  }

  function applyPrintCss() {
    const ps = state.pageSetup;
    const rows = state.printTitlesRows;
    const hdr = state.printHeader.replace(/"/g, '\\"');
    const ftr = state.printFooter.replace(/"/g, '\\"');
    const orient = ps.orientation === 'landscape' ? 'landscape' : 'portrait';
    ensurePrintStyleTag().textContent =
      '@media print {' +
      '@page { margin: ' +
      ps.margin +
      '; size: ' +
      orient +
      '; }' +
      'body::before { content: "' +
      hdr +
      '"; display: block; text-align: center; font-size: 10pt; margin-bottom: 4mm; }' +
      'body::after { content: "' +
      ftr +
      '"; display: block; text-align: center; font-size: 9pt; margin-top: 4mm; }' +
      '#gridWrap { zoom: ' +
      (parseInt(ps.fit, 10) || 100) +
      '% !important; overflow: visible !important; }' +
      (rows
        ? 'table.sheet tr[data-row="' +
          rows.split('-')[0] +
          '"], table.sheet tr[data-row="' +
          rows +
          '"] { display: table-row !important; }'
        : '') +
      '}';
  }

  function applyCfToGrid() {
    const grid = document.getElementById('grid');
    if (!grid) return;
    grid.querySelectorAll('td[data-addr]').forEach((td) => {
      td.classList.remove('era-cf-highlight');
      td.style.backgroundColor = '';
    });
    if (!state.cfRules.length) return;
    state.cfRules.forEach((rule) => {
      const thr = parseFloat(rule.threshold);
      if (isNaN(thr)) return;
      grid.querySelectorAll('td[data-addr]').forEach((td) => {
        const addr = td.dataset.addr;
        const n = parseFloat(A().displayFor(addr));
        let hit = false;
        if (rule.op === '>') hit = n > thr;
        else if (rule.op === '<') hit = n < thr;
        else if (rule.op === '=') hit = n === thr;
        else if (rule.op === '>=') hit = n >= thr;
        else if (rule.op === '<=') hit = n <= thr;
        if (hit) {
          td.classList.add('era-cf-highlight');
          td.style.backgroundColor = rule.color || '#fff3cd';
        }
      });
    });
  }

  function paintFormulasMode(on) {
    const grid = document.getElementById('grid');
    if (!grid) return;
    document.body.classList.toggle('era-show-formulas', on);
    grid.querySelectorAll('td[data-addr]').forEach((td) => {
      const addr = td.dataset.addr;
      const f = A().formulaFor(addr);
      if (on && f) td.textContent = f;
      else if (!on) A().paintGridValues && A().paintGridValues();
    });
  }

  function toggleSplitPanes() {
    const wrap = document.getElementById('gridWrap');
    const pane = wrap && wrap.closest('.era-sheet-pane');
    if (!wrap || !pane) return;
    state.splitOn = !state.splitOn;
    if (!state.splitOn) {
      const extra = document.getElementById('eraSplitPaneB');
      if (extra) extra.remove();
      wrap.style.height = '';
      wrap.style.flex = '';
      document.body.classList.remove('era-split-on');
      A().setAuthStatus('Split panes off', false);
      return;
    }
    document.body.classList.add('era-split-on');
    wrap.style.flex = '1 1 45%';
    wrap.style.height = '45%';
    let b = document.getElementById('eraSplitPaneB');
    if (!b) {
      b = document.createElement('div');
      b.id = 'eraSplitPaneB';
      b.className = 'era-split-pane-b';
      b.innerHTML =
        '<div class="era-split-label">Split view (lite — same grid scroll linked)</div>' +
        '<div id="gridWrapMirror" tabindex="0"></div>';
      pane.insertBefore(b, wrap.nextSibling);
      const mirror = b.querySelector('#gridWrapMirror');
      wrap.addEventListener('scroll', () => {
        if (mirror) {
          mirror.scrollTop = wrap.scrollTop;
          mirror.scrollLeft = wrap.scrollLeft;
        }
      });
    }
    A().setAuthStatus('Split panes on (lite dual scroll)', false);
  }

  function fillSeriesDown() {
    const range = A().currentSelectionRange();
    if (!range) {
      A().setAuthStatus('Select a range first', true);
      return;
    }
    const startAddr = A().makeAddr(range.c1, range.r1);
    const startCell = A().cellOf(startAddr);
    const startVal = startCell.formula || startCell.value || A().displayFor(startAddr);
    const startNum = parseFloat(startVal);
    const isDate = /^\d{4}-\d{2}-\d{2}/.test(String(startVal));
    for (let r = range.r1 + 1; r <= range.r2; r++) {
      for (let c = range.c1; c <= range.c2; c++) {
        const rowDelta = r - range.r1;
        let next = startVal;
        if (!isNaN(startNum)) next = String(startNum + rowDelta);
        else if (isDate) {
          const d = new Date(startVal);
          if (!isNaN(d.getTime())) {
            d.setDate(d.getDate() + rowDelta);
            next = d.toISOString().slice(0, 10);
          }
        }
        A().commitCell(A().makeAddr(c, r), next);
      }
    }
    A().setAuthStatus('Fill series applied (lite)', false);
  }

  function removeDuplicatesActive() {
    const range = A().currentSelectionRange();
    const col = range ? range.c1 : (A().parseAddr(A().getActiveAddr()) || { col: 0 }).col;
    const seen = new Set();
    const cells = (A().getSheetState().cells || {});
    const addrs = Object.keys(cells)
      .filter((a) => {
        const p = A().parseAddr(a);
        return p && p.col === col;
      })
      .sort((a, b) => {
        const pa = A().parseAddr(a);
        const pb = A().parseAddr(b);
        return pa.row - pb.row;
      });
    addrs.forEach((addr) => {
      const key = (A().displayFor(addr) || '').toLowerCase();
      if (seen.has(key)) A().commitCell(addr, '');
      else seen.add(key);
    });
    A().setAuthStatus('Remove duplicates (column ' + A().colLetter(col) + ', lite)', false);
  }

  function textToColumns() {
    void (async () => {
      const delim = await EraOfficeShell.promptText({
        title: 'Text to columns',
        label: 'Delimiter',
        value: ',',
      });
      if (delim == null) return;
      const addr = A().getActiveAddr();
      const raw = A().displayFor(addr) || A().cellOf(addr).value || '';
      const parts = String(raw).split(delim);
      const p = A().parseAddr(addr);
      if (!p) return;
      parts.forEach((part, i) => {
        A().commitCell(A().makeAddr(p.col + i, p.row), part.trim());
      });
      A().setAuthStatus('Split into ' + parts.length + ' columns (lite)', false);
    })();
  }

  function insertImageOverlay() {
    const inp = document.createElement('input');
    inp.type = 'file';
    inp.accept = 'image/*';
    inp.onchange = () => {
      const f = inp.files && inp.files[0];
      if (!f) return;
      const reader = new FileReader();
      reader.onload = () => {
        const host = document.getElementById('chartHost') || document.querySelector('.era-sheet-pane');
        if (!host) return;
        let box = document.getElementById('eraImageOverlay');
        if (!box) {
          box = document.createElement('div');
          box.id = 'eraImageOverlay';
          box.style.cssText = 'position:relative;margin:.35rem 0;max-width:100%';
          host.insertBefore(box, host.firstChild);
        }
        box.innerHTML =
          '<img alt="Inserted" src="' +
          reader.result +
          '" style="max-width:320px;max-height:200px;border:1px solid var(--era-line)"/>' +
          '<p class="era-hint">Image overlay (data-URL lite — not DrawingML)</p>';
        state.imageOverlay = reader.result;
        A().setAuthStatus('Image inserted (overlay lite)', false);
      };
      reader.readAsDataURL(f);
    };
    inp.click();
  }

  function drawComboChart() {
    void (async () => {
      const def = A().selectionLabel() || 'A1:A5';
      const range = await EraOfficeShell.promptText({
        title: 'Combo chart',
        label: 'Data range',
        value: def.includes(':') ? def : 'A1:A5',
      });
      if (range == null || !String(range).trim()) return;
      const collected = A().collectRangeValues(range);
      if (!collected || !collected.vals.length) {
        A().setAuthStatus('No numeric values in range', true);
        return;
      }
      const host = document.getElementById('chartHost');
      if (!host) return;
      const vals = collected.vals;
      const padL = 36;
      const padB = 22;
      const padT = 12;
      const w = 360;
      const h = 160;
      const plotW = w - padL - 12;
      const plotH = h - padT - padB;
      const max = Math.max(1, ...vals);
      const min = Math.min(0, ...vals);
      const span = max - min || 1;
      const n = vals.length;
      let series = '';
      const barW = Math.max(4, Math.floor(plotW / Math.max(1, n)) - 2);
      vals.forEach((v, i) => {
        const bh = Math.round(((v - min) / span) * plotH);
        const x = padL + i * (barW + 2) + 1;
        const y = padT + plotH - bh;
        series +=
          '<rect x="' + x + '" y="' + y + '" width="' + barW + '" height="' + Math.max(1, bh) + '" fill="#9ec5e8" opacity="0.85"/>';
      });
      const pts = vals
        .map((v, i) => {
          const x = padL + (n <= 1 ? plotW / 2 : (i * plotW) / (n - 1));
          const y = padT + plotH - ((v - min) / span) * plotH;
          return x.toFixed(1) + ',' + y.toFixed(1);
        })
        .join(' ');
      series += '<polyline fill="none" stroke="#c45" stroke-width="2" points="' + pts + '"/>';
      host.innerHTML =
        '<div class="era-chart-card"><div class="era-chart-card-head"><strong>Combo · ' +
        range.toUpperCase() +
        '</strong><button type="button" class="era-btn era-chart-clear">Clear</button></div>' +
        '<svg width="' +
        w +
        '" height="' +
        h +
        '" class="era-chart-svg">' +
        series +
        '</svg><p class="era-hint">Combo bar+line (SVG stub — not Excel chart engine)</p></div>';
      const clearBtn = host.querySelector('.era-chart-clear');
      if (clearBtn) clearBtn.onclick = () => {
        host.innerHTML = '';
        A().sendSheetOp({ type: 'set_charts', charts: [] });
      };
      A().sendSheetOp({
        type: 'set_charts',
        charts: [{ chart_type: 'combo', range: range.toUpperCase(), title: 'Combo' }],
      });
      A().setAuthStatus('Combo chart saved on tab (lite)', false);
    })();
  }

  function multiSortLite() {
    void (async () => {
      const key1 = await EraOfficeShell.promptText({
        title: 'Multi-sort (lite)',
        label: 'Primary column (e.g. A)',
        value: 'A',
      });
      if (key1 == null || !String(key1).trim()) return;
      const key2 = await EraOfficeShell.promptText({
        title: 'Multi-sort (lite)',
        label: 'Secondary column (optional)',
        value: '',
      });
      const api = A();
      const p1 = api.parseAddr(String(key1).trim().toUpperCase() + '1');
      if (!p1) {
        api.setAuthStatus('Bad primary column', true);
        return;
      }
      const p2 =
        key2 && String(key2).trim()
          ? api.parseAddr(String(key2).trim().toUpperCase() + '1')
          : null;
      const st = api.getSheetState();
      const cells = st.cells || {};
      const addrs = Object.keys(cells);
      let minR = Infinity;
      let maxR = 0;
      let maxC = 0;
      addrs.forEach((a) => {
        const p = api.parseAddr(a);
        if (!p) return;
        minR = Math.min(minR, p.row);
        maxR = Math.max(maxR, p.row);
        maxC = Math.max(maxC, p.col);
      });
      if (!isFinite(minR) || maxR < minR) {
        api.setAuthStatus('No data to sort', true);
        return;
      }
      function cellKey(row, col) {
        const addr = api.makeAddr(col, row);
        const c = cells[addr] || {};
        return String(c.value != null ? c.value : '');
      }
      function cmpVal(a, b) {
        const na = parseFloat(a);
        const nb = parseFloat(b);
        if (!isNaN(na) && !isNaN(nb)) return na - nb;
        return a.localeCompare(b, undefined, { sensitivity: 'base' });
      }
      const rows = [];
      for (let r = minR; r <= maxR; r++) {
        const rowCells = {};
        for (let c = 0; c <= maxC; c++) {
          const addr = api.makeAddr(c, r);
          if (cells[addr]) rowCells[c] = Object.assign({}, cells[addr]);
        }
        rows.push({ r, rowCells, k1: cellKey(r, p1.col), k2: p2 ? cellKey(r, p2.col) : '' });
      }
      rows.sort((a, b) => {
        const c = cmpVal(a.k1, b.k1);
        if (c !== 0) return c;
        if (p2) return cmpVal(a.k2, b.k2);
        return 0;
      });
      rows.forEach((row, i) => {
        const dest = minR + i;
        for (let c = 0; c <= maxC; c++) {
          const addr = api.makeAddr(c, dest);
          const src = row.rowCells[c];
          if (src) {
            const raw = src.formula || (src.value != null ? String(src.value) : '');
            api.commitCell(addr, raw);
          } else if (cells[addr]) {
            api.commitCell(addr, '');
          }
        }
      });
      api.setAuthStatus(
        'Multi-sort lite by ' +
          String(key1).toUpperCase() +
          (p2 ? ' then ' + String(key2).toUpperCase() : '') +
          ' (client reorder; not engine multi-key)',
        false
      );
    })();
  }

  function editChartMeta() {
    void (async () => {
      const host = document.getElementById('chartHost');
      if (!host || !host.querySelector('.era-chart-card')) {
        A().setAuthStatus('No chart on sheet tab', true);
        return;
      }
      const title = await EraOfficeShell.promptText({ title: 'Chart title', label: 'Title', value: '' });
      if (title == null) return;
      const range = await EraOfficeShell.promptText({ title: 'Chart range', label: 'Range', value: 'A1:A5' });
      if (range == null) return;
      const strong = host.querySelector('.era-chart-card-head strong');
      if (strong && title.trim()) strong.textContent = title.trim() + ' · ' + range.toUpperCase();
      A().sendSheetOp({
        type: 'set_charts',
        charts: [{ chart_type: 'bar', range: range.toUpperCase(), title: title.trim() || '' }],
      });
      A().setAuthStatus('Chart metadata updated (lite)', false);
    })();
  }

  function namedRangeDefine() {
    void (async () => {
      const name = await EraOfficeShell.promptText({ title: 'Named range', label: 'Name', value: 'MyRange' });
      if (name == null || !String(name).trim()) return;
      const ref =
        (await EraOfficeShell.promptText({
          title: 'Named range',
          label: 'Refers to',
          value: A().selectionLabel() || 'A1:B2',
        })) || '';
      if (!ref.trim()) return;
      const nr = A().getNamedRanges();
      nr[String(name).trim()] = ref.trim().toUpperCase();
      A().setNamedRanges(nr);
      A().setAuthStatus('Named range ' + name + ' → ' + ref, false);
    })();
  }

  function setupFnAutocomplete() {
    const bar = document.getElementById('formulaInput');
    if (!bar) return;
    let list = document.getElementById('eraFnList');
    if (!list) {
      list = document.createElement('datalist');
      list.id = 'eraFnList';
      const fns = [
        'SUM', 'AVERAGE', 'IF', 'IFS', 'VLOOKUP', 'INDEX', 'MATCH', 'COUNTA', 'SUMIFS', 'COUNTIFS',
        'ISBLANK', 'IFERROR', 'IFNA', 'TODAY', 'NETWORKDAYS', 'MEDIAN', 'PMT', 'SUMPRODUCT', 'POWER',
      ];
      fns.forEach((fn) => {
        const opt = document.createElement('option');
        opt.value = '=' + fn + '()';
        list.appendChild(opt);
      });
      document.body.appendChild(list);
    }
    bar.setAttribute('list', 'eraFnList');
    state.fnAutocomplete = true;
    A().setAuthStatus('Formula autocomplete enabled (fn list lite)', false);
  }

  function showBanner(id, text, cls) {
    let b = document.getElementById(id);
    if (!b) {
      b = document.createElement('p');
      b.id = id;
      b.className = cls || 'era-banner-warn';
      b.setAttribute('role', 'note');
      const main = document.querySelector('main.era-main');
      const te = document.getElementById('teBanner');
      if (main) main.insertBefore(b, te ? te.nextSibling : main.firstChild);
    }
    b.textContent = text;
    b.hidden = false;
  }

  const handlers = {
    'file.pageSetup': () => {
      void (async () => {
        const margin = await EraOfficeShell.promptText({
          title: 'Page setup',
          label: 'Margins (CSS, e.g. 12mm)',
          value: state.pageSetup.margin,
        });
        if (margin == null) return;
        const orient = await EraOfficeShell.chooseOption({
          title: 'Orientation',
          message: 'Print orientation',
          options: [
            { value: 'portrait', label: 'Portrait' },
            { value: 'landscape', label: 'Landscape' },
          ],
          value: state.pageSetup.orientation,
        });
        if (orient == null) return;
        const fit = await EraOfficeShell.promptText({
          title: 'Fit to page',
          label: 'Zoom % for print',
          value: state.pageSetup.fit,
        });
        if (fit == null) return;
        state.pageSetup = { margin: margin || '12mm', orientation: orient, fit: fit || '100' };
        applyPrintCss();
        A().setAuthStatus('Page setup saved (print CSS — not Excel pageSetup XML)', false);
      })();
    },
    'file.printTitles': () => {
      void (async () => {
        const rows = await EraOfficeShell.promptText({
          title: 'Print titles',
          label: 'Repeat row(s) e.g. 1 or 1-2',
          value: state.printTitlesRows || '1',
        });
        if (rows == null) return;
        state.printTitlesRows = String(rows).trim();
        applyPrintCss();
        A().setAuthStatus('Print titles row ' + state.printTitlesRows + ' (print CSS repeat lite)', false);
      })();
    },
    'file.printHeader': () => {
      void (async () => {
        const hdr = await EraOfficeShell.promptText({
          title: 'Header',
          label: 'Header text',
          value: state.printHeader,
        });
        if (hdr == null) return;
        const ftr = await EraOfficeShell.promptText({
          title: 'Footer',
          label: 'Footer text (use "Page" for page hint)',
          value: state.printFooter || 'Page',
        });
        if (ftr == null) return;
        state.printHeader = hdr;
        state.printFooter = ftr;
        applyPrintCss();
        A().setAuthStatus('Print header/footer set (CSS @media print)', false);
      })();
    },
    'file.print': () => {
      applyPrintCss();
      if (window.EraScenarioDepth && EraScenarioDepth.printDocument) EraScenarioDepth.printDocument();
      else window.print();
    },
    'edit.fillSeries': fillSeriesDown,
    'view.showFormulas': () => {
      state.showFormulas = !state.showFormulas;
      paintFormulasMode(state.showFormulas);
      A().setAuthStatus(state.showFormulas ? 'Showing formulas' : 'Showing values', false);
    },
    'view.split': toggleSplitPanes,
    'view.zoom': () => {
      const z = document.getElementById('zoomSelect');
      if (z) z.focus();
    },
    'view.gridlines': () => {
      state.gridlinesHidden = !state.gridlinesHidden;
      document.body.classList.toggle('era-hide-gridlines', state.gridlinesHidden);
      A().setAuthStatus(state.gridlinesHidden ? 'Gridlines hidden' : 'Gridlines shown', false);
    },
    'edit.goTo': () => {
      void (async () => {
        const addr = await EraOfficeShell.promptText({
          title: 'Go to',
          label: 'Cell or range',
          value: A().getActiveAddr() || 'A1',
        });
        if (addr == null) return;
        A().goToAddr(addr);
      })();
    },
    'edit.pasteFormulas': () => A().pasteFormulas && A().pasteFormulas(),
    'edit.pasteFormats': () => A().pasteFormats && A().pasteFormats(),
    'edit.replace': () => A().replaceCellDeep && A().replaceCellDeep(false),
    'insert.hyperlink': () => {
      const btn = document.getElementById('linkCellBtn');
      if (btn) btn.click();
    },
    'insert.symbol': () => {
      void (async () => {
        const sym = await EraOfficeShell.chooseOption({
          title: 'Insert symbol',
          message: 'Pick a symbol',
          options: ['©', '®', '™', '€', '£', '¥', '°', '±', '×', '÷', '→', '•'].map((s) => ({
            value: s,
            label: s,
          })),
          value: '©',
        });
        if (sym == null) return;
        const cur = A().displayFor(A().getActiveAddr()) || '';
        A().commitCell(A().getActiveAddr(), cur + sym);
      })();
    },
    'insert.image': insertImageOverlay,
    'insert.comboChart': drawComboChart,
    'insert.namedRange': namedRangeDefine,
    'insert.fnAutocomplete': setupFnAutocomplete,
    'format.cfHighlight': () => {
      void (async () => {
        const op = await EraOfficeShell.chooseOption({
          title: 'Conditional highlight',
          message: 'Value is…',
          options: [
            { value: '>', label: 'Greater than' },
            { value: '<', label: 'Less than' },
            { value: '=', label: 'Equal to' },
          ],
          value: '>',
        });
        if (op == null) return;
        const thr = await EraOfficeShell.promptText({ title: 'Threshold', label: 'Number', value: '0' });
        if (thr == null) return;
        state.cfRules.push({ op, threshold: thr, color: '#fff3cd' });
        applyCfToGrid();
        A().setAuthStatus('CF highlight rule added (lite — not Excel CF engine)', false);
      })();
    },
    'format.cellStyles': () => {
      void (async () => {
        const pick = await EraOfficeShell.chooseOption({
          title: 'Cell styles',
          message: 'Preset style',
          options: Object.keys(CELL_STYLE_PRESETS).map((k) => ({ value: k, label: k })),
          value: 'Title',
        });
        if (pick == null) return;
        const preset = CELL_STYLE_PRESETS[pick];
        if (preset) A().setCellStylePatch(preset);
        const td = document.querySelector('td[data-addr="' + A().getActiveAddr() + '"]');
        if (td && STYLE_COLORS[pick]) td.style.backgroundColor = STYLE_COLORS[pick];
        A().setAuthStatus('Style ' + pick + ' applied (preset lite)', false);
      })();
    },
    'format.dateLocale': () => {
      void (async () => {
        const loc = await EraOfficeShell.chooseOption({
          title: 'Date locale format',
          message: 'Display format hint',
          options: [
            { value: 'iso', label: 'ISO (yyyy-mm-dd)' },
            { value: 'ru', label: 'RU (dd.mm.yyyy)' },
            { value: 'az', label: 'AZ (dd/mm/yyyy)' },
          ],
          value: 'iso',
        });
        if (loc == null) return;
        A().setNumberFormat('date');
        A().setAuthStatus('Date format locale: ' + loc + ' (display lite via date format)', false);
      })();
    },
    'format.painter': () => {
      const btn = document.getElementById('formatPainterBtn');
      if (btn) btn.click();
    },
    'data.validation': () => {
      void (async () => {
        const kind = await EraOfficeShell.chooseOption({
          title: 'Data validation',
          message: 'Validation type (client gate on commit)',
          options: [
            { value: 'list', label: 'List (comma-separated)' },
            { value: 'number', label: 'Number only' },
          ],
          value: 'list',
        });
        if (kind == null) return;
        const spec = await EraOfficeShell.promptText({
          title: 'Validation rule',
          label: kind === 'list' ? 'Allowed values' : 'Min,max optional',
          value: kind === 'list' ? 'Yes,No' : '',
        });
        if (spec == null) return;
        state.validationRules.push({ kind, spec, col: (A().parseAddr(A().getActiveAddr()) || { col: 0 }).col });
        showBanner(
          'eraValBanner',
          'Data validation active (lite client gate — not Excel DV engine). Rules: ' + state.validationRules.length
        );
        A().setAuthStatus('Validation rule saved for column', false);
      })();
    },
    'data.removeDuplicates': removeDuplicatesActive,
    'data.textToColumns': textToColumns,
    'data.multiSort': multiSortLite,
    'data.protectStructure': () => {
      const next = !A().getStructureProtected();
      A().setStructureProtected(next);
      A().sendSheetOp({ type: 'protect_structure', protected: next });
      A().setAuthStatus(
        next ? 'Workbook structure protected (no add sheet lite)' : 'Structure protection off',
        false
      );
    },
    'charts.edit': editChartMeta,
    'formulas.dependencyNote': () => {
      showBanner(
        'eraDepBanner',
        'Formula dependency graph: one-pass / dirty lite. Circular references → #CIRC! (detect only — no iterate).',
        'era-hint'
      );
      A().setAuthStatus('Dependency note shown', false);
    },
    'review.threadedComments': () => {
      if (window.EraOfficeShell && EraOfficeShell.setCommentsOpen) EraOfficeShell.setCommentsOpen(true);
      showBanner(
        'eraThreadBanner',
        'Threaded comments: cell notes + local reply thread in localStorage (lite — not Excel threads).',
        'era-hint'
      );
      try {
        const key = 'era_tables_threads_' + (A().getSheetId() || 'local');
        const raw = localStorage.getItem(key);
        const threads = raw ? JSON.parse(raw) : {};
        const addr = A().getActiveAddr();
        if (addr) {
          threads[addr] = threads[addr] || [];
          threads[addr].push({ at: Date.now(), text: 'Reply stub (lite)' });
          localStorage.setItem(key, JSON.stringify(threads));
        }
      } catch (_) {}
      A().setAuthStatus('Comments rail — threaded reply stored locally', false);
    },
    'review.auditAuthors': () => {
      void EraOfficeShell.confirmAction({
        title: 'Audit / authors',
        message:
          'Version history and author audit: sheet versions via Drive; live presence shows peers.\n' +
          'Full audit trail ≠ Excel (OpLog last-write lab honesty).',
        okLabel: 'OK',
        cancelLabel: 'Close',
      });
    },
    'collab.conflictHonesty': () => {
      showBanner(
        'eraCollabBanner',
        'Co-edit: fan-out / last-write-wins lab sync — not OT/CRDT. Conflicts may silently overwrite.',
        'era-banner-warn'
      );
      A().setAuthStatus('Conflict honesty banner shown', false);
    },
  };

  Object.keys(FN_TEMPLATES).forEach((cmd) => {
    handlers[cmd] = () => A().insertFormula(FN_TEMPLATES[cmd]);
  });

  function wireMenubarDelegation() {
    const bar = document.getElementById('menubar');
    if (!bar || bar._eraTaWired) return;
    bar._eraTaWired = true;
    bar.addEventListener(
      'click',
      (ev) => {
        const btn = ev.target.closest('[data-cmd]');
        if (!btn || btn.classList.contains('era-submenu-btn')) return;
        const cmd = btn.getAttribute('data-cmd');
        const fn = handlers[cmd];
        if (typeof fn !== 'function') return;
        ev.preventDefault();
        ev.stopPropagation();
        fn(btn);
      },
      true
    );
  }

  function hookValidation() {
    const API = A();
    if (!API.commitCell || API._taValHooked) return;
    API._taValHooked = true;
    const orig = API.commitCell;
    API.commitCell = function (addr, raw) {
      const text = String(raw || '').trim();
      const p = API.parseAddr(addr);
      if (p && state.validationRules.length) {
        for (let i = 0; i < state.validationRules.length; i++) {
          const rule = state.validationRules[i];
          if (rule.col != null && rule.col !== p.col) continue;
          if (rule.kind === 'list') {
            const allowed = String(rule.spec)
              .split(',')
              .map((s) => s.trim().toLowerCase())
              .filter(Boolean);
            if (text && allowed.length && !allowed.includes(text.toLowerCase())) {
              API.setAuthStatus('Validation: value must be one of ' + rule.spec, true);
              return;
            }
          } else if (rule.kind === 'number' && text && isNaN(parseFloat(text))) {
            API.setAuthStatus('Validation: number required', true);
            return;
          }
        }
      }
      return orig(addr, raw);
    };
  }

  function init() {
    ensurePrintStyleTag();
    wireMenubarDelegation();
    hookValidation();
    if (A().addPaintHook) {
      A().addPaintHook(applyCfToGrid);
    }
    document.addEventListener('keydown', (ev) => {
      if (!(ev.ctrlKey || ev.metaKey) || ev.key.toLowerCase() !== 'c') return;
      if (ev.target && ev.target.closest && ev.target.closest('input, textarea, [contenteditable="true"]')) return;
      if (A().storeClipFromSelection) A().storeClipFromSelection();
    });
  }

  window.EraTablesWaveTA = { handlers: handlers, init: init, state: state };
  init();
})();
