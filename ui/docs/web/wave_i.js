/* Wave I — Docs none→lite (XL/Epic): DI-01…20 */
(function () {
  const handlers = window.docsMenuHandlers;
  if (!handlers) return;

  const CITES_KEY = 'era_docs_citations';
  const MASTER_KEY = 'era_docs_master_links';
  let viewMode = 'print'; // print | read | outline
  let splitOn = false;

  function uid() {
    return crypto.randomUUID ? crypto.randomUUID() : 'i-' + Date.now() + '-' + Math.random().toString(16).slice(2);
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

  // --- DI-01 Digital signature (soft seal) ---
  async function digitalSignature() {
    if (document.body.classList.contains('era-solo') || window.__ERA_SOLO__) {
      setAuthStatus(
        'Digital signature lite: Solo shows local seal stub only — CryptoPro / cert chain = Platform ops (not this wave)',
        false
      );
    }
    const hash = await simpleHash(plainBlocks() + '|' + (docName || '') + '|' + Date.now());
    docState.meta = docState.meta || {};
    docState.meta.seal = { hash: hash, at: new Date().toISOString(), lite: true };
    if (typeof scheduleAutosave === 'function') scheduleAutosave();
    setAuthStatus('Document sealed (lite hash ' + hash + ') — not CryptoPro / not legal e-sign', false);
  }

  // --- DI-02 View modes ---
  function setViewMode(mode) {
    viewMode = mode;
    document.body.classList.remove('era-mode-read', 'era-mode-outline', 'era-mode-print');
    document.body.classList.add('era-mode-' + (mode === 'print' ? 'print' : mode));
    const blocks = document.getElementById('blocks');
    if (mode === 'outline' && blocks) {
      blocks.classList.add('era-outline-mode');
      document.querySelectorAll('.doc-block').forEach((el) => {
        const t = el.dataset.type;
        const sn = el.dataset.style || '';
        const isH =
          t === 'heading' ||
          /^h[1-6]$/i.test(sn) ||
          el.classList.contains('heading') ||
          (el.querySelector && el.querySelector('h1,h2,h3,h4,h5,h6'));
        // mark via block model
      });
      (docState.blocks || []).forEach((b) => {
        const el = blocks.querySelector('.doc-block[data-block-id="' + b.id + '"]');
        if (!el) return;
        const keep =
          b.block_type === 'heading' ||
          b.style_name === 'title' ||
          (b.style_name && /^h[1-6]$/i.test(b.style_name));
        el.style.display = keep ? '' : 'none';
      });
    } else if (blocks) {
      blocks.classList.remove('era-outline-mode');
      document.querySelectorAll('.doc-block').forEach((el) => {
        el.style.display = '';
      });
    }
    if (mode === 'read') {
      document.body.classList.add('era-mode-read');
      setAuthStatus('Read mode (lite) — edit chrome dimmed; not full Word Read/Web/Draft', false);
    } else if (mode === 'outline') {
      setAuthStatus('Outline mode (lite) — headings only; not Word Outline', false);
    } else {
      setAuthStatus('Print layout mode', false);
    }
  }

  async function chooseViewMode() {
    const pick = await EraOfficeShell.chooseOption({
      title: 'View modes (lite)',
      message: 'Not full Word Web/Draft/Outline/Read suite',
      options: [
        { value: 'print', label: 'Print layout' },
        { value: 'read', label: 'Read mode' },
        { value: 'outline', label: 'Outline (headings)' },
      ],
      value: viewMode,
    });
    if (pick == null) return;
    setViewMode(pick);
  }

  // --- DI-03 Split window ---
  function toggleSplit() {
    splitOn = !splitOn;
    let pane = document.getElementById('eraSplitPane');
    if (!pane) {
      pane = document.createElement('div');
      pane.id = 'eraSplitPane';
      pane.className = 'era-split-pane';
      pane.innerHTML =
        '<div class="era-split-toolbar"><span>Split view (same doc)</span><button type="button" class="era-btn" id="eraSplitClose">Close</button></div><div id="eraSplitBody" class="era-split-body"></div>';
      const main = document.querySelector('.era-main') || document.body;
      main.appendChild(pane);
      document.getElementById('eraSplitClose').onclick = () => {
        splitOn = false;
        pane.hidden = true;
        document.body.classList.remove('era-split-on');
      };
    }
    pane.hidden = !splitOn;
    document.body.classList.toggle('era-split-on', splitOn);
    if (splitOn) refreshSplit();
    setAuthStatus(splitOn ? 'Split view on (lite clone — not multi-window)' : 'Split view off', false);
  }
  function refreshSplit() {
    const body = document.getElementById('eraSplitBody');
    const src = document.getElementById('blocks');
    if (!body || !src) return;
    body.innerHTML = src.innerHTML;
    body.querySelectorAll('[contenteditable]').forEach((el) => el.setAttribute('contenteditable', 'false'));
  }

  // --- DI-05 Chart placeholder ---
  function insertChart() {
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
    setAuthStatus('Chart as table placeholder (lite) — not a chart engine', false);
  }

  // --- DI-06 Cross-reference ---
  async function insertCrossRef() {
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
      title: 'Cross-reference (lite)',
      message: 'Insert text link to target (not Word fields)',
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
    setAuthStatus('Cross-reference inserted (lite)', false);
  }

  // --- DI-07 Caption ---
  async function insertCaption() {
    if (locked()) return setAuthStatus('Document is protected / restricted', true);
    const kind = await EraOfficeShell.chooseOption({
      title: 'Caption (lite)',
      message: 'Index / Bibliography engines not included — caption only',
      options: [
        { value: 'Figure', label: 'Figure' },
        { value: 'Table', label: 'Table' },
        { value: 'Equation', label: 'Equation' },
        { value: 'index', label: 'Index… (honesty)' },
        { value: 'bib', label: 'Bibliography… (honesty)' },
      ],
      value: 'Figure',
    });
    if (kind == null) return;
    if (kind === 'index' || kind === 'bib') {
      setAuthStatus(
        kind === 'index'
          ? 'Index: not built (Wave I lite) — use Find / TOC for navigation'
          : 'Bibliography: not a CSL engine — use Citation / Sources list',
        true
      );
      return;
    }
    const n =
      (docState.blocks || []).filter((b) => b.style_name === 'caption' && (b.inlines || [])[0] && (b.inlines[0].text || '').indexOf(kind) === 0)
        .length + 1;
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
    setAuthStatus('Caption inserted (lite)', false);
  }

  // --- DI-08 Citations ---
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
  async function manageCitations() {
    if (locked()) return setAuthStatus('Document is protected / restricted', true);
    const cites = loadCites();
    const pick = await EraOfficeShell.chooseOption({
      title: 'Citation / Sources (lite)',
      message: 'Not CSL / Word Sources',
      options: cites
        .map((c, i) => ({ value: 'i' + i, label: '[' + (c.key || i + 1) + '] ' + (c.title || '').slice(0, 40) }))
        .concat([
          { value: 'add', label: 'Add source…' },
          { value: 'ins', label: 'Insert citation…' },
        ]),
      value: cites.length ? 'ins' : 'add',
    });
    if (pick == null) return;
    if (pick === 'add') {
      const key = await EraOfficeShell.promptText({ title: 'Source key', label: 'Short key (e.g. Smith2020)', value: '' });
      if (key == null || !String(key).trim()) return;
      const title = await EraOfficeShell.promptText({ title: 'Title', label: 'Work title', value: '' });
      if (title == null) return;
      cites.push({ key: String(key).trim(), title: String(title).trim() });
      saveCites(cites);
      setAuthStatus('Source added', false);
      return;
    }
    if (!cites.length) return setAuthStatus('No sources yet', true);
    const which = await EraOfficeShell.chooseOption({
      title: 'Insert citation',
      message: 'Choose source',
      options: cites.map((c, i) => ({ value: String(i), label: c.key + ' — ' + c.title })),
      value: '0',
    });
    if (which == null) return;
    const c = cites[parseInt(which, 10)];
    insertBlockAfter({
      id: uid(),
      block_type: 'paragraph',
      style_name: 'citation',
      inlines: [{ text: '(' + c.key + ')', bold: false, italic: false, underline: false }],
    });
    setAuthStatus('Citation inserted (lite)', false);
  }

  // --- DI-10 Themes ---
  async function applyTheme() {
    const pick = await EraOfficeShell.chooseOption({
      title: 'Style gallery / themes (lite)',
      message: 'Presets only — not Office theme XML',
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
    setAuthStatus('Theme: ' + pick + ' (CSS presets)', false);
  }

  // --- DI-11 Multilevel list designer ---
  async function listDesigner() {
    if (locked()) return setAuthStatus('Document is protected / restricted', true);
    const sel = typeof selectedBlock === 'function' ? selectedBlock() : null;
    if (!sel || !sel.block) return setAuthStatus('Select a list item', true);
    const level = await EraOfficeShell.chooseOption({
      title: 'Multilevel list (lite)',
      message: 'Set level + marker — not Word abstractNum designer',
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
      message: 'List marker',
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
    if (typeof pushUndo === 'function') pushUndo();
    sel.block.block_type = 'list_item';
    sel.block.list_type = marker === 'decimal' || marker === 'lower_alpha' || marker === 'lower_roman' ? 'ordered' : 'bullet';
    sel.block.list_level = parseInt(level, 10) || 0;
    sel.block.list_marker = marker;
    if (typeof sendOp === 'function') {
      sendOp({
        type: 'set_block_format',
        block_id: sel.block.id,
        list_type: sel.block.list_type,
        list_level: sel.block.list_level,
        list_marker: marker,
      });
    }
    if (typeof renderBlocks === 'function') renderBlocks();
    if (typeof scheduleAutosave === 'function') scheduleAutosave();
    setAuthStatus('List level/marker applied (lite designer)', false);
  }

  // --- DI-12 Combine revisions ---
  function combineRevisions() {
    const revs = docState.revisions || [];
    if (!revs.length) {
      if (typeof handlers['tools.compare'] === 'function') {
        setAuthStatus('No local revisions — opening Compare (lite combine path)', false);
        return handlers['tools.compare']();
      }
      return setAuthStatus('No revisions to combine', true);
    }
    const accepted = revs.filter((r) => r && !r.rejected);
    docState.revisions = [];
    if (typeof renderBlocks === 'function') renderBlocks();
    if (typeof scheduleAutosave === 'function') scheduleAutosave();
    setAuthStatus(
      'Combine lite: cleared ' + accepted.length + ' revision markers (not Word Combine Documents)',
      false
    );
  }

  // --- DI-13 Master documents ---
  async function masterDocuments() {
    let links = [];
    try {
      links = JSON.parse(localStorage.getItem(MASTER_KEY) || '[]');
    } catch (_) {}
    const pick = await EraOfficeShell.chooseOption({
      title: 'Master documents (lite)',
      message: 'Subdoc link list stub — not Word master/subdoc engine',
      options: links
        .map((l, i) => ({ value: 'o' + i, label: l }))
        .concat([
          { value: 'add', label: 'Add subdoc path/name…' },
          { value: 'clear', label: 'Clear list' },
        ]),
      value: 'add',
    });
    if (pick == null) return;
    if (pick === 'clear') {
      localStorage.setItem(MASTER_KEY, '[]');
      setAuthStatus('Master link list cleared', false);
      return;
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
          {
            text: '[Subdoc] ' + String(name).trim(),
            bold: false,
            italic: true,
            underline: false,
          },
        ],
      });
      setAuthStatus('Subdoc link recorded (stub)', false);
      return;
    }
    setAuthStatus('Master docs: list only — open files manually (no include engine)', false);
  }

  // --- DI-14 Math ---
  async function insertMath() {
    if (locked()) return setAuthStatus('Document is protected / restricted', true);
    const expr = await EraOfficeShell.promptText({
      title: 'Equation / Math (lite)',
      label: 'Unicode or LaTeX-ish text (not OMML/MathML engine)',
      value: 'E = mc²',
    });
    if (expr == null || !String(expr).trim()) return;
    insertBlockAfter({
      id: uid(),
      block_type: 'paragraph',
      style_name: 'math',
      align: 'center',
      inlines: [{ text: String(expr).trim(), bold: false, italic: true, underline: false }],
    });
    setAuthStatus('Math stub inserted — not MathML/OMML engine', false);
  }

  // --- DI-15 Shapes ---
  async function insertShape() {
    if (locked()) return setAuthStatus('Document is protected / restricted', true);
    const kind = await EraOfficeShell.chooseOption({
      title: 'Shapes (lite)',
      message: 'CSS box — not drawing canvas / SmartArt',
      options: [
        { value: 'rect', label: 'Rectangle' },
        { value: 'round', label: 'Rounded box' },
        { value: 'callout', label: 'Callout' },
      ],
      value: 'rect',
    });
    if (kind == null) return;
    const text = await EraOfficeShell.promptText({ title: 'Shape text', label: 'Text', value: 'Shape' });
    if (text == null) return;
    insertBlockAfter({
      id: uid(),
      block_type: 'text_box',
      style_name: 'shape_' + kind,
      box_width_pct: 40,
      border_css: kind === 'callout' ? '2px solid #1565c0' : '2px solid #333',
      shading: kind === 'callout' ? '#e3f2fd' : '#fafafa',
      inlines: [{ text: String(text).trim(), bold: false, italic: false, underline: false }],
    });
    setAuthStatus('Shape box inserted (CSS lite)', false);
  }

  // --- DI-16 Field codes DATE/PAGE ---
  function refreshFields() {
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
    if (typeof renderBlocks === 'function') renderBlocks();
    if (typeof syncHeaderFooterFromInputs === 'function') {
      /* keep */
    }
    const hi = document.getElementById('headerInput');
    const fi = document.getElementById('footerInput');
    if (hi && docState.header) hi.value = docState.header.text || '';
    if (fi && docState.footer) fi.value = docState.footer.text || '';
    setAuthStatus(
      'Fields refreshed (DATE/PAGE lite only) — replacements: ' + n + '; not full field language',
      false
    );
  }
  async function insertField() {
    if (locked()) return setAuthStatus('Document is protected / restricted', true);
    const pick = await EraOfficeShell.chooseOption({
      title: 'Field codes (lite)',
      message: 'DATE / PAGE tokens only',
      options: [
        { value: 'date', label: 'Insert «DATE»' },
        { value: 'page', label: 'Insert «PAGE»' },
        { value: 'refresh', label: 'Refresh fields' },
      ],
      value: 'date',
    });
    if (pick == null) return;
    if (pick === 'refresh') return refreshFields();
    const token = pick === 'date' ? '«DATE»' : '«PAGE»';
    insertBlockAfter({
      id: uid(),
      block_type: 'paragraph',
      style_name: 'field_token',
      inlines: [{ text: token, bold: false, italic: false, underline: false }],
    });
    setAuthStatus('Field token inserted — use Refresh to expand', false);
  }

  // --- DI-17 Content controls ---
  async function insertContentControl() {
    if (locked()) return setAuthStatus('Document is protected / restricted', true);
    const label = await EraOfficeShell.promptText({
      title: 'Content control (lite)',
      label: 'Placeholder label',
      value: 'Click to enter text',
    });
    if (label == null) return;
    insertBlockAfter({
      id: uid(),
      block_type: 'paragraph',
      style_name: 'content_control',
      border_css: '1px dashed #888',
      shading: '#f5f5f5',
      inlines: [{ text: '[' + String(label).trim() + ']', bold: false, italic: true, underline: false }],
    });
    setAuthStatus('Content control placeholder (not Word forms)', false);
  }

  // --- DI-18 OLE ---
  function oleHonesty() {
    setAuthStatus('OLE / embedded objects: not supported (air-gap / no OLE runtime) — use Insert Image or link', true);
  }

  // --- DI-19 Grammar ---
  function grammarHonesty() {
    setAuthStatus('Grammar / Editor: not built — use Tools → Spelling (wordlists). No cloud Editor AI.', true);
    if (typeof handlers['tools.spelling'] === 'function') {
      // offer path
    }
  }

  // --- DI-20 Macros / Add-ins / OOXML ---
  async function macrosAddinsOoxml() {
    const pick = await EraOfficeShell.chooseOption({
      title: 'Advanced (Epic honesty)',
      message: 'No VBA / add-in store / VML engines in ERA Docs',
      options: [
        { value: 'macros', label: 'Macros / VBA / UNO' },
        { value: 'addins', label: 'Add-ins store' },
        { value: 'ooxml', label: 'Complex OOXML (controls, VML…)' },
      ],
      value: 'macros',
    });
    if (pick == null) return;
    if (pick === 'macros')
      setAuthStatus('Macros/VBA/UNO: out of scope — no macro runtime in Docs (air-gap)', true);
    else if (pick === 'addins')
      setAuthStatus('Add-ins store: not available — contour has no external add-in marketplace', true);
    else
      setAuthStatus(
        'Complex OOXML (controls/VML): import may drop as legacy — see banner; no VML/controls engine',
        true
      );
  }

  function applyWaveIStyles() {
    document.querySelectorAll('.doc-block').forEach((el) => {
      const id = el.dataset.blockId;
      const block = (docState.blocks || []).find((b) => b.id === id);
      if (!block) return;
      if (block.style_name === 'math') el.classList.add('era-math');
      if (block.style_name && block.style_name.indexOf('shape_') === 0) el.classList.add('era-shape');
      if (block.style_name === 'content_control') el.classList.add('era-content-control');
      if (block.style_name === 'chart_placeholder') el.classList.add('era-chart-ph');
      if (block.style_name === 'master_link') el.classList.add('era-master-link');
      if (block.border_css) {
        el.style.border = block.border_css;
        el.style.padding = el.style.padding || '0.35rem 0.5rem';
      }
      if (block.shading) el.style.background = block.shading;
    });
    if (splitOn) refreshSplit();
    if (viewMode === 'outline') setViewMode('outline');
  }

  const _rb = window.renderBlocks;
  if (typeof _rb === 'function') {
    window.renderBlocks = function () {
      _rb.apply(this, arguments);
      applyWaveIStyles();
    };
  }

  Object.assign(handlers, {
    'file.digitalSign': digitalSignature,
    'file.masterDocs': masterDocuments,
    'view.modes': chooseViewMode,
    'view.split': toggleSplit,
    'insert.chart': insertChart,
    'insert.crossRef': insertCrossRef,
    'insert.caption': insertCaption,
    'insert.citation': manageCitations,
    'insert.math': insertMath,
    'insert.shape': insertShape,
    'insert.field': insertField,
    'insert.contentControl': insertContentControl,
    'insert.ole': oleHonesty,
    'format.themes': applyTheme,
    'format.listDesigner': listDesigner,
    'tools.combine': combineRevisions,
    'tools.grammar': grammarHonesty,
    'tools.macros': macrosAddinsOoxml,
    'tools.addins': () => {
      setAuthStatus('Add-ins store: not available in contour', true);
    },
    'help.ooxml': () => {
      setAuthStatus('Complex OOXML: legacy features may drop on import — no VML/controls engine', true);
    },
  });

  try {
    const th = localStorage.getItem('era_docs_theme');
    if (th) document.body.classList.add('era-theme-' + th);
  } catch (_) {}

  document.addEventListener('era-doc-loaded', applyWaveIStyles);
  setTimeout(applyWaveIStyles, 600);
})();
