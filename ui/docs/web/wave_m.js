/* Wave M — Docs mid→deep (XL/Epic): DM-01…20 — deepens Wave K handlers (honest deep) */
(function () {
  const handlers = window.docsMenuHandlers;
  if (!handlers) return;

  const CITES_KEY = 'era_docs_citations';
  const MASTER_KEY = 'era_docs_master_links';
  const VIEW_KEY = 'era_docs_view_mode';
  const THEME_MODEL_KEY = 'era_docs_theme_model';

  const THEME_STYLES = {
    default: {
      normal: { font: 'system-ui, sans-serif', color: '' },
      h1: { font: 'system-ui, sans-serif', color: '#1565c0' },
      h2: { font: 'system-ui, sans-serif', color: '#1976d2' },
      h3: { font: 'system-ui, sans-serif', color: '#1e88e5' },
    },
    classic: {
      normal: { font: 'Georgia, "Times New Roman", serif', color: '#222' },
      h1: { font: 'Georgia, serif', color: '#3e2723' },
      h2: { font: 'Georgia, serif', color: '#5d4037' },
      h3: { font: 'Georgia, serif', color: '#6d4c41' },
    },
    modern: {
      normal: { font: '"Segoe UI", system-ui, sans-serif', color: '#212121' },
      h1: { font: '"Segoe UI", sans-serif', color: '#0d47a1' },
      h2: { font: '"Segoe UI", sans-serif', color: '#1565c0' },
      h3: { font: '"Segoe UI", sans-serif', color: '#1976d2' },
    },
    gov: {
      normal: { font: '"Times New Roman", Times, serif', color: '#000' },
      h1: { font: '"Times New Roman", Times, serif', color: '#000' },
      h2: { font: '"Times New Roman", Times, serif', color: '#000' },
      h3: { font: '"Times New Roman", Times, serif', color: '#222' },
    },
  };

  const MATH_PALETTE = ['α', 'β', 'γ', 'Δ', 'π', 'Σ', '∫', '√', '∞', '≈', '≠', '≤', '≥', '±', '×', '÷', '²', '³'];

  const prevSplit = handlers['view.split'];
  const prevDigital = handlers['file.digitalSign'];
  const prevModes = handlers['view.modes'];
  const prevChart = handlers['insert.chart'];
  const prevXref = handlers['insert.crossRef'];
  const prevCaption = handlers['insert.caption'];
  const prevCite = handlers['insert.citation'];
  const prevThemes = handlers['format.themes'];
  const prevList = handlers['format.listDesigner'];
  const prevCombine = handlers['tools.combine'];
  const prevMaster = handlers['file.masterDocs'];
  const prevMath = handlers['insert.math'];
  const prevShape = handlers['insert.shape'];
  const prevField = handlers['insert.field'];
  const prevCC = handlers['insert.contentControl'];
  const prevOle = handlers['insert.ole'];
  const prevGrammar = handlers['tools.grammar'];
  const prevMacros = handlers['tools.macros'];
  const prevProps = handlers['file.properties'];
  const prevHtml = handlers['file.html'];

  function uid() {
    return crypto.randomUUID ? crypto.randomUUID() : 'm-' + Date.now() + '-' + Math.random().toString(16).slice(2);
  }
  function locked() {
    return typeof isBodyLocked === 'function' && isBodyLocked();
  }
  function plainBlocks() {
    return (docState.blocks || [])
      .map((b) => (b.inlines || []).map((i) => i.text || '').join(''))
      .join('\n');
  }
  function blockText(b) {
    return (b.inlines || []).map((i) => i.text || '').join('');
  }
  async function simpleHash(text) {
    try {
      if (window.crypto && crypto.subtle) {
        const buf = await crypto.subtle.digest('SHA-256', new TextEncoder().encode(text));
        return Array.from(new Uint8Array(buf))
          .map((b) => b.toString(16).padStart(2, '0'))
          .join('')
          .slice(0, 16);
      }
    } catch (_) {}
    let h = 0;
    for (let i = 0; i < text.length; i++) h = (h * 31 + text.charCodeAt(i)) >>> 0;
    return ('00000000' + h.toString(16)).slice(-8);
  }
  function loadCites() {
    try {
      return JSON.parse(localStorage.getItem(CITES_KEY) || '[]');
    } catch (_) {
      return [];
    }
  }
  function saveCites(arr) {
    try {
      localStorage.setItem(CITES_KEY, JSON.stringify(arr));
    } catch (_) {}
  }

  // --- DM-01 Seal deep ---
  function updateSealChrome() {
    const seal = docState.meta && docState.meta.seal;
    let badge = document.getElementById('eraSealBadge');
    if (!seal) {
      if (badge) badge.remove();
      return;
    }
    if (!badge) {
      badge = document.createElement('span');
      badge.id = 'eraSealBadge';
      badge.className = 'era-seal-badge';
      const bar = document.querySelector('.era-statusbar') || document.querySelector('.era-toolbar') || document.body;
      bar.appendChild(badge);
    }
    badge.textContent = '🔏 Sealed ' + (seal.hash || '').slice(0, 8) + '…';
    badge.title = 'Deep soft seal @ ' + (seal.at || '') + ' — not CryptoPro';
  }

  async function digitalSignatureDeep() {
    if (document.body.classList.contains('era-solo') || window.__ERA_SOLO__) {
      setAuthStatus('Digital signature deep: Solo local seal — CryptoPro wall', false);
    }
    const pick = await EraOfficeShell.chooseOption({
      title: 'Digital signature (deep)',
      message: 'Soft seal — not CryptoPro / not legal e-sign',
      options: [
        { value: 'seal', label: 'Seal document (hash)' },
        { value: 'verify', label: 'Re-verify seal' },
        { value: 'clear', label: 'Clear seal' },
      ],
      value: 'seal',
    });
    if (pick == null) return;
    docState.meta = docState.meta || {};
    if (pick === 'clear') {
      delete docState.meta.seal;
      if (typeof scheduleAutosave === 'function') scheduleAutosave();
      updateSealChrome();
      return setAuthStatus('Seal cleared', false);
    }
    if (pick === 'verify') {
      const seal = docState.meta.seal;
      if (!seal || !seal.hash) return setAuthStatus('No seal to verify', true);
      const now = await simpleHash(plainBlocks() + '|' + (docName || '') + '|' + (seal.payload || ''));
      const ok = seal.content_hash && now === seal.content_hash;
      updateSealChrome();
      return setAuthStatus(
        ok ? 'Seal OK deep (' + seal.hash.slice(0, 8) + '…)' : 'Seal MISMATCH — content changed (≠ CryptoPro)',
        !ok
      );
    }
    const payload = String(Date.now());
    const content_hash = await simpleHash(plainBlocks() + '|' + (docName || '') + '|' + payload);
    const hash = await simpleHash(content_hash + '|' + payload);
    docState.meta.seal = {
      hash: hash,
      content_hash: content_hash,
      payload: payload,
      at: new Date().toISOString(),
      deep: true,
    };
    if (typeof scheduleAutosave === 'function') scheduleAutosave();
    updateSealChrome();
    setAuthStatus('Sealed deep (hash ' + hash + ') — Properties/HTML meta; ≠ CryptoPro', false);
  }

  handlers['file.properties'] = async function () {
    if (typeof prevProps === 'function') await prevProps();
    const seal = docState.meta && docState.meta.seal;
    if (seal) {
      setAuthStatus(
        'Seal deep: ' + (seal.hash || '').slice(0, 12) + '… @ ' + (seal.at || '') + ' (≠ CryptoPro)',
        false
      );
    }
    updateSealChrome();
  };

  if (typeof prevHtml === 'function') {
    handlers['file.html'] = function () {
      docState.meta = docState.meta || {};
      if (docState.meta.seal) {
        docState.meta.custom = docState.meta.custom || [];
        const has = docState.meta.custom.some((c) => c.name === 'era-seal');
        if (!has) docState.meta.custom.push({ name: 'era-seal', value: (docState.meta.seal.hash || '').slice(0, 16) });
      }
      return prevHtml();
    };
  }

  // --- DM-02 View modes deep ---
  function syncOutlineNav() {
    const list = document.getElementById('navPaneList');
    if (!list) return;
    list.innerHTML = '';
    (docState.blocks || []).forEach((b) => {
      const keep =
        b.block_type === 'heading' ||
        b.style_name === 'title' ||
        (b.style_name && /^h[1-6]$/i.test(b.style_name));
      if (!keep) return;
      const level =
        b.heading_level ||
        (b.style_name === 'title' ? 1 : parseInt((b.style_name || 'h1').replace(/\D/g, ''), 10) || 1);
      const li = document.createElement('li');
      li.style.paddingLeft = (level - 1) * 0.75 + 'rem';
      li.textContent = blockText(b) || '(empty)';
      li.onclick = () => {
        const el = document.querySelector('.doc-block[data-block-id="' + b.id + '"]');
        if (el) {
          el.scrollIntoView({ block: 'center' });
          el.classList.add('find-highlight');
          setTimeout(() => el.classList.remove('find-highlight'), 1000);
        }
      };
      list.appendChild(li);
    });
  }

  function applyViewModeDeep(mode) {
    try {
      localStorage.setItem(VIEW_KEY, mode);
    } catch (_) {}
    document.body.classList.remove('era-mode-read', 'era-mode-outline', 'era-mode-print');
    document.body.classList.add('era-mode-' + (mode === 'print' ? 'print' : mode));
    document.body.classList.toggle('era-mode-deep', true);
    const blocks = document.getElementById('blocks');
    if (mode === 'outline' && blocks) {
      blocks.classList.add('era-outline-mode');
      (docState.blocks || []).forEach((b) => {
        const el = blocks.querySelector('.doc-block[data-block-id="' + b.id + '"]');
        if (!el) return;
        const keep =
          b.block_type === 'heading' ||
          b.style_name === 'title' ||
          (b.style_name && /^h[1-6]$/i.test(b.style_name));
        el.style.display = keep ? '' : 'none';
      });
      let pane = document.getElementById('navPane');
      if (!pane || pane.hidden) {
        if (typeof handlers['view.navPane'] === 'function') handlers['view.navPane']();
      }
      syncOutlineNav();
      setAuthStatus('Outline deep — headings + Navigation live sync (≠ Word Outline)', false);
    } else if (blocks) {
      blocks.classList.remove('era-outline-mode');
      document.querySelectorAll('.doc-block').forEach((el) => {
        el.style.display = '';
      });
      if (mode === 'read') setAuthStatus('Read mode deep (persist + chrome)', false);
      else setAuthStatus('Print layout deep (persist)', false);
    }
  }

  async function chooseViewModeDeep() {
    let cur = 'print';
    try {
      cur = localStorage.getItem(VIEW_KEY) || 'print';
    } catch (_) {}
    const pick = await EraOfficeShell.chooseOption({
      title: 'View modes (deep)',
      message: 'Persisted; Outline↔nav — not full Word suite',
      options: [
        { value: 'print', label: 'Print layout' },
        { value: 'read', label: 'Read mode' },
        { value: 'outline', label: 'Outline (headings + nav)' },
      ],
      value: cur,
    });
    if (pick == null) return;
    applyViewModeDeep(pick);
  }

  // --- DM-03 Split deep: sync + refresh on edit ---
  let splitSyncBound = false;
  function bindSplitScrollSync() {
    if (splitSyncBound) return;
    const src = document.getElementById('blocks');
    const body = document.getElementById('eraSplitBody');
    if (!src || !body) return;
    let lock = false;
    src.addEventListener('scroll', () => {
      if (lock || !document.body.classList.contains('era-split-on')) return;
      lock = true;
      const max = src.scrollHeight - src.clientHeight || 1;
      body.scrollTop = (src.scrollTop / max) * (body.scrollHeight - body.clientHeight || 1);
      lock = false;
    });
    body.addEventListener('scroll', () => {
      if (lock || !document.body.classList.contains('era-split-on')) return;
      lock = true;
      const max = body.scrollHeight - body.clientHeight || 1;
      src.scrollTop = (body.scrollTop / max) * (src.scrollHeight - src.clientHeight || 1);
      lock = false;
    });
    splitSyncBound = true;
  }
  function refreshSplitClone() {
    const body = document.getElementById('eraSplitBody');
    const src = document.getElementById('blocks');
    if (!body || !src || !document.body.classList.contains('era-split-on')) return;
    body.innerHTML = src.innerHTML;
    body.querySelectorAll('[contenteditable]').forEach((el) => el.setAttribute('contenteditable', 'false'));
  }
  function enhanceSplitDeep() {
    if (typeof prevSplit === 'function') prevSplit();
    const body = document.getElementById('eraSplitBody');
    if (body) {
      body.style.pointerEvents = 'auto';
      body.style.overflow = 'auto';
      body.style.maxHeight = '70vh';
    }
    const blocks = document.getElementById('blocks');
    if (blocks) {
      blocks.style.overflow = 'auto';
      blocks.style.maxHeight = blocks.style.maxHeight || '70vh';
    }
    if (document.body.classList.contains('era-split-on')) {
      bindSplitScrollSync();
      refreshSplitClone();
      setAuthStatus('Split deep — scroll sync + refresh on edit (≠ multi-window)', false);
    }
  }

  // --- DM-05 Chart deep multi-series ---
  function renderChartBarsDeep() {
    document.querySelectorAll('.doc-block.era-chart-ph, .doc-block').forEach((el) => {
      const id = el.dataset.blockId;
      const block = (docState.blocks || []).find((b) => b.id === id);
      if (!block || block.style_name !== 'chart_placeholder') return;
      el.classList.add('era-chart-ph');
      let chart = el.querySelector('.era-chart-bars');
      if (chart) chart.remove();
      chart = document.createElement('div');
      chart.className = 'era-chart-bars';
      const cells = block.table_cells || [];
      if (!cells.length) return;
      const header = cells[0] || [];
      const seriesCount = Math.max(1, header.length - 1);
      const rows = cells.slice(1).filter((r) => r && r.length >= 2);
      let max = 1;
      rows.forEach((r) => {
        for (let s = 1; s <= seriesCount; s++) {
          const v = parseFloat(r[s]) || 0;
          if (v > max) max = v;
        }
      });
      const colors = ['#1565c0', '#2e7d32', '#ef6c00', '#6a1b9a'];
      rows.forEach((r) => {
        const label = String(r[0] || '');
        const row = document.createElement('div');
        row.className = 'era-chart-bar-row era-chart-multi';
        const lab = document.createElement('span');
        lab.className = 'era-chart-bar-label';
        lab.textContent = label;
        row.appendChild(lab);
        const group = document.createElement('div');
        group.className = 'era-chart-series-group';
        for (let s = 1; s <= seriesCount; s++) {
          const v = parseFloat(r[s]) || 0;
          const track = document.createElement('div');
          track.className = 'era-chart-bar-track';
          const fill = document.createElement('div');
          fill.className = 'era-chart-bar-fill';
          fill.style.width = Math.round((v / max) * 100) + '%';
          fill.style.background = colors[(s - 1) % colors.length];
          fill.title = (header[s] || 'S' + s) + ': ' + v;
          track.appendChild(fill);
          group.appendChild(track);
        }
        row.appendChild(group);
        chart.appendChild(row);
      });
      const edit = document.createElement('button');
      edit.type = 'button';
      edit.className = 'era-btn';
      edit.textContent = 'Edit chart data';
      edit.onclick = async (ev) => {
        ev.stopPropagation();
        const raw = await EraOfficeShell.promptText({
          title: 'Chart data (deep)',
          label: 'TSV rows (Category\\tV1\\tV2…)',
          value: cells.map((r) => r.join('\t')).join('\n'),
        });
        if (raw == null) return;
        block.table_cells = String(raw)
          .split(/\n/)
          .map((line) => line.split(/\t/))
          .filter((r) => r.length);
        if (typeof renderBlocks === 'function') renderBlocks();
        if (typeof scheduleAutosave === 'function') scheduleAutosave();
        setAuthStatus('Chart deep data updated (≠ chart engine)', false);
      };
      chart.appendChild(edit);
      el.appendChild(chart);
    });
  }

  function insertChartDeep() {
    if (locked()) return setAuthStatus('Document is protected / restricted', true);
    if (typeof insertBlockAfter !== 'function') return;
    insertBlockAfter({
      id: uid(),
      block_type: 'table',
      style_name: 'chart_placeholder',
      table_cells: [
        ['Category', 'Series A', 'Series B'],
        ['A', '10', '5'],
        ['B', '20', '12'],
        ['C', '15', '18'],
      ],
      inlines: [{ text: 'Chart data', bold: false, italic: false, underline: false }],
    });
    if (typeof renderBlocks === 'function') renderBlocks();
    setAuthStatus('Chart deep: multi-series CSS bars (≠ chart engine)', false);
  }

  // --- DM-06 Cross-ref deep ---
  function refreshXrefLabels() {
    let n = 0;
    (docState.blocks || []).forEach((b) => {
      if (b.style_name !== 'cross_ref' || !b.xref_target) return;
      const t = (docState.blocks || []).find(
        (x) => x.id === b.xref_target || x.bookmark_name === b.xref_target
      );
      if (!t || !b.inlines || !b.inlines[0]) return;
      const label = t.bookmark_name || blockText(t).slice(0, 60) || 'ref';
      b.inlines[0].text = 'See «' + label + '»';
      n++;
    });
    return n;
  }
  function bindCrossRefClicks() {
    document.querySelectorAll('.doc-block').forEach((el) => {
      const id = el.dataset.blockId;
      const block = (docState.blocks || []).find((b) => b.id === id);
      if (!block || block.style_name !== 'cross_ref') return;
      el.classList.add('era-cross-ref');
      el.style.cursor = 'pointer';
      el.onclick = (ev) => {
        const span = (block.inlines || [])[0];
        const url = (span && span.link_url) || '';
        const key = url.replace(/^#bm:/, '') || block.xref_target;
        if (!key) return;
        const target = (docState.blocks || []).find(
          (b) => b.id === key || b.bookmark_name === key
        );
        if (!target) return setAuthStatus('Cross-ref target not found', true);
        const tel = document.querySelector('.doc-block[data-block-id="' + target.id + '"]');
        if (tel) {
          tel.scrollIntoView({ block: 'center' });
          tel.classList.add('find-highlight');
          setTimeout(() => tel.classList.remove('find-highlight'), 1200);
        }
        ev.preventDefault();
      };
    });
  }
  async function insertCrossRefDeep() {
    if (locked()) return setAuthStatus('Document is protected / restricted', true);
    const targets = (docState.blocks || []).filter(
      (b) =>
        b.block_type === 'bookmark' ||
        b.block_type === 'heading' ||
        b.style_name === 'title' ||
        (b.style_name && /^h[1-6]$/i.test(b.style_name))
    );
    if (!targets.length) return setAuthStatus('Add a bookmark or heading first', true);
    const pick = await EraOfficeShell.chooseOption({
      title: 'Cross-reference (deep)',
      message: 'Click jump + auto label refresh — ≠ full REF fields',
      options: targets.map((b, i) => ({
        value: String(i),
        label: (b.bookmark_name || '') || blockText(b).slice(0, 40) || b.id.slice(0, 8),
      })),
      value: '0',
    });
    if (pick == null) return;
    const t = targets[parseInt(pick, 10)];
    const label = t.bookmark_name || blockText(t).slice(0, 60) || 'ref';
    insertBlockAfter({
      id: uid(),
      block_type: 'paragraph',
      style_name: 'cross_ref',
      xref_target: t.bookmark_name || t.id,
      inlines: [
        {
          text: 'See «' + label + '»',
          bold: false,
          italic: false,
          underline: true,
          link_url: '#bm:' + (t.bookmark_name || t.id),
        },
      ],
    });
    if (typeof renderBlocks === 'function') renderBlocks();
    setAuthStatus('Cross-reference deep — click to jump', false);
  }

  // --- DM-07 Caption / Index / Bib deep ---
  function renumberCaptions() {
    const counts = {};
    (docState.blocks || []).forEach((b) => {
      if (b.style_name !== 'caption' || !b.inlines || !b.inlines[0]) return;
      const m = String(b.inlines[0].text || '').match(/^(Figure|Table|Equation)\s+(\d+)/);
      if (!m) return;
      const kind = m[1];
      counts[kind] = (counts[kind] || 0) + 1;
      const rest = String(b.inlines[0].text).replace(/^(Figure|Table|Equation)\s+\d+\.\s*/, '');
      b.inlines[0].text = kind + ' ' + counts[kind] + '. ' + rest;
    });
  }
  function insertBibFromSources() {
    const cites = loadCites();
    if (!cites.length) return setAuthStatus('No Sources — add citations first', true);
    // remove old bib
    docState.blocks = (docState.blocks || []).filter((b) => b.style_name !== 'bibliography');
    insertBlockAfter({
      id: uid(),
      block_type: 'heading',
      heading_level: 1,
      style_name: 'h1',
      inlines: [{ text: 'Bibliography', bold: true, italic: false, underline: false }],
    });
    cites.forEach((c) => {
      insertBlockAfter({
        id: uid(),
        block_type: 'paragraph',
        style_name: 'bibliography',
        inlines: [
          {
            text: '[' + c.key + '] ' + (c.title || ''),
            bold: false,
            italic: false,
            underline: false,
          },
        ],
      });
    });
    setAuthStatus('Bibliography deep from Sources (' + cites.length + ') — ≠ CSL engine', false);
  }
  async function insertCaptionDeep() {
    if (locked()) return setAuthStatus('Document is protected / restricted', true);
    const kind = await EraOfficeShell.chooseOption({
      title: 'Caption / Index / Bib (deep)',
      message: 'Index = TOC reuse stub; Bib from Sources — ≠ engines',
      options: [
        { value: 'Figure', label: 'Figure' },
        { value: 'Table', label: 'Table' },
        { value: 'Equation', label: 'Equation' },
        { value: 'renumber', label: 'Refresh caption numbers' },
        { value: 'index', label: 'Index stub (TOC reuse)' },
        { value: 'bib', label: 'Bibliography from Sources' },
      ],
      value: 'Figure',
    });
    if (kind == null) return;
    if (kind === 'renumber') {
      renumberCaptions();
      if (typeof renderBlocks === 'function') renderBlocks();
      return setAuthStatus('Caption numbers refreshed (deep)', false);
    }
    if (kind === 'bib') return insertBibFromSources();
    if (kind === 'index') {
      if (typeof handlers['insert.toc'] === 'function') {
        setAuthStatus('Index deep: reusing TOC stub (≠ Index engine)', false);
        return handlers['insert.toc']();
      }
      return setAuthStatus('Index: use Insert → TOC (honesty — no Index engine)', true);
    }
    const n =
      (docState.blocks || []).filter(
        (b) =>
          b.style_name === 'caption' &&
          (b.inlines || [])[0] &&
          (b.inlines[0].text || '').indexOf(kind) === 0
      ).length + 1;
    const text = await EraOfficeShell.promptText({
      title: 'Caption text',
      label: kind + ' ' + n,
      value: '',
    });
    if (text == null) return;
    insertBlockAfter({
      id: uid(),
      block_type: 'paragraph',
      style_name: 'caption',
      align: 'center',
      inlines: [
        {
          text: kind + ' ' + n + '. ' + String(text).trim(),
          bold: false,
          italic: true,
          underline: false,
        },
      ],
    });
    renumberCaptions();
    if (typeof renderBlocks === 'function') renderBlocks();
    setAuthStatus('Caption deep inserted + renumbered', false);
  }

  // --- DM-08 Citation panel CRUD + bib ---
  function ensureCitePanel() {
    let pane = document.getElementById('eraCitePane');
    if (!pane) {
      pane = document.createElement('aside');
      pane.id = 'eraCitePane';
      pane.className = 'era-cite-pane';
      pane.innerHTML =
        '<h4>Sources</h4><ul id="eraCiteList"></ul>' +
        '<button type="button" class="era-btn" id="eraCiteBib">Refresh Bibliography</button>' +
        '<p class="era-hint">Not CSL</p>';
      (document.querySelector('.era-main') || document.body).appendChild(pane);
      document.getElementById('eraCiteBib').onclick = () => insertBibFromSources();
    }
    return pane;
  }
  function refreshCitePanel() {
    const pane = ensureCitePanel();
    pane.hidden = false;
    const list = document.getElementById('eraCiteList');
    if (!list) return;
    list.innerHTML = '';
    loadCites().forEach((c, i) => {
      const li = document.createElement('li');
      li.innerHTML =
        '<span class="era-cite-label"></span> <button type="button" class="era-btn era-cite-del">×</button>';
      li.querySelector('.era-cite-label').textContent = '[' + (c.key || i + 1) + '] ' + (c.title || '');
      li.querySelector('.era-cite-label').onclick = () => insertCitationAtCaret(c);
      li.querySelector('.era-cite-del').onclick = (ev) => {
        ev.stopPropagation();
        const arr = loadCites();
        arr.splice(i, 1);
        saveCites(arr);
        refreshCitePanel();
      };
      list.appendChild(li);
    });
  }
  function insertCitationAtCaret(c) {
    if (locked()) return setAuthStatus('Document is protected / restricted', true);
    const sel = typeof selectedBlock === 'function' ? selectedBlock() : null;
    const token = '(' + c.key + ')';
    if (sel && sel.block) {
      if (typeof pushUndo === 'function') pushUndo();
      const text = blockText(sel.block);
      let off = text.length;
      if (typeof selectionOffsetsInBlock === 'function') {
        const offs = selectionOffsetsInBlock(sel.el);
        if (offs && offs.start != null) off = offs.start;
      }
      const first = (sel.block.inlines && sel.block.inlines[0]) || {
        text: '',
        bold: false,
        italic: false,
        underline: false,
      };
      sel.block.inlines = [Object.assign({}, first, { text: text.slice(0, off) + token + text.slice(off) })];
      if (typeof renderBlocks === 'function') renderBlocks();
      if (typeof scheduleAutosave === 'function') scheduleAutosave();
      return setAuthStatus('Citation deep at caret: ' + token, false);
    }
    insertBlockAfter({
      id: uid(),
      block_type: 'paragraph',
      style_name: 'citation',
      inlines: [{ text: token, bold: false, italic: false, underline: false }],
    });
    setAuthStatus('Citation deep inserted', false);
  }
  async function manageCitationsDeep() {
    if (locked()) return setAuthStatus('Document is protected / restricted', true);
    refreshCitePanel();
    const cites = loadCites();
    const pick = await EraOfficeShell.chooseOption({
      title: 'Citation / Sources (deep)',
      message: 'Panel CRUD + bib refresh — ≠ CSL',
      options: cites
        .map((c, i) => ({ value: 'i' + i, label: 'Insert [' + (c.key || i + 1) + ']' }))
        .concat([
          { value: 'add', label: 'Add source…' },
          { value: 'panel', label: 'Show Sources panel' },
          { value: 'bib', label: 'Refresh Bibliography' },
        ]),
      value: cites.length ? 'panel' : 'add',
    });
    if (pick == null) return;
    if (pick === 'panel') return refreshCitePanel();
    if (pick === 'bib') return insertBibFromSources();
    if (pick === 'add') {
      const key = await EraOfficeShell.promptText({
        title: 'Source key',
        label: 'Short key',
        value: '',
      });
      if (key == null || !String(key).trim()) return;
      const title = await EraOfficeShell.promptText({ title: 'Title', label: 'Work title', value: '' });
      if (title == null) return;
      cites.push({ key: String(key).trim(), title: String(title).trim() });
      saveCites(cites);
      refreshCitePanel();
      return setAuthStatus('Source added (deep)', false);
    }
    if (pick.indexOf('i') === 0) {
      const c = cites[parseInt(pick.slice(1), 10)];
      if (c) insertCitationAtCaret(c);
    }
  }

  // --- DM-10 Themes deep live preview ---
  function applyThemeToModel(pick) {
    const map = THEME_STYLES[pick] || THEME_STYLES.default;
    if (!Array.isArray(docState.styles)) docState.styles = [];
    ['normal', 'h1', 'h2', 'h3'].forEach((name) => {
      const def = map[name];
      let st = docState.styles.find((s) => (s.name || s.style_name) === name);
      if (!st) {
        st = { name: name, font_family: def.font, color: def.color };
        docState.styles.push(st);
      } else {
        st.font_family = def.font;
        st.color = def.color;
      }
    });
    (docState.blocks || []).forEach((b) => {
      const sn = (b.style_name || '').toLowerCase();
      let key = null;
      if (!sn || sn === 'normal' || sn === 'body') key = 'normal';
      if (sn === 'h1' || sn === 'title' || (b.block_type === 'heading' && (b.heading_level || 1) === 1))
        key = 'h1';
      if (sn === 'h2' || (b.block_type === 'heading' && b.heading_level === 2)) key = 'h2';
      if (sn === 'h3' || (b.block_type === 'heading' && b.heading_level === 3)) key = 'h3';
      if (!key) return;
      const def = map[key];
      b.font_family = def.font;
      b.color = def.color;
    });
    try {
      localStorage.setItem(THEME_MODEL_KEY, pick);
      localStorage.setItem('era_docs_theme', pick);
    } catch (_) {}
  }
  async function applyThemeDeep() {
    const pick = await EraOfficeShell.chooseOption({
      title: 'Style gallery / themes (deep)',
      message: 'Live apply Normal/H1–H3 — ≠ Office theme XML',
      options: [
        { value: 'default', label: 'ERA Default' },
        { value: 'classic', label: 'Classic serif' },
        { value: 'modern', label: 'Modern sans' },
        { value: 'gov', label: 'Formal / gov' },
      ],
      value: 'default',
    });
    if (pick == null) return;
    document.body.classList.remove('era-theme-default', 'era-theme-classic', 'era-theme-modern', 'era-theme-gov');
    document.body.classList.add('era-theme-' + pick);
    applyThemeToModel(pick);
    if (typeof renderBlocks === 'function') renderBlocks();
    if (typeof scheduleAutosave === 'function') scheduleAutosave();
    setAuthStatus('Theme deep: ' + pick + ' → styles (≠ theme XML)', false);
  }

  // --- DM-11 List designer deep + restart ---
  async function listDesignerDeep() {
    if (locked()) return setAuthStatus('Document is protected / restricted', true);
    const sel = typeof selectedBlock === 'function' ? selectedBlock() : null;
    if (!sel || !sel.block) return setAuthStatus('Select a list item', true);
    const level = await EraOfficeShell.chooseOption({
      title: 'Multilevel list (deep)',
      message: 'Preview + consecutive apply + restart — ≠ abstractNum',
      options: [
        { value: '0', label: 'Level 1' },
        { value: '1', label: 'Level 2' },
        { value: '2', label: 'Level 3' },
      ],
      value: String(sel.block.list_level || 0),
    });
    if (level == null) return;
    const marker = await EraOfficeShell.chooseOption({
      title: 'Marker',
      message: 'Preview: L' + level,
      options: [
        { value: 'disc', label: 'Disc' },
        { value: 'circle', label: 'Circle' },
        { value: 'square', label: 'Square' },
        { value: 'decimal', label: '1. 2. 3.' },
        { value: 'lower_alpha', label: 'a. b. c.' },
        { value: 'lower_roman', label: 'i. ii. iii.' },
      ],
      value: sel.block.list_marker || 'disc',
    });
    if (marker == null) return;
    const scope = await EraOfficeShell.chooseOption({
      title: 'Apply',
      message: 'Scope',
      options: [
        { value: 'one', label: 'This item' },
        { value: 'run', label: 'Consecutive list' },
        { value: 'restart', label: 'Consecutive + restart numbering' },
      ],
      value: 'run',
    });
    if (scope == null) return;
    if (typeof pushUndo === 'function') pushUndo();
    const idx = (docState.blocks || []).findIndex((b) => b.id === sel.block.id);
    const targets = [];
    if (scope === 'one' || idx < 0) targets.push(sel.block);
    else {
      for (let i = idx; i < docState.blocks.length; i++) {
        const b = docState.blocks[i];
        if (i !== idx && b.block_type !== 'list_item') break;
        targets.push(b);
      }
    }
    const listType =
      marker === 'decimal' || marker === 'lower_alpha' || marker === 'lower_roman' ? 'ordered' : 'bullet';
    targets.forEach((b, i) => {
      b.block_type = 'list_item';
      b.list_type = listType;
      b.list_level = parseInt(level, 10) || 0;
      b.list_marker = marker;
      if (scope === 'restart' && i === 0) b.list_restart = true;
      else delete b.list_restart;
    });
    if (typeof renderBlocks === 'function') renderBlocks();
    if (typeof scheduleAutosave === 'function') scheduleAutosave();
    setAuthStatus('List designer deep: ' + targets.length + ' · L' + level + ' · ' + marker, false);
  }

  // --- DM-12 Combine deep ---
  async function combineRevisionsDeep() {
    const revs = (docState.revisions || []).slice();
    if (!revs.length) {
      if (typeof handlers['tools.compare'] === 'function') {
        setAuthStatus('No revisions — opening Compare (combine deep path)', false);
        return handlers['tools.compare']();
      }
      return setAuthStatus('No revisions to combine', true);
    }
    const pick = await EraOfficeShell.chooseOption({
      title: 'Combine revisions (deep)',
      message: 'Hunk accept/reject — ≠ Word Combine Documents',
      options: revs
        .slice(0, 12)
        .map((r, i) => ({
          value: String(i),
          label:
            (r.rejected ? '✕ ' : '· ') +
            (r.summary || r.type || 'hunk') +
            ' ' +
            String(r.text || r.block_id || '').slice(0, 28),
        }))
        .concat([
          { value: 'all', label: 'Accept all' },
          { value: 'clear', label: 'Clear all' },
        ]),
      value: '0',
    });
    if (pick == null) return;
    if (pick === 'all' || pick === 'clear') {
      docState.revisions = [];
      if (typeof renderBlocks === 'function') renderBlocks();
      if (typeof scheduleAutosave === 'function') scheduleAutosave();
      return setAuthStatus('Combine deep: ' + (pick === 'all' ? 'accepted' : 'cleared') + ' all', false);
    }
    const i = parseInt(pick, 10);
    const action = await EraOfficeShell.chooseOption({
      title: 'Hunk',
      message: 'Action',
      options: [
        { value: 'accept', label: 'Accept' },
        { value: 'reject', label: 'Reject' },
      ],
      value: 'accept',
    });
    if (action == null) return;
    if (action === 'reject' && docState.revisions[i]) docState.revisions[i].rejected = true;
    else if (action === 'accept') docState.revisions.splice(i, 1);
    if (typeof renderBlocks === 'function') renderBlocks();
    if (typeof scheduleAutosave === 'function') scheduleAutosave();
    setAuthStatus('Combine deep: hunk ' + action, false);
  }

  // --- DM-13 Master deep ---
  async function masterDocumentsDeep() {
    let links = [];
    try {
      links = JSON.parse(localStorage.getItem(MASTER_KEY) || '[]');
    } catch (_) {}
    const pick = await EraOfficeShell.chooseOption({
      title: 'Master documents (deep)',
      message: 'Link list + stubs — ≠ include engine',
      options: links
        .map((l, i) => ({ value: 'o' + i, label: 'Jump: ' + l }))
        .concat([
          { value: 'add', label: 'Add subdoc…' },
          { value: 'insert_all', label: 'Insert all stubs' },
          { value: 'clear', label: 'Clear list' },
        ]),
      value: 'add',
    });
    if (pick == null) return;
    if (pick === 'clear') {
      localStorage.setItem(MASTER_KEY, '[]');
      return setAuthStatus('Master link list cleared', false);
    }
    if (pick === 'insert_all') {
      if (!links.length) return setAuthStatus('No links', true);
      links.forEach((name) => {
        insertBlockAfter({
          id: uid(),
          block_type: 'paragraph',
          style_name: 'master_link',
          inlines: [{ text: '[Subdoc] ' + name, bold: false, italic: true, underline: false }],
        });
      });
      return setAuthStatus('Inserted ' + links.length + ' stubs (≠ include engine)', false);
    }
    if (pick === 'add') {
      const name = await EraOfficeShell.promptText({
        title: 'Subdocument',
        label: 'Path or title',
        value: 'chapter-1.erad',
      });
      if (name == null || !String(name).trim()) return;
      links.push(String(name).trim());
      localStorage.setItem(MASTER_KEY, JSON.stringify(links));
      insertBlockAfter({
        id: uid(),
        block_type: 'paragraph',
        style_name: 'master_link',
        inlines: [
          { text: '[Subdoc] ' + String(name).trim(), bold: false, italic: true, underline: false },
        ],
      });
      return setAuthStatus('Subdoc link recorded (deep stub)', false);
    }
    if (pick.indexOf('o') === 0) {
      const name = links[parseInt(pick.slice(1), 10)];
      const el = Array.from(document.querySelectorAll('.doc-block')).find(
        (node) => (node.textContent || '').indexOf(name) >= 0
      );
      if (el) {
        el.scrollIntoView({ block: 'center' });
        el.classList.add('find-highlight');
        setTimeout(() => el.classList.remove('find-highlight'), 1000);
      }
      setAuthStatus('Master deep: focused «' + name + '» — open manually (≠ include)', false);
    }
  }

  // --- DM-14 Math palette ---
  async function insertMathDeep() {
    if (locked()) return setAuthStatus('Document is protected / restricted', true);
    const mode = await EraOfficeShell.chooseOption({
      title: 'Equation / Math (deep)',
      message: 'Unicode palette / $$ wrap — ≠ OMML/MathML',
      options: [
        { value: 'type', label: 'Type expression…' },
        { value: 'palette', label: 'Insert from palette…' },
      ],
      value: 'type',
    });
    if (mode == null) return;
    let expr = '';
    if (mode === 'palette') {
      const sym = await EraOfficeShell.chooseOption({
        title: 'Math palette',
        message: 'Pick symbol (append more via Type)',
        options: MATH_PALETTE.map((s) => ({ value: s, label: s })),
        value: MATH_PALETTE[0],
      });
      if (sym == null) return;
      expr = sym;
      const more = await EraOfficeShell.promptText({
        title: 'Expression',
        label: 'Continue (optional)',
        value: expr,
      });
      if (more == null) return;
      expr = String(more).trim();
    } else {
      expr = await EraOfficeShell.promptText({
        title: 'Equation',
        label: 'Unicode / LaTeX-ish',
        value: 'E = mc²',
      });
      if (expr == null || !String(expr).trim()) return;
      expr = String(expr).trim();
    }
    const wrap = await EraOfficeShell.chooseOption({
      title: 'Style',
      message: 'Display',
      options: [
        { value: 'italic', label: 'Italic' },
        { value: 'mono', label: 'Monospace' },
        { value: 'dollars', label: 'Wrap $$…$$' },
      ],
      value: 'italic',
    });
    if (wrap == null) return;
    let text = expr;
    if (wrap === 'dollars' && text.indexOf('$$') < 0) text = '$$' + text + '$$';
    insertBlockAfter({
      id: uid(),
      block_type: 'paragraph',
      style_name: 'math',
      align: 'center',
      font_family: wrap === 'mono' ? 'Consolas, monospace' : undefined,
      inlines: [{ text: text, bold: false, italic: wrap !== 'mono', underline: false }],
    });
    if (typeof renderBlocks === 'function') renderBlocks();
    setAuthStatus('Math deep stub — ≠ OMML/MathML engine', false);
  }

  // --- DM-15 Shapes resize handle ---
  function bindShapeResize() {
    document.querySelectorAll('.doc-block').forEach((el) => {
      const id = el.dataset.blockId;
      const block = (docState.blocks || []).find((b) => b.id === id);
      if (!block || !block.style_name || block.style_name.indexOf('shape_') !== 0) return;
      el.classList.add('era-shape');
      if (block.box_width_pct) el.style.width = block.box_width_pct + '%';
      if (el.querySelector('.era-shape-handle')) return;
      const h = document.createElement('span');
      h.className = 'era-shape-handle';
      h.title = 'Drag to resize width %';
      h.textContent = '⟷';
      el.style.position = 'relative';
      el.appendChild(h);
      let startX = 0;
      let startW = block.box_width_pct || 40;
      h.onmousedown = (ev) => {
        ev.preventDefault();
        startX = ev.clientX;
        startW = block.box_width_pct || 40;
        const move = (e) => {
          const dx = e.clientX - startX;
          const next = Math.max(15, Math.min(100, startW + Math.round(dx / 4)));
          block.box_width_pct = next;
          el.style.width = next + '%';
        };
        const up = () => {
          document.removeEventListener('mousemove', move);
          document.removeEventListener('mouseup', up);
          if (typeof scheduleAutosave === 'function') scheduleAutosave();
          setAuthStatus('Shape deep width ' + block.box_width_pct + '% (≠ drawing canvas)', false);
        };
        document.addEventListener('mousemove', move);
        document.addEventListener('mouseup', up);
      };
    });
  }
  async function insertShapeDeep() {
    if (locked()) return setAuthStatus('Document is protected / restricted', true);
    const kind = await EraOfficeShell.chooseOption({
      title: 'Shapes (deep)',
      message: 'Width % + resize handle — ≠ drawing canvas',
      options: [
        { value: 'rect', label: 'Rectangle' },
        { value: 'round', label: 'Rounded' },
        { value: 'callout', label: 'Callout' },
      ],
      value: 'rect',
    });
    if (kind == null) return;
    const width = await EraOfficeShell.chooseOption({
      title: 'Width',
      message: '%',
      options: [
        { value: '25', label: '25%' },
        { value: '40', label: '40%' },
        { value: '60', label: '60%' },
        { value: '100', label: '100%' },
      ],
      value: '40',
    });
    if (width == null) return;
    const preset = await EraOfficeShell.chooseOption({
      title: 'Fill',
      message: 'Preset',
      options: [
        { value: 'plain', label: 'Gray' },
        { value: 'blue', label: 'Blue' },
        { value: 'warn', label: 'Amber' },
      ],
      value: kind === 'callout' ? 'blue' : 'plain',
    });
    if (preset == null) return;
    const text = await EraOfficeShell.promptText({ title: 'Shape text', label: 'Text', value: 'Shape' });
    if (text == null) return;
    const presets = {
      plain: { border: '2px solid #333', fill: '#fafafa' },
      blue: { border: '2px solid #1565c0', fill: '#e3f2fd' },
      warn: { border: '2px solid #f9a825', fill: '#fff8e1' },
    };
    const p = presets[preset] || presets.plain;
    insertBlockAfter({
      id: uid(),
      block_type: 'text_box',
      style_name: 'shape_' + kind,
      box_width_pct: parseInt(width, 10) || 40,
      border_css: p.border,
      shading: p.fill,
      inlines: [{ text: String(text).trim(), bold: false, italic: false, underline: false }],
    });
    if (typeof renderBlocks === 'function') renderBlocks();
    setAuthStatus('Shape deep + resize handle (≠ drawing)', false);
  }

  // --- DM-16 Fields DATE/PAGE/TIME ---
  function refreshFieldsDeep(quiet) {
    const dateStr = new Date().toLocaleDateString();
    const timeStr = new Date().toLocaleTimeString();
    let n = 0;
    (docState.blocks || []).forEach((b) => {
      (b.inlines || []).forEach((span) => {
        if (!span.text) return;
        const before = span.text;
        span.text = span.text
          .replace(/«DATE»|\{ DATE \}/g, dateStr)
          .replace(/«TIME»|\{ TIME \}/g, timeStr)
          .replace(/«PAGE»|\{ PAGE \}/g, '1');
        if (span.text !== before) n++;
      });
    });
    ['header', 'footer'].forEach((k) => {
      if (docState[k] && docState[k].text) {
        docState[k].text = docState[k].text
          .replace(/«DATE»|\{ DATE \}/g, dateStr)
          .replace(/«TIME»|\{ TIME \}/g, timeStr)
          .replace(/«PAGE»|\{ PAGE \}/g, '1');
      }
    });
    const hi = document.getElementById('headerInput');
    const fi = document.getElementById('footerInput');
    if (hi && docState.header) hi.value = docState.header.text || '';
    if (fi && docState.footer) fi.value = docState.footer.text || '';
    let chrome = document.getElementById('eraPageChrome');
    if (!chrome) {
      chrome = document.createElement('div');
      chrome.id = 'eraPageChrome';
      chrome.className = 'era-page-chrome';
      (document.querySelector('.era-main') || document.body).appendChild(chrome);
    }
    chrome.textContent = 'PAGE 1 · ' + dateStr + ' · ' + timeStr;
    if (typeof renderBlocks === 'function') renderBlocks();
    if (!quiet) setAuthStatus('Fields deep (DATE/PAGE/TIME) — ≠ field language; n=' + n, false);
  }
  async function insertFieldDeep() {
    if (locked()) return setAuthStatus('Document is protected / restricted', true);
    const pick = await EraOfficeShell.chooseOption({
      title: 'Field codes (deep)',
      message: 'DATE on open; PAGE print chrome; TIME',
      options: [
        { value: 'date', label: 'Insert «DATE»' },
        { value: 'time', label: 'Insert «TIME»' },
        { value: 'page', label: 'Insert «PAGE»' },
        { value: 'refresh', label: 'Refresh fields' },
      ],
      value: 'date',
    });
    if (pick == null) return;
    if (pick === 'refresh') return refreshFieldsDeep(false);
    const token = pick === 'date' ? '«DATE»' : pick === 'time' ? '«TIME»' : '«PAGE»';
    insertBlockAfter({
      id: uid(),
      block_type: 'paragraph',
      style_name: 'field_token',
      inlines: [{ text: token, bold: false, italic: false, underline: false }],
    });
    setAuthStatus('Field token deep — refreshes on open', false);
  }

  // --- DM-17 Content controls placeholder vs value ---
  function bindContentControlsDeep() {
    const controls = [];
    document.querySelectorAll('.doc-block').forEach((el) => {
      const id = el.dataset.blockId;
      const block = (docState.blocks || []).find((b) => b.id === id);
      if (!block || block.style_name !== 'content_control') return;
      el.classList.add('era-content-control');
      const editable = el.querySelector('[contenteditable]') || el;
      editable.setAttribute('contenteditable', 'true');
      editable.dataset.cc = '1';
      if (!block.cc_placeholder) block.cc_placeholder = blockText(block) || '…';
      if (!block.cc_filled && blockText(block) === block.cc_placeholder) {
        el.classList.add('era-cc-placeholder');
      } else {
        el.classList.remove('era-cc-placeholder');
        block.cc_filled = true;
      }
      editable.onfocus = () => {
        if (!block.cc_filled && blockText(block) === block.cc_placeholder) {
          block.inlines = [{ text: '', bold: false, italic: false, underline: false }];
          if (typeof renderBlocks === 'function') renderBlocks();
        }
      };
      editable.onblur = () => {
        const t = blockText(block).trim();
        if (!t) {
          block.cc_filled = false;
          block.inlines = [
            { text: block.cc_placeholder || '…', bold: false, italic: true, underline: false },
          ];
          if (typeof renderBlocks === 'function') renderBlocks();
        } else {
          block.cc_filled = true;
        }
        if (typeof scheduleAutosave === 'function') scheduleAutosave();
      };
      controls.push(editable);
    });
    window.__eraCcList = controls;
  }
  async function insertContentControlDeep() {
    if (locked()) return setAuthStatus('Document is protected / restricted', true);
    const label = await EraOfficeShell.promptText({
      title: 'Content control (deep)',
      label: 'Placeholder (Tab cycles; clears on edit)',
      value: 'Click to enter text',
    });
    if (label == null) return;
    const ph = String(label).trim() || '…';
    insertBlockAfter({
      id: uid(),
      block_type: 'paragraph',
      style_name: 'content_control',
      border_css: '1px dashed #888',
      shading: '#f5f5f5',
      cc_placeholder: ph,
      cc_filled: false,
      inlines: [{ text: ph, bold: false, italic: true, underline: false }],
    });
    if (typeof renderBlocks === 'function') renderBlocks();
    setAuthStatus('Content control deep — placeholder vs value (≠ forms/VBA)', false);
  }

  // --- DM-18/20 Honesty ---
  function oleHonestyDeep() {
    setAuthStatus(
      'OLE / embedded objects: not supported (air-gap / no OLE runtime). Use Insert → Image or link. See import banner.',
      true
    );
    const banner = document.getElementById('eraImportBanner') || document.querySelector('.era-import-banner');
    if (banner) {
      banner.scrollIntoView({ block: 'nearest' });
      banner.classList.add('era-honesty-flash');
      setTimeout(() => banner.classList.remove('era-honesty-flash'), 1500);
    }
  }
  async function macrosAddinsOoxmlDeep() {
    const pick = await EraOfficeShell.chooseOption({
      title: 'Advanced (Epic honest deep)',
      message: 'Walls remain — no VBA / add-in store / VML engines',
      options: [
        { value: 'macros', label: 'Macros / VBA / UNO' },
        { value: 'addins', label: 'Add-ins store' },
        { value: 'ooxml', label: 'Complex OOXML (controls, VML…)' },
      ],
      value: 'macros',
    });
    if (pick == null) return;
    if (pick === 'macros')
      setAuthStatus('Macros/VBA/UNO: out of scope — no macro runtime (air-gap). Wall.', true);
    else if (pick === 'addins')
      setAuthStatus('Add-ins store: not available — no external marketplace. Wall.', true);
    else {
      setAuthStatus(
        'Complex OOXML: import may drop legacy — see banner; no VML/controls engine. Wall.',
        true
      );
      const banner = document.getElementById('eraImportBanner') || document.querySelector('.era-import-banner');
      if (banner) banner.scrollIntoView({ block: 'nearest' });
    }
  }

  // --- DM-19 Grammar expanded ---
  function grammarDeep() {
    const text = plainBlocks();
    const issues = [];
    if (/  +/.test(text)) issues.push('double spaces');
    if (/[ \t]+\n/.test(text) || /[ \t]+$/.test(text)) issues.push('trailing spaces');
    const words = text.toLowerCase().match(/[a-zа-яё]+/gi) || [];
    for (let i = 1; i < words.length; i++) {
      if (words[i] === words[i - 1]) {
        issues.push('repeated word «' + words[i] + '»');
        break;
      }
    }
    if (/[.!?][A-ZА-ЯЁ]/.test(text)) issues.push('missing space after sentence end');
    if (!issues.length) {
      return setAuthStatus(
        'Grammar deep: no local rule hits. Not Editor AI / Hunspell.',
        false
      );
    }
    setAuthStatus('Grammar deep stubs: ' + issues.join('; ') + ' — ≠ Editor AI', true);
  }

  function applyWaveMStyles() {
    document.querySelectorAll('.doc-block').forEach((el) => {
      const id = el.dataset.blockId;
      const block = (docState.blocks || []).find((b) => b.id === id);
      if (!block) return;
      if (block.style_name === 'math') {
        el.classList.add('era-math');
        if (block.font_family) el.style.fontFamily = block.font_family;
      }
      if (block.style_name && block.style_name.indexOf('shape_') === 0) {
        el.classList.add('era-shape');
        if (block.box_width_pct) el.style.width = block.box_width_pct + '%';
      }
      if (block.style_name === 'content_control') el.classList.add('era-content-control');
      if (block.style_name === 'chart_placeholder') el.classList.add('era-chart-ph');
      if (block.style_name === 'master_link') el.classList.add('era-master-link');
      if (block.style_name === 'cross_ref') el.classList.add('era-cross-ref');
      if (block.style_name === 'bibliography') el.classList.add('era-bibliography');
      if (block.border_css) {
        el.style.border = block.border_css;
        el.style.padding = el.style.padding || '0.35rem 0.5rem';
      }
      if (block.shading) el.style.background = block.shading;
      if (block.font_family) el.style.fontFamily = block.font_family;
      if (block.color) el.style.color = block.color;
    });
    renderChartBarsDeep();
    bindCrossRefClicks();
    bindContentControlsDeep();
    bindShapeResize();
    updateSealChrome();
    refreshSplitClone();
    if (document.body.classList.contains('era-mode-outline')) syncOutlineNav();
    // auto-refresh xref labels when headings change
    refreshXrefLabels();
  }

  const _rb = window.renderBlocks;
  if (typeof _rb === 'function') {
    window.renderBlocks = function () {
      _rb.apply(this, arguments);
      applyWaveMStyles();
    };
  }

  Object.assign(handlers, {
    'file.digitalSign': digitalSignatureDeep,
    'file.masterDocs': masterDocumentsDeep,
    'view.modes': chooseViewModeDeep,
    'view.split': enhanceSplitDeep,
    'insert.chart': insertChartDeep,
    'insert.crossRef': insertCrossRefDeep,
    'insert.caption': insertCaptionDeep,
    'insert.citation': manageCitationsDeep,
    'insert.math': insertMathDeep,
    'insert.shape': insertShapeDeep,
    'insert.field': insertFieldDeep,
    'insert.contentControl': insertContentControlDeep,
    'insert.ole': oleHonestyDeep,
    'format.themes': applyThemeDeep,
    'format.listDesigner': listDesignerDeep,
    'tools.combine': combineRevisionsDeep,
    'tools.grammar': grammarDeep,
    'tools.macros': macrosAddinsOoxmlDeep,
    'tools.addins': () =>
      setAuthStatus('Add-ins store: not available in contour (deep honesty wall)', true),
    'help.ooxml': () => {
      setAuthStatus(
        'Complex OOXML: legacy may drop on import — see banner; no VML/controls engine (deep honesty)',
        true
      );
      const banner = document.getElementById('eraImportBanner') || document.querySelector('.era-import-banner');
      if (banner) banner.scrollIntoView({ block: 'nearest' });
    },
  });

  if (!document.getElementById('waveMStyles')) {
    const st = document.createElement('style');
    st.id = 'waveMStyles';
    st.textContent =
      '.era-chart-multi .era-chart-series-group{display:flex;flex-direction:column;gap:2px;flex:1}' +
      '.era-shape-handle{position:absolute;right:2px;bottom:2px;cursor:ew-resize;font-size:.7rem;opacity:.6}' +
      '.era-cc-placeholder{opacity:.65}' +
      '.era-bibliography{padding-left:1rem;text-indent:-1rem}' +
      '.era-honesty-flash{outline:2px solid #ef6c00}' +
      'body.era-mode-deep.era-mode-read #blocks{max-width:42rem;margin:0 auto}';
    document.head.appendChild(st);
  }

  try {
    const vm = localStorage.getItem(VIEW_KEY);
    if (vm) setTimeout(() => applyViewModeDeep(vm), 450);
  } catch (_) {}
  document.addEventListener('era-doc-loaded', () => {
    refreshFieldsDeep(true);
    refreshXrefLabels();
    applyWaveMStyles();
  });
  document.addEventListener('keydown', (ev) => {
    if (ev.key !== 'Tab' || !window.__eraCcList || !window.__eraCcList.length) return;
    const list = window.__eraCcList;
    const active = document.activeElement;
    const idx = list.indexOf(active);
    if (idx < 0 && !active.closest('.era-content-control')) return;
    ev.preventDefault();
    const next = list[(idx < 0 ? 0 : idx + (ev.shiftKey ? -1 : 1) + list.length) % list.length];
    if (next) next.focus();
  });
  setTimeout(() => {
    refreshFieldsDeep(true);
    applyWaveMStyles();
  }, 800);
})();
