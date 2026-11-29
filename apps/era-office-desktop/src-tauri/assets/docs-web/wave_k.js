/* Wave K — Docs lite→mid (XL/Epic): DK-01…20 — deepens Wave I handlers */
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

  function uid() {
    return crypto.randomUUID ? crypto.randomUUID() : 'k-' + Date.now() + '-' + Math.random().toString(16).slice(2);
  }
  function locked() {
    return typeof isBodyLocked === 'function' && isBodyLocked();
  }
  function plainBlocks() {
    return (docState.blocks || [])
      .map((b) => (b.inlines || []).map((i) => i.text || '').join(''))
      .join('\n');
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

  // --- DK-01 Digital signature mid: seal + re-verify; About/Properties ---
  async function digitalSignatureMid() {
    if (document.body.classList.contains('era-solo') || window.__ERA_SOLO__) {
      setAuthStatus(
        'Digital signature mid: Solo local seal — CryptoPro / cert chain = Platform ops (wall)',
        false
      );
    }
    const pick = await EraOfficeShell.chooseOption({
      title: 'Digital signature (mid)',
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
        ok
          ? 'Seal OK — content hash matches (' + seal.hash.slice(0, 8) + '…)'
          : 'Seal MISMATCH or content changed since seal — re-seal if needed (not CryptoPro)',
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
      mid: true,
    };
    if (typeof scheduleAutosave === 'function') scheduleAutosave();
    updateSealChrome();
    setAuthStatus('Document sealed mid (hash ' + hash + ') — visible in Properties/About; not CryptoPro', false);
  }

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
    badge.title = 'Local soft seal @ ' + (seal.at || '') + ' — not CryptoPro';
  }

  const prevProperties = handlers['file.properties'];
  handlers['file.properties'] = async function propertiesWithSeal() {
    if (typeof prevProperties === 'function') await prevProperties();
    const seal = docState.meta && docState.meta.seal;
    if (seal) {
      setAuthStatus(
        'Seal: ' + (seal.hash || '').slice(0, 12) + '… @ ' + (seal.at || '') + ' (mid soft seal ≠ CryptoPro)',
        false
      );
    }
    updateSealChrome();
  };

  // --- DK-02 View modes mid: persist + Outline↔nav ---
  function persistViewMode(mode) {
    try {
      localStorage.setItem(VIEW_KEY, mode);
    } catch (_) {}
  }

  function syncOutlineNav() {
    const list = document.getElementById('navPaneList');
    const pane = document.getElementById('navPane');
    if (!pane || pane.hidden) {
      if (typeof handlers['view.navPane'] === 'function') {
        // ensure pane exists then refresh
        let p = document.getElementById('navPane');
        if (!p) {
          handlers['view.navPane']();
          p = document.getElementById('navPane');
        }
      }
    }
    const list2 = document.getElementById('navPaneList');
    if (!list2) return;
    list2.innerHTML = '';
    (docState.blocks || []).forEach((b) => {
      const keep =
        b.block_type === 'heading' ||
        b.style_name === 'title' ||
        (b.style_name && /^h[1-6]$/i.test(b.style_name));
      if (!keep) return;
      const li = document.createElement('li');
      const level =
        b.heading_level ||
        (b.style_name === 'title' ? 1 : parseInt((b.style_name || 'h1').replace(/\D/g, ''), 10) || 1);
      li.style.paddingLeft = (level - 1) * 0.75 + 'rem';
      li.textContent = (b.inlines || []).map((i) => i.text || '').join('') || '(empty)';
      li.className = 'era-outline-nav-item';
      li.onclick = () => {
        const el = document.querySelector('.doc-block[data-block-id="' + b.id + '"]');
        if (el) {
          el.scrollIntoView({ block: 'center' });
          el.classList.add('find-highlight');
          setTimeout(() => el.classList.remove('find-highlight'), 1000);
        }
      };
      list2.appendChild(li);
    });
  }

  async function chooseViewModeMid() {
    let cur = 'print';
    try {
      cur = localStorage.getItem(VIEW_KEY) || 'print';
    } catch (_) {}
    const pick = await EraOfficeShell.chooseOption({
      title: 'View modes (mid)',
      message: 'Persisted; Outline syncs Navigation pane — not full Word mode suite',
      options: [
        { value: 'print', label: 'Print layout' },
        { value: 'read', label: 'Read mode' },
        { value: 'outline', label: 'Outline (headings + nav)' },
      ],
      value: cur,
    });
    if (pick == null) return;
    if (typeof handlers['view.modes'] === 'function' && handlers['view.modes'] !== chooseViewModeMid) {
      /* fall through — we replace I's choose entirely via setView below */
    }
    applyViewModeMid(pick);
  }

  function applyViewModeMid(mode) {
    persistViewMode(mode);
    document.body.classList.remove('era-mode-read', 'era-mode-outline', 'era-mode-print');
    document.body.classList.add('era-mode-' + (mode === 'print' ? 'print' : mode));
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
      setAuthStatus('Outline mid — headings + Navigation pane sync (not Word Outline)', false);
    } else if (blocks) {
      blocks.classList.remove('era-outline-mode');
      document.querySelectorAll('.doc-block').forEach((el) => {
        el.style.display = '';
      });
      if (mode === 'read') setAuthStatus('Read mode mid (persist) — not full Word Read/Web/Draft', false);
      else setAuthStatus('Print layout mid (persist)', false);
    }
  }

  // --- DK-03 Split scroll sync ---
  const prevSplit = handlers['view.split'];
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
      const ratio = src.scrollTop / max;
      const bmax = body.scrollHeight - body.clientHeight || 1;
      body.scrollTop = ratio * bmax;
      lock = false;
    });
    body.addEventListener('scroll', () => {
      if (lock || !document.body.classList.contains('era-split-on')) return;
      lock = true;
      const max = body.scrollHeight - body.clientHeight || 1;
      const ratio = body.scrollTop / max;
      const smax = src.scrollHeight - src.clientHeight || 1;
      src.scrollTop = ratio * smax;
      lock = false;
    });
    splitSyncBound = true;
  }

  function enhanceSplitAfterToggle() {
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
      setAuthStatus('Split mid — scroll sync both panes (not multi-window app)', false);
    }
  }

  // --- DK-05 Chart mid: CSS bars from table ---
  function renderChartBars() {
    document.querySelectorAll('.doc-block.era-chart-ph, .doc-block[data-style="chart_placeholder"]').forEach((el) => {
      const id = el.dataset.blockId;
      const block = (docState.blocks || []).find((b) => b.id === id);
      if (!block || block.style_name !== 'chart_placeholder') return;
      let chart = el.querySelector('.era-chart-bars');
      if (chart) chart.remove();
      chart = document.createElement('div');
      chart.className = 'era-chart-bars';
      const cells = block.table_cells || [];
      const rows = cells.slice(1).filter((r) => r && r.length >= 2);
      let max = 1;
      rows.forEach((r) => {
        const v = parseFloat(r[1]) || 0;
        if (v > max) max = v;
      });
      rows.forEach((r) => {
        const label = String(r[0] || '');
        const v = parseFloat(r[1]) || 0;
        const row = document.createElement('div');
        row.className = 'era-chart-bar-row';
        const lab = document.createElement('span');
        lab.className = 'era-chart-bar-label';
        lab.textContent = label;
        const track = document.createElement('div');
        track.className = 'era-chart-bar-track';
        const fill = document.createElement('div');
        fill.className = 'era-chart-bar-fill';
        fill.style.width = Math.round((v / max) * 100) + '%';
        fill.title = String(v);
        track.appendChild(fill);
        const val = document.createElement('span');
        val.className = 'era-chart-bar-val';
        val.textContent = String(v);
        row.appendChild(lab);
        row.appendChild(track);
        row.appendChild(val);
        chart.appendChild(row);
      });
      el.appendChild(chart);
    });
  }

  function insertChartMid() {
    if (locked()) return setAuthStatus('Document is protected / restricted', true);
    if (typeof insertBlockAfter !== 'function') return;
    insertBlockAfter({
      id: uid(),
      block_type: 'table',
      style_name: 'chart_placeholder',
      table_cells: [
        ['Category', 'Value'],
        ['A', '10'],
        ['B', '20'],
        ['C', '15'],
      ],
      inlines: [{ text: 'Category\tValue\nA\t10\nB\t20\nC\t15', bold: false, italic: false, underline: false }],
    });
    if (typeof renderBlocks === 'function') renderBlocks();
    setAuthStatus('Chart mid: labeled table + CSS bars (not a chart engine)', false);
  }

  // --- DK-06 Cross-ref jump ---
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
        const key = url.replace(/^#bm:/, '');
        if (!key) return;
        const target = (docState.blocks || []).find(
          (b) => b.id === key || b.bookmark_name === key || b.id.indexOf(key) === 0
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

  async function insertCrossRefMid() {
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
      title: 'Cross-reference (mid)',
      message: 'Click jump to target — not full Word fields',
      options: targets.map((b, i) => ({
        value: String(i),
        label:
          (b.bookmark_name || '') ||
          (b.inlines || []).map((x) => x.text || '').join('').slice(0, 40) ||
          b.id.slice(0, 8),
      })),
      value: '0',
    });
    if (pick == null) return;
    const t = targets[parseInt(pick, 10)];
    const label =
      t.bookmark_name ||
      (t.inlines || []).map((x) => x.text || '').join('').slice(0, 60) ||
      'ref';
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
    setAuthStatus('Cross-reference mid — click to jump', false);
  }

  function refreshXrefLabels() {
    let n = 0;
    (docState.blocks || []).forEach((b) => {
      if (b.style_name !== 'cross_ref' || !b.xref_target) return;
      const t = (docState.blocks || []).find(
        (x) => x.id === b.xref_target || x.bookmark_name === b.xref_target
      );
      if (!t || !b.inlines || !b.inlines[0]) return;
      const label =
        t.bookmark_name ||
        (t.inlines || []).map((x) => x.text || '').join('').slice(0, 60) ||
        'ref';
      b.inlines[0].text = 'See «' + label + '»';
      n++;
    });
    if (n && typeof renderBlocks === 'function') renderBlocks();
    return n;
  }

  // --- DK-07 Caption renumber ---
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
    if (typeof renderBlocks === 'function') renderBlocks();
    if (typeof scheduleAutosave === 'function') scheduleAutosave();
  }

  async function insertCaptionMid() {
    if (locked()) return setAuthStatus('Document is protected / restricted', true);
    const kind = await EraOfficeShell.chooseOption({
      title: 'Caption (mid)',
      message: 'Renumber on insert; Index/Bib = honesty (not engines)',
      options: [
        { value: 'Figure', label: 'Figure' },
        { value: 'Table', label: 'Table' },
        { value: 'Equation', label: 'Equation' },
        { value: 'renumber', label: 'Refresh caption numbers' },
        { value: 'index', label: 'Index… (honesty)' },
        { value: 'bib', label: 'Bibliography… (honesty)' },
      ],
      value: 'Figure',
    });
    if (kind == null) return;
    if (kind === 'renumber') {
      renumberCaptions();
      return setAuthStatus('Caption numbers refreshed (mid)', false);
    }
    if (kind === 'index' || kind === 'bib') {
      setAuthStatus(
        kind === 'index'
          ? 'Index: not built — use Find / TOC (honesty wall)'
          : 'Bibliography: not CSL — use Citation / Sources panel (honesty wall)',
        true
      );
      return;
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
    setAuthStatus('Caption mid inserted + renumbered', false);
  }

  // --- DK-08 Citation side panel + caret insert ---
  function ensureCitePanel() {
    let pane = document.getElementById('eraCitePane');
    if (!pane) {
      pane = document.createElement('aside');
      pane.id = 'eraCitePane';
      pane.className = 'era-cite-pane';
      pane.innerHTML =
        '<h4>Sources</h4><ul id="eraCiteList"></ul><p class="era-hint">Not CSL / Word Sources</p>';
      const wrap = document.querySelector('.era-main') || document.body;
      wrap.appendChild(pane);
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
      li.textContent = '[' + (c.key || i + 1) + '] ' + (c.title || '');
      li.onclick = () => insertCitationAtCaret(c);
      list.appendChild(li);
    });
  }
  function insertCitationAtCaret(c) {
    if (locked()) return setAuthStatus('Document is protected / restricted', true);
    const sel = typeof selectedBlock === 'function' ? selectedBlock() : null;
    const token = '(' + c.key + ')';
    if (sel && sel.block) {
      if (typeof pushUndo === 'function') pushUndo();
      const text = (sel.block.inlines || []).map((i) => i.text || '').join('');
      let off = text.length;
      if (typeof selectionOffsetsInBlock === 'function') {
        const offs = selectionOffsetsInBlock(sel.el);
        if (offs && offs.start != null) off = offs.start;
      }
      const next = text.slice(0, off) + token + text.slice(off);
      const first = (sel.block.inlines && sel.block.inlines[0]) || {
        text: '',
        bold: false,
        italic: false,
        underline: false,
      };
      sel.block.inlines = [Object.assign({}, first, { text: next })];
      if (typeof sendOp === 'function') {
        sendOp({ type: 'insert_text', block_id: sel.block.id, offset: off, text: token });
      }
      if (typeof renderBlocks === 'function') renderBlocks();
      if (typeof scheduleAutosave === 'function') scheduleAutosave();
      setAuthStatus('Citation mid at caret: ' + token, false);
      return;
    }
    insertBlockAfter({
      id: uid(),
      block_type: 'paragraph',
      style_name: 'citation',
      inlines: [{ text: token, bold: false, italic: false, underline: false }],
    });
    setAuthStatus('Citation mid inserted', false);
  }

  async function manageCitationsMid() {
    if (locked()) return setAuthStatus('Document is protected / restricted', true);
    const cites = loadCites();
    refreshCitePanel();
    const pick = await EraOfficeShell.chooseOption({
      title: 'Citation / Sources (mid)',
      message: 'Side panel lists sources; insert at caret — not CSL',
      options: cites
        .map((c, i) => ({ value: 'i' + i, label: 'Insert [' + (c.key || i + 1) + ']' }))
        .concat([
          { value: 'add', label: 'Add source…' },
          { value: 'panel', label: 'Show Sources panel' },
        ]),
      value: cites.length ? 'panel' : 'add',
    });
    if (pick == null) return;
    if (pick === 'panel') {
      refreshCitePanel();
      return setAuthStatus('Sources panel open (mid)', false);
    }
    if (pick === 'add') {
      const key = await EraOfficeShell.promptText({
        title: 'Source key',
        label: 'Short key (e.g. Smith2020)',
        value: '',
      });
      if (key == null || !String(key).trim()) return;
      const title = await EraOfficeShell.promptText({ title: 'Title', label: 'Work title', value: '' });
      if (title == null) return;
      cites.push({ key: String(key).trim(), title: String(title).trim() });
      saveCites(cites);
      refreshCitePanel();
      return setAuthStatus('Source added (mid)', false);
    }
    if (pick.indexOf('i') === 0) {
      const c = cites[parseInt(pick.slice(1), 10)];
      if (c) insertCitationAtCaret(c);
    }
  }

  // --- DK-10 Themes → model styles ---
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
      if (!sn || sn === 'normal' || sn === 'body' || b.block_type === 'paragraph') {
        if (!sn || sn === 'normal' || sn === 'body') key = 'normal';
      }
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
    } catch (_) {}
  }

  function paintThemeStyles() {
    document.querySelectorAll('.doc-block').forEach((el) => {
      const id = el.dataset.blockId;
      const block = (docState.blocks || []).find((b) => b.id === id);
      if (!block) return;
      if (block.font_family) el.style.fontFamily = block.font_family;
      if (block.color) el.style.color = block.color;
    });
  }

  async function applyThemeMid() {
    const pick = await EraOfficeShell.chooseOption({
      title: 'Style gallery / themes (mid)',
      message: 'Applies font/color to Normal + H1–H3 in model — not Office theme XML',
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
    try {
      localStorage.setItem('era_docs_theme', pick);
    } catch (_) {}
    applyThemeToModel(pick);
    if (typeof renderBlocks === 'function') renderBlocks();
    else paintThemeStyles();
    if (typeof scheduleAutosave === 'function') scheduleAutosave();
    setAuthStatus('Theme mid: ' + pick + ' → Normal/H1–H3 (not theme XML)', false);
  }

  // --- DK-11 List designer multi-item ---
  async function listDesignerMid() {
    if (locked()) return setAuthStatus('Document is protected / restricted', true);
    const sel = typeof selectedBlock === 'function' ? selectedBlock() : null;
    if (!sel || !sel.block) return setAuthStatus('Select a list item', true);
    const level = await EraOfficeShell.chooseOption({
      title: 'Multilevel list (mid)',
      message: 'Preview + apply to consecutive list items — not Word abstractNum',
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
      message: 'Preview: level ' + level + ' · ' + 'marker next',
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
      title: 'Apply scope',
      message: 'Preview OK — apply to…',
      options: [
        { value: 'one', label: 'This item only' },
        { value: 'run', label: 'Consecutive list items' },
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
        if (b.block_type !== 'list_item' && i !== idx) break;
        if (i === idx || b.block_type === 'list_item') targets.push(b);
        else break;
      }
      if (!targets.length) targets.push(sel.block);
    }
    const listType =
      marker === 'decimal' || marker === 'lower_alpha' || marker === 'lower_roman' ? 'ordered' : 'bullet';
    targets.forEach((b) => {
      b.block_type = 'list_item';
      b.list_type = listType;
      b.list_level = parseInt(level, 10) || 0;
      b.list_marker = marker;
      if (typeof sendOp === 'function') {
        sendOp({
          type: 'set_block_format',
          block_id: b.id,
          list_type: b.list_type,
          list_level: b.list_level,
          list_marker: marker,
        });
      }
    });
    if (typeof renderBlocks === 'function') renderBlocks();
    if (typeof scheduleAutosave === 'function') scheduleAutosave();
    setAuthStatus('List designer mid: ' + targets.length + ' item(s) · L' + level + ' · ' + marker, false);
  }

  // --- DK-12 Combine hunk accept/reject ---
  async function combineRevisionsMid() {
    const revs = (docState.revisions || []).slice();
    if (!revs.length) {
      if (typeof handlers['tools.compare'] === 'function') {
        setAuthStatus('No local revisions — opening Compare (combine mid path)', false);
        return handlers['tools.compare']();
      }
      return setAuthStatus('No revisions to combine', true);
    }
    const pick = await EraOfficeShell.chooseOption({
      title: 'Combine revisions (mid)',
      message: 'Hunk accept/reject — not Word Combine Documents',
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
          { value: 'all', label: 'Accept all remaining' },
          { value: 'clear', label: 'Reject/clear all' },
        ]),
      value: '0',
    });
    if (pick == null) return;
    if (pick === 'all') {
      docState.revisions = [];
      if (typeof renderBlocks === 'function') renderBlocks();
      if (typeof scheduleAutosave === 'function') scheduleAutosave();
      return setAuthStatus('Combine mid: accepted all hunks', false);
    }
    if (pick === 'clear') {
      docState.revisions = [];
      if (typeof renderBlocks === 'function') renderBlocks();
      if (typeof scheduleAutosave === 'function') scheduleAutosave();
      return setAuthStatus('Combine mid: cleared all hunks', false);
    }
    const i = parseInt(pick, 10);
    const action = await EraOfficeShell.chooseOption({
      title: 'Hunk action',
      message: 'Accept or reject this hunk',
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
    setAuthStatus('Combine mid: hunk ' + action, false);
  }

  // --- DK-13 Master docs UI ---
  async function masterDocumentsMid() {
    let links = [];
    try {
      links = JSON.parse(localStorage.getItem(MASTER_KEY) || '[]');
    } catch (_) {}
    const pick = await EraOfficeShell.chooseOption({
      title: 'Master documents (mid)',
      message: 'Link list + insert stubs — not include engine',
      options: links
        .map((l, i) => ({ value: 'o' + i, label: 'Focus: ' + l }))
        .concat([
          { value: 'add', label: 'Add subdoc path/name…' },
          { value: 'insert_all', label: 'Insert all as stubs' },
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
      return setAuthStatus('Inserted ' + links.length + ' subdoc stubs (no include engine)', false);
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
      return setAuthStatus('Subdoc link recorded (mid stub)', false);
    }
    if (pick.indexOf('o') === 0) {
      const name = links[parseInt(pick.slice(1), 10)];
      const el = Array.from(document.querySelectorAll('.era-master-link, .doc-block')).find((node) =>
        (node.textContent || '').indexOf(name) >= 0
      );
      if (el) {
        el.scrollIntoView({ block: 'center' });
        el.classList.add('find-highlight');
        setTimeout(() => el.classList.remove('find-highlight'), 1000);
      }
      setAuthStatus('Master mid: focused «' + name + '» — open file manually (no include)', false);
    }
  }

  // --- DK-14 Math mid ---
  async function insertMathMid() {
    if (locked()) return setAuthStatus('Document is protected / restricted', true);
    const expr = await EraOfficeShell.promptText({
      title: 'Equation / Math (mid)',
      label: 'Unicode / LaTeX-ish (not OMML). Optional $$ wrap.',
      value: 'E = mc²',
    });
    if (expr == null || !String(expr).trim()) return;
    const wrap = await EraOfficeShell.chooseOption({
      title: 'Math style',
      message: 'Italic / mono; optional $$…$$',
      options: [
        { value: 'italic', label: 'Italic' },
        { value: 'mono', label: 'Monospace' },
        { value: 'dollars', label: 'Wrap $$…$$ + italic' },
      ],
      value: 'italic',
    });
    if (wrap == null) return;
    let text = String(expr).trim();
    if (wrap === 'dollars' && text.indexOf('$$') < 0) text = '$$' + text + '$$';
    insertBlockAfter({
      id: uid(),
      block_type: 'paragraph',
      style_name: 'math',
      align: 'center',
      font_family: wrap === 'mono' ? 'Consolas, monospace' : undefined,
      inlines: [
        {
          text: text,
          bold: false,
          italic: wrap !== 'mono',
          underline: false,
        },
      ],
    });
    if (typeof renderBlocks === 'function') renderBlocks();
    setAuthStatus('Math mid stub — not OMML/MathML engine', false);
  }

  // --- DK-15 Shapes mid ---
  async function insertShapeMid() {
    if (locked()) return setAuthStatus('Document is protected / restricted', true);
    const kind = await EraOfficeShell.chooseOption({
      title: 'Shapes (mid)',
      message: 'Width % + border/fill presets — not drawing canvas',
      options: [
        { value: 'rect', label: 'Rectangle' },
        { value: 'round', label: 'Rounded box' },
        { value: 'callout', label: 'Callout' },
      ],
      value: 'rect',
    });
    if (kind == null) return;
    const width = await EraOfficeShell.chooseOption({
      title: 'Width',
      message: 'Box width %',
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
      title: 'Border / fill',
      message: 'Preset',
      options: [
        { value: 'plain', label: 'Gray fill / dark border' },
        { value: 'blue', label: 'Blue callout' },
        { value: 'warn', label: 'Amber highlight' },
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
    setAuthStatus('Shape mid (' + width + '% · ' + preset + ') — not drawing canvas', false);
  }

  // --- DK-16 Fields mid: DATE on open; PAGE print ---
  function refreshFieldsMid(quiet) {
    const dateStr = new Date().toLocaleDateString();
    let n = 0;
    (docState.blocks || []).forEach((b) => {
      (b.inlines || []).forEach((span) => {
        if (!span.text) return;
        if (span.text.indexOf('«DATE»') >= 0 || span.text.indexOf('{ DATE }') >= 0) {
          span.text = span.text.replace(/«DATE»|\{ DATE \}/g, dateStr);
          n++;
        }
        if (span.text.indexOf('«PAGE»') >= 0 || span.text.indexOf('{ PAGE }') >= 0) {
          span.text = span.text.replace(/«PAGE»|\{ PAGE \}/g, '1');
          n++;
        }
      });
    });
    if (docState.header && docState.header.text) {
      docState.header.text = docState.header.text
        .replace(/«DATE»|\{ DATE \}/g, dateStr)
        .replace(/«PAGE»|\{ PAGE \}/g, '1');
    }
    if (docState.footer && docState.footer.text) {
      docState.footer.text = docState.footer.text
        .replace(/«DATE»|\{ DATE \}/g, dateStr)
        .replace(/«PAGE»|\{ PAGE \}/g, '1');
    }
    const hi = document.getElementById('headerInput');
    const fi = document.getElementById('footerInput');
    if (hi && docState.header) hi.value = docState.header.text || '';
    if (fi && docState.footer) fi.value = docState.footer.text || '';
    let chrome = document.getElementById('eraPageChrome');
    if (!chrome) {
      chrome = document.createElement('div');
      chrome.id = 'eraPageChrome';
      chrome.className = 'era-page-chrome';
      const main = document.querySelector('.era-main') || document.body;
      main.appendChild(chrome);
    }
    chrome.textContent = 'PAGE 1 · ' + dateStr;
    if (typeof renderBlocks === 'function') renderBlocks();
    if (!quiet)
      setAuthStatus('Fields mid refreshed (DATE/PAGE) — not full field language; n=' + n, false);
  }

  async function insertFieldMid() {
    if (locked()) return setAuthStatus('Document is protected / restricted', true);
    const pick = await EraOfficeShell.chooseOption({
      title: 'Field codes (mid)',
      message: 'DATE auto on open; PAGE in print chrome',
      options: [
        { value: 'date', label: 'Insert «DATE»' },
        { value: 'page', label: 'Insert «PAGE»' },
        { value: 'refresh', label: 'Refresh fields' },
      ],
      value: 'date',
    });
    if (pick == null) return;
    if (pick === 'refresh') return refreshFieldsMid(false);
    const token = pick === 'date' ? '«DATE»' : '«PAGE»';
    insertBlockAfter({
      id: uid(),
      block_type: 'paragraph',
      style_name: 'field_token',
      inlines: [{ text: token, bold: false, italic: false, underline: false }],
    });
    setAuthStatus('Field token mid — DATE refreshes on open', false);
  }

  // --- DK-17 Content controls editable + Tab ---
  function bindContentControls() {
    const controls = [];
    document.querySelectorAll('.doc-block').forEach((el) => {
      const id = el.dataset.blockId;
      const block = (docState.blocks || []).find((b) => b.id === id);
      if (!block || block.style_name !== 'content_control') return;
      el.classList.add('era-content-control');
      const editable = el.querySelector('[contenteditable]') || el;
      if (editable.getAttribute('contenteditable') !== 'true') {
        editable.setAttribute('contenteditable', 'true');
      }
      editable.dataset.cc = '1';
      controls.push(editable);
    });
    window.__eraCcList = controls;
  }

  document.addEventListener('keydown', (ev) => {
    if (ev.key !== 'Tab' || !window.__eraCcList || !window.__eraCcList.length) return;
    const list = window.__eraCcList;
    const active = document.activeElement;
    const idx = list.indexOf(active);
    if (idx < 0 && !active.closest('.era-content-control')) return;
    ev.preventDefault();
    const next = list[(idx < 0 ? 0 : idx + (ev.shiftKey ? -1 : 1) + list.length) % list.length];
    if (next) {
      next.focus();
      setAuthStatus('Content control mid: Tab cycle (not Word forms/VBA)', false);
    }
  });

  async function insertContentControlMid() {
    if (locked()) return setAuthStatus('Document is protected / restricted', true);
    const label = await EraOfficeShell.promptText({
      title: 'Content control (mid)',
      label: 'Editable placeholder (Tab cycles controls)',
      value: 'Click to enter text',
    });
    if (label == null) return;
    insertBlockAfter({
      id: uid(),
      block_type: 'paragraph',
      style_name: 'content_control',
      border_css: '1px dashed #888',
      shading: '#f5f5f5',
      inlines: [{ text: String(label).trim() || '…', bold: false, italic: true, underline: false }],
    });
    if (typeof renderBlocks === 'function') renderBlocks();
    setAuthStatus('Content control mid — editable; Tab between controls (not forms/VBA)', false);
  }

  // --- DK-18 OLE honesty ---
  function oleHonestyMid() {
    setAuthStatus(
      'OLE / embedded objects: not supported (air-gap / no OLE runtime). Use Insert → Image or link. Import drop banner may note skipped OLE.',
      true
    );
    const banner = document.getElementById('eraImportBanner') || document.querySelector('.era-import-banner');
    if (banner) banner.scrollIntoView({ block: 'nearest' });
  }

  // --- DK-19 Grammar local rules ---
  function grammarMid() {
    const text = plainBlocks();
    const issues = [];
    if (/  +/.test(text)) issues.push('double spaces');
    const words = text.toLowerCase().match(/[a-zа-яё]+/gi) || [];
    for (let i = 1; i < words.length; i++) {
      if (words[i] === words[i - 1]) {
        issues.push('repeated word «' + words[i] + '»');
        break;
      }
    }
    if (!issues.length) {
      setAuthStatus('Grammar mid: no local rule hits (double space / repeated word). Not Editor AI.', false);
      if (typeof handlers['tools.spelling'] === 'function') {
        /* spelling remains separate */
      }
      return;
    }
    setAuthStatus('Grammar mid stubs: ' + issues.join('; ') + ' — not cloud Editor AI', true);
  }

  // --- DK-20 Macros / Add-ins / OOXML honesty polish ---
  async function macrosAddinsOoxmlMid() {
    const pick = await EraOfficeShell.chooseOption({
      title: 'Advanced (Epic mid honesty)',
      message: 'No VBA / add-in store / VML engines — walls stay',
      options: [
        { value: 'macros', label: 'Macros / VBA / UNO' },
        { value: 'addins', label: 'Add-ins store' },
        { value: 'ooxml', label: 'Complex OOXML (controls, VML…)' },
      ],
      value: 'macros',
    });
    if (pick == null) return;
    if (pick === 'macros')
      setAuthStatus(
        'Macros/VBA/UNO: out of scope — no macro runtime in Docs (air-gap). Wall remains.',
        true
      );
    else if (pick === 'addins')
      setAuthStatus(
        'Add-ins store: not available — contour has no external marketplace. Wall remains.',
        true
      );
    else {
      setAuthStatus(
        'Complex OOXML (controls/VML): import may drop as legacy — see import banner; no VML/controls engine. Wall remains.',
        true
      );
      const banner = document.getElementById('eraImportBanner') || document.querySelector('.era-import-banner');
      if (banner) banner.scrollIntoView({ block: 'nearest' });
    }
  }

  function applyWaveKStyles() {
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
      if (block.border_css) {
        el.style.border = block.border_css;
        el.style.padding = el.style.padding || '0.35rem 0.5rem';
      }
      if (block.shading) el.style.background = block.shading;
      if (block.font_family) el.style.fontFamily = block.font_family;
      if (block.color) el.style.color = block.color;
    });
    renderChartBars();
    bindCrossRefClicks();
    bindContentControls();
    updateSealChrome();
    if (document.body.classList.contains('era-mode-outline')) syncOutlineNav();
  }

  const _rb = window.renderBlocks;
  if (typeof _rb === 'function') {
    window.renderBlocks = function () {
      _rb.apply(this, arguments);
      applyWaveKStyles();
    };
  }

  Object.assign(handlers, {
    'file.digitalSign': digitalSignatureMid,
    'file.masterDocs': masterDocumentsMid,
    'view.modes': chooseViewModeMid,
    'view.split': function () {
      if (typeof prevSplit === 'function') prevSplit();
      enhanceSplitAfterToggle();
    },
    'insert.chart': insertChartMid,
    'insert.crossRef': insertCrossRefMid,
    'insert.caption': insertCaptionMid,
    'insert.citation': manageCitationsMid,
    'insert.math': insertMathMid,
    'insert.shape': insertShapeMid,
    'insert.field': insertFieldMid,
    'insert.contentControl': insertContentControlMid,
    'insert.ole': oleHonestyMid,
    'format.themes': applyThemeMid,
    'format.listDesigner': listDesignerMid,
    'tools.combine': combineRevisionsMid,
    'tools.grammar': grammarMid,
    'tools.macros': macrosAddinsOoxmlMid,
    'tools.addins': () =>
      setAuthStatus('Add-ins store: not available in contour (mid honesty wall)', true),
    'help.ooxml': () => {
      setAuthStatus(
        'Complex OOXML: legacy may drop on import — see banner; no VML/controls engine (mid honesty)',
        true
      );
      const banner = document.getElementById('eraImportBanner') || document.querySelector('.era-import-banner');
      if (banner) banner.scrollIntoView({ block: 'nearest' });
    },
  });

  // Restore persisted view mode; DATE on open
  try {
    const vm = localStorage.getItem(VIEW_KEY);
    if (vm) setTimeout(() => applyViewModeMid(vm), 400);
  } catch (_) {}
  document.addEventListener('era-doc-loaded', () => {
    refreshFieldsMid(true);
    refreshXrefLabels();
    applyWaveKStyles();
  });
  setTimeout(() => {
    refreshFieldsMid(true);
    applyWaveKStyles();
  }, 700);
})();
