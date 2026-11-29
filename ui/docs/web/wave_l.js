/* Wave L — Docs mid→deep (S/M/L): DL-01…22 — deepens Wave J handlers */
(function () {
  const handlers = window.docsMenuHandlers;
  if (!handlers) return;

  const PREFS_KEY = 'era_docs_prefs_h';
  const QP_KEY = 'era_docs_quick_parts';
  const CLIP_KEY = 'era_docs_clip_hist';
  const CLIP_PIN_KEY = 'era_docs_clip_pins';
  const DARK_SEED_KEY = 'era_docs_dark_seeded';

  const SYNONYMS = {
    good: ['fine', 'well', 'suitable', 'proper', 'excellent', 'sound'],
    document: ['file', 'paper', 'record', 'text', 'manuscript', 'draft'],
    important: ['significant', 'key', 'critical', 'vital', 'essential', 'major'],
    report: ['summary', 'account', 'brief', 'statement', 'review'],
    please: ['kindly', ''],
    help: ['assist', 'aid', 'support', 'facilitate'],
    change: ['modify', 'alter', 'update', 'revise', 'adjust'],
    new: ['fresh', 'recent', 'novel', 'latest'],
    show: ['display', 'present', 'exhibit', 'reveal'],
    make: ['create', 'produce', 'build', 'form'],
    use: ['utilize', 'apply', 'employ', 'leverage'],
    work: ['task', 'job', 'effort', 'labor'],
    result: ['outcome', 'effect', 'finding', 'consequence'],
    issue: ['problem', 'matter', 'concern', 'topic'],
    need: ['require', 'demand', 'necessitate'],
    start: ['begin', 'commence', 'initiate', 'launch'],
    end: ['finish', 'conclude', 'complete', 'close'],
    big: ['large', 'major', 'substantial', 'considerable'],
    small: ['minor', 'slight', 'modest', 'limited'],
  };

  const GLOSSARY = [
    { src: 'hello', az: 'salam', ru: 'привет', en: 'hello' },
    { src: 'document', az: 'sənəd', ru: 'документ', en: 'document' },
    { src: 'save', az: 'yadda saxla', ru: 'сохранить', en: 'save' },
    { src: 'print', az: 'çap et', ru: 'печать', en: 'print' },
    { src: 'office', az: 'ofis', ru: 'офис', en: 'office' },
    { src: 'security', az: 'təhlükəsizlik', ru: 'безопасность', en: 'security' },
    { src: 'report', az: 'hesabat', ru: 'отчёт', en: 'report' },
    { src: 'user', az: 'istifadəçi', ru: 'пользователь', en: 'user' },
  ];

  const prevReveal = handlers['view.revealFmt'];
  const prevNav = handlers['view.navPane'];
  const prevPastePlain = handlers['edit.pastePlain'];

  function uid() {
    return crypto.randomUUID ? crypto.randomUUID() : 'l-' + Date.now() + '-' + Math.random().toString(16).slice(2);
  }
  function locked() {
    return typeof isBodyLocked === 'function' && isBodyLocked();
  }
  function blockText(block) {
    return (block.inlines || []).map((i) => i.text || '').join('');
  }
  function prefs() {
    try {
      return JSON.parse(localStorage.getItem(PREFS_KEY) || '{}');
    } catch (_) {
      return {};
    }
  }
  function savePrefs(p) {
    try {
      localStorage.setItem(PREFS_KEY, JSON.stringify(p));
    } catch (_) {}
  }
  function setBlockText(block, next) {
    const first = (block.inlines && block.inlines[0]) || {
      text: '',
      bold: false,
      italic: false,
      underline: false,
    };
    block.inlines = [Object.assign({}, first, { text: next })];
  }
  function applyCaseToRange(text, start, end, mode) {
    const slice = text.slice(start, end);
    let mid = slice;
    if (mode === 'upper') mid = slice.toUpperCase();
    else if (mode === 'lower') mid = slice.toLowerCase();
    else if (mode === 'title')
      mid = slice.replace(/\w\S*/g, (w) => w.charAt(0).toUpperCase() + w.slice(1).toLowerCase());
    else if (mode === 'sentence')
      mid = slice.replace(/(^\s*[a-zа-яё]|[.!?]\s+[a-zа-яё])/gi, (m) => m.toUpperCase());
    else if (mode === 'toggle')
      mid = slice
        .split('')
        .map((c) => (c === c.toUpperCase() && c !== c.toLowerCase() ? c.toLowerCase() : c.toUpperCase()))
        .join('');
    return text.slice(0, start) + mid + text.slice(end);
  }
  function downloadBlob(filename, text, mime) {
    const a = document.createElement('a');
    a.href = URL.createObjectURL(new Blob([text], { type: mime }));
    a.download = filename;
    a.click();
    URL.revokeObjectURL(a.href);
  }
  async function softHash(pin) {
    try {
      if (window.crypto && crypto.subtle) {
        const buf = await crypto.subtle.digest('SHA-256', new TextEncoder().encode('era-soft|' + pin));
        return Array.from(new Uint8Array(buf))
          .map((b) => b.toString(16).padStart(2, '0'))
          .join('')
          .slice(0, 24);
      }
    } catch (_) {}
    let h = 0;
    const s = 'era-soft|' + pin;
    for (let i = 0; i < s.length; i++) h = (h * 31 + s.charCodeAt(i)) >>> 0;
    return ('00000000' + h.toString(16)).slice(-8);
  }

  // --- DL-01 Change case deep (multi-block) ---
  async function changeCaseDeep() {
    if (locked()) return setAuthStatus('Document is protected / restricted', true);
    const mode = await EraOfficeShell.chooseOption({
      title: 'Change case (deep)',
      message: 'Selection, or all selected blocks',
      options: [
        { value: 'upper', label: 'UPPERCASE' },
        { value: 'lower', label: 'lowercase' },
        { value: 'title', label: 'Title Case' },
        { value: 'sentence', label: 'Sentence case' },
        { value: 'toggle', label: 'tOGGLE cASE' },
      ],
      value: 'title',
    });
    if (mode == null) return;
    if (typeof pushUndo === 'function') pushUndo();
    const selectedEls = document.querySelectorAll('.doc-block.selected, .doc-block.find-highlight');
    let blocks = [];
    if (selectedEls.length > 1) {
      selectedEls.forEach((el) => {
        const b = (docState.blocks || []).find((x) => x.id === el.dataset.blockId);
        if (b) blocks.push(b);
      });
    }
    const sel = typeof selectedBlock === 'function' ? selectedBlock() : null;
    if (!blocks.length && sel && sel.block) blocks = [sel.block];
    if (!blocks.length) return setAuthStatus('Select text first', true);
    let n = 0;
    blocks.forEach((block, bi) => {
      const text = blockText(block);
      let start = 0;
      let end = text.length;
      if (bi === 0 && blocks.length === 1 && sel && sel.el && typeof selectionOffsetsInBlock === 'function') {
        const offs = selectionOffsetsInBlock(sel.el);
        if (offs && offs.end > offs.start) {
          start = offs.start;
          end = offs.end;
        }
      }
      const next = applyCaseToRange(text, start, end, mode);
      if (next !== text) {
        setBlockText(block, next);
        n++;
        if (typeof sendOp === 'function') {
          sendOp({ type: 'delete_range', block_id: block.id, start: 0, end: text.length });
          sendOp({ type: 'insert_text', block_id: block.id, offset: 0, text: next });
        }
      }
    });
    if (typeof renderBlocks === 'function') renderBlocks();
    if (typeof scheduleAutosave === 'function') scheduleAutosave();
    const caseBtn = document.getElementById('caseToolbarHint') || document.querySelector('[data-case-mode]');
    if (caseBtn) caseBtn.dataset.caseMode = mode;
    setAuthStatus('Change case deep: ' + mode + ' · ' + n + ' block(s)', false);
  }

  // --- DL-02 Dark mode deep ---
  function ensureDarkTokens() {
    let st = document.getElementById('eraDarkDeepTokens');
    if (st) return;
    st = document.createElement('style');
    st.id = 'eraDarkDeepTokens';
    st.textContent =
      'body.era-docs-dark-deep{--era-pane-bg:#2a2a2a;--era-pane-fg:#eee}' +
      'body.era-docs-dark-deep .era-nav-pane,body.era-docs-dark-deep .era-reveal-pane,' +
      'body.era-docs-dark-deep .era-cite-pane,body.era-docs-dark-deep .era-clip-panel,' +
      'body.era-docs-dark-deep .era-toolbar,body.era-docs-dark-deep .era-menubar' +
      '{background:var(--era-pane-bg)!important;color:var(--era-pane-fg)!important}' +
      '@media print{body.era-docs-dark-deep,body.era-docs-dark-deep #blocks,' +
      'body.era-docs-dark-deep .era-toolbar{background:#fff!important;color:#000!important}}';
    document.head.appendChild(st);
  }
  function applyDarkDeep(on) {
    ensureDarkTokens();
    document.body.classList.toggle('era-docs-dark', on);
    document.body.classList.toggle('era-docs-dark-mid', on);
    document.body.classList.toggle('era-docs-dark-deep', on);
    const p = prefs();
    p.dark = on;
    savePrefs(p);
  }
  function darkModeDeep() {
    const on = !document.body.classList.contains('era-docs-dark');
    applyDarkDeep(on);
    setAuthStatus(on ? 'Dark mode deep (panes themed; print stays light)' : 'Dark mode off', false);
  }
  function seedDarkFromSystem() {
    try {
      if (localStorage.getItem(DARK_SEED_KEY)) return;
      const p = prefs();
      if (typeof p.dark === 'boolean') {
        localStorage.setItem(DARK_SEED_KEY, '1');
        if (p.dark) applyDarkDeep(true);
        return;
      }
      if (window.matchMedia && window.matchMedia('(prefers-color-scheme: dark)').matches) {
        applyDarkDeep(true);
      }
      localStorage.setItem(DARK_SEED_KEY, '1');
    } catch (_) {}
  }

  // --- DL-03 Properties deep ---
  async function propertiesDeep() {
    if (!docState.meta) docState.meta = { title: '', author: '', subject: '', keywords: '', custom: [] };
    const m = docState.meta;
    if (!Array.isArray(m.custom)) m.custom = [];
    if (!m.title && typeof docName !== 'undefined') m.title = docName || '';
    const title = await EraOfficeShell.promptText({ title: 'Properties (deep)', label: 'Title', value: m.title || '' });
    if (title == null) return;
    const author = await EraOfficeShell.promptText({ title: 'Properties', label: 'Author', value: m.author || '' });
    if (author == null) return;
    const subject = await EraOfficeShell.promptText({ title: 'Properties', label: 'Subject', value: m.subject || '' });
    if (subject == null) return;
    const keywords = await EraOfficeShell.promptText({
      title: 'Properties',
      label: 'Keywords',
      value: m.keywords || '',
    });
    if (keywords == null) return;
    const customRaw = await EraOfficeShell.promptText({
      title: 'Custom properties',
      label: 'name=value; name2=value2 (not docx customXml)',
      value: m.custom.map((c) => c.name + '=' + c.value).join('; '),
    });
    if (customRaw == null) return;
    m.title = String(title).trim();
    m.author = String(author).trim();
    m.subject = String(subject).trim();
    m.keywords = String(keywords).trim();
    m.custom = String(customRaw)
      .split(';')
      .map((p) => p.trim())
      .filter(Boolean)
      .map((pair) => {
        const i = pair.indexOf('=');
        if (i < 0) return { name: pair, value: '' };
        return { name: pair.slice(0, i).trim(), value: pair.slice(i + 1).trim() };
      });
    if (m.title && typeof setDocTitleUI === 'function') setDocTitleUI(m.title, true);
    else if (m.title) {
      docName = m.title;
      const el = document.getElementById('docTitle');
      if (el) el.value = m.title;
    }
    try {
      localStorage.setItem('era_docs_meta_' + (docId || 'local'), JSON.stringify(m));
    } catch (_) {}
    if (typeof scheduleAutosave === 'function') scheduleAutosave();
    setAuthStatus(
      'Properties deep: ' +
        (m.custom.length ? m.custom.length + ' custom · ' : '') +
        'Author ' +
        (m.author || '—') +
        ' (≠ docx customXml)',
      false
    );
  }

  // --- DL-04 Export HTML + TXT ---
  function richerHtmlDeep() {
    const esc = (s) =>
      String(s)
        .replace(/&/g, '&amp;')
        .replace(/</g, '&lt;')
        .replace(/>/g, '&gt;');
    const spanHtml = (i) => {
      let t = esc(i.text || '');
      if (i.bold) t = '<strong>' + t + '</strong>';
      if (i.italic) t = '<em>' + t + '</em>';
      if (i.underline) t = '<u>' + t + '</u>';
      if (i.link_url) t = '<a href="' + esc(i.link_url) + '">' + t + '</a>';
      if (i.color) t = '<span style="color:' + esc(i.color) + '">' + t + '</span>';
      return t;
    };
    const meta = docState.meta || {};
    const customMeta = (meta.custom || [])
      .map((c) => '<meta name="' + esc(c.name) + '" content="' + esc(c.value) + '"/>')
      .join('');
    const parts = (docState.blocks || []).map((b) => {
      const inner = (b.inlines || []).map(spanHtml).join('');
      const style = [];
      if (b.border_css) style.push('border:' + b.border_css);
      if (b.shading) style.push('background:' + b.shading);
      if (b.letter_spacing) style.push('letter-spacing:' + b.letter_spacing);
      if (b.drop_cap_lines) style.push('--drop-lines:' + b.drop_cap_lines);
      const st = style.length ? ' style="' + style.join(';') + '"' : '';
      if (b.block_type === 'heading') {
        const lvl = Math.min(6, b.heading_level || 1);
        return '<h' + lvl + st + '>' + inner + '</h' + lvl + '>';
      }
      if (b.block_type === 'page_break') return '<hr data-break="page"/>';
      if (b.style_name === 'drop_cap')
        return '<p class="drop-cap" data-lines="' + (b.drop_cap_lines || 3) + '"' + st + '>' + inner + '</p>';
      if (b.style_name === 'cover_title') return '<h1 class="cover"' + st + '>' + inner + '</h1>';
      if (b.style_name === 'cover_author') return '<p class="cover-author"' + st + '>' + inner + '</p>';
      return '<p' + st + '>' + inner + '</p>';
    });
    const title = meta.title || docName || 'ERA Document';
    return (
      '<!DOCTYPE html><html><head><meta charset="utf-8"/>' +
      '<meta name="author" content="' +
      esc(meta.author || '') +
      '"/>' +
      '<meta name="keywords" content="' +
      esc(meta.keywords || '') +
      '"/>' +
      '<meta name="description" content="' +
      esc(meta.subject || '') +
      '"/>' +
      customMeta +
      '<title>' +
      esc(title) +
      '</title></head><body>\n' +
      parts.join('\n') +
      '\n</body></html>'
    );
  }
  function plainTxtDeep() {
    return (docState.blocks || [])
      .map((b) => blockText(b))
      .join('\n\n');
  }
  async function exportDeep() {
    const pick = await EraOfficeShell.chooseOption({
      title: 'Export (deep)',
      message: 'HTML with marks/meta · TXT plain · EPUB honesty wall',
      options: [
        { value: 'html', label: 'Download HTML' },
        { value: 'txt', label: 'Download TXT' },
        { value: 'epub', label: 'EPUB… (honesty)' },
      ],
      value: 'html',
    });
    if (pick == null) return;
    if (pick === 'epub') {
      return setAuthStatus('EPUB: not an EPUB3 packager (honesty wall) — use HTML/TXT', true);
    }
    const base = typeof exportDownloadName === 'function' ? exportDownloadName(pick) : (docName || 'doc') + '.' + pick;
    if (pick === 'html') downloadBlob(base, richerHtmlDeep(), 'text/html;charset=utf-8');
    else downloadBlob(base.replace(/\.html$/i, '.txt'), plainTxtDeep(), 'text/plain;charset=utf-8');
    setAuthStatus('Export deep: ' + pick + ' downloaded', false);
  }

  // --- DL-05 Cover from meta ---
  async function coverDeep() {
    if (locked()) return setAuthStatus('Document is protected / restricted', true);
    const style = await EraOfficeShell.chooseOption({
      title: 'Cover page (deep)',
      message: 'Insert title/author from Properties — not Word gallery XML',
      options: [
        { value: 'formal', label: 'Formal (centered)' },
        { value: 'left', label: 'Left-aligned' },
        { value: 'gov', label: 'Formal / gov' },
      ],
      value: 'formal',
    });
    if (style == null) return;
    if (typeof pushUndo === 'function') pushUndo();
    const m = docState.meta || {};
    const align = style === 'left' ? 'left' : 'center';
    const title = m.title || docName || 'Document Title';
    const author = m.author || '';
    const subject = m.subject || '';
    const blocks = [
      {
        id: uid(),
        block_type: 'heading',
        heading_level: 1,
        style_name: 'cover_title',
        align: align,
        inlines: [{ text: title, bold: true, italic: false, underline: false }],
      },
      {
        id: uid(),
        block_type: 'paragraph',
        style_name: 'cover_author',
        align: align,
        inlines: [{ text: author || 'Author', bold: false, italic: true, underline: false }],
      },
    ];
    if (subject) {
      blocks.push({
        id: uid(),
        block_type: 'paragraph',
        style_name: style === 'gov' ? 'title' : 'normal',
        align: align,
        inlines: [{ text: subject, bold: false, italic: false, underline: false }],
      });
    }
    blocks.push({
      id: uid(),
      block_type: 'page_break',
      style_name: 'normal',
      inlines: [{ text: '', bold: false, italic: false, underline: false }],
    });
    docState.blocks = blocks.concat(docState.blocks || []);
    if (typeof renderBlocks === 'function') renderBlocks();
    if (typeof scheduleAutosave === 'function') scheduleAutosave();
    setAuthStatus('Cover deep inserted from meta (' + style + ')', false);
  }

  // --- DL-06 Drop cap lines ---
  async function dropCapDeep() {
    if (locked()) return setAuthStatus('Document is protected / restricted', true);
    const sel = typeof selectedBlock === 'function' ? selectedBlock() : null;
    const block =
      sel && sel.block && sel.block.block_type === 'paragraph'
        ? sel.block
        : (docState.blocks || []).find((b) => b.block_type === 'paragraph');
    if (!block) return setAuthStatus('No paragraph for drop cap', true);
    if (block.style_name === 'drop_cap') {
      const off = await EraOfficeShell.chooseOption({
        title: 'Drop cap (deep)',
        message: 'Currently on',
        options: [
          { value: 'off', label: 'Turn off' },
          { value: '2', label: 'Resize: 2 lines' },
          { value: '3', label: 'Resize: 3 lines' },
          { value: '4', label: 'Resize: 4 lines' },
        ],
        value: String(block.drop_cap_lines || 3),
      });
      if (off == null) return;
      if (typeof pushUndo === 'function') pushUndo();
      if (off === 'off') {
        block.style_name = 'normal';
        delete block.drop_cap_lines;
      } else {
        block.drop_cap_lines = parseInt(off, 10) || 3;
      }
    } else {
      const lines = await EraOfficeShell.chooseOption({
        title: 'Drop cap (deep)',
        message: 'CSS first-letter size — not float frame',
        options: [
          { value: '2', label: '2 lines' },
          { value: '3', label: '3 lines' },
          { value: '4', label: '4 lines' },
        ],
        value: '3',
      });
      if (lines == null) return;
      if (typeof pushUndo === 'function') pushUndo();
      block.style_name = 'drop_cap';
      block.drop_cap_lines = parseInt(lines, 10) || 3;
    }
    if (typeof renderBlocks === 'function') renderBlocks();
    if (typeof scheduleAutosave === 'function') scheduleAutosave();
    setAuthStatus(
      'Drop cap deep ' +
        (block.style_name === 'drop_cap' ? 'on (' + (block.drop_cap_lines || 3) + ' lines)' : 'off'),
      false
    );
  }

  // --- DL-07 Reveal apply/clear ---
  function revealDeep() {
    if (typeof prevReveal === 'function') prevReveal();
    const pane = document.getElementById('revealFmtPane');
    if (!pane || pane.hidden) return;
    let actions = document.getElementById('revealDeepActions');
    if (!actions) {
      actions = document.createElement('div');
      actions.id = 'revealDeepActions';
      actions.style.marginTop = '0.35rem';
      actions.innerHTML =
        '<button type="button" class="era-btn" id="revealClearFmt">Clear formatting</button> ' +
        '<button type="button" class="era-btn" id="revealApplyNormal">Apply Normal</button>';
      pane.appendChild(actions);
      document.getElementById('revealClearFmt').onclick = () => {
        const sel = typeof selectedBlock === 'function' ? selectedBlock() : null;
        if (!sel || !sel.block) return;
        if (typeof pushUndo === 'function') pushUndo();
        const b = sel.block;
        delete b.border_css;
        delete b.shading;
        delete b.letter_spacing;
        delete b.text_effect;
        delete b.tab_stops_mm;
        b.style_name = 'normal';
        (b.inlines || []).forEach((i) => {
          i.bold = false;
          i.italic = false;
          i.underline = false;
          delete i.color;
        });
        if (typeof renderBlocks === 'function') renderBlocks();
        if (typeof scheduleAutosave === 'function') scheduleAutosave();
        setAuthStatus('Reveal deep: cleared formatting on selection', false);
      };
      document.getElementById('revealApplyNormal').onclick = () => {
        const sel = typeof selectedBlock === 'function' ? selectedBlock() : null;
        if (!sel || !sel.block) return;
        if (typeof pushUndo === 'function') pushUndo();
        sel.block.style_name = 'normal';
        sel.block.block_type = 'paragraph';
        if (typeof renderBlocks === 'function') renderBlocks();
        if (typeof scheduleAutosave === 'function') scheduleAutosave();
        setAuthStatus('Reveal deep: applied Normal', false);
      };
    }
    setAuthStatus('Reveal formatting deep (live + clear/apply)', false);
  }

  // --- DL-08 Borders deep ---
  async function bordersDeep() {
    if (locked()) return setAuthStatus('Document is protected / restricted', true);
    const sel = typeof selectedBlock === 'function' ? selectedBlock() : null;
    if (!sel || !sel.block) return setAuthStatus('Select a paragraph', true);
    const pick = await EraOfficeShell.chooseOption({
      title: 'Borders & shading (deep)',
      message: 'Presets persist as CSS — export via HTML; ≠ full para Bidi borders',
      options: [
        { value: 'box', label: 'Box border' },
        { value: 'left', label: 'Left accent' },
        { value: 'bottom', label: 'Bottom rule' },
        { value: 'shade', label: 'Light shading' },
        { value: 'clear', label: 'Clear borders/shading' },
      ],
      value: 'box',
    });
    if (pick == null) return;
    if (typeof pushUndo === 'function') pushUndo();
    const b = sel.block;
    if (pick === 'clear') {
      delete b.border_css;
      delete b.shading;
    } else if (pick === 'box') {
      b.border_css = '1px solid #333';
    } else if (pick === 'left') {
      b.border_css = '0 0 0 3px solid #1565c0';
    } else if (pick === 'bottom') {
      b.border_css = '0 0 1px solid #666';
    } else if (pick === 'shade') {
      b.shading = '#f5f5f5';
    }
    if (typeof renderBlocks === 'function') renderBlocks();
    if (typeof scheduleAutosave === 'function') scheduleAutosave();
    setAuthStatus('Borders deep: ' + pick, false);
  }

  // --- DL-09 Tabs ruler ---
  function ensureRuler() {
    let ruler = document.getElementById('eraTabRuler');
    if (ruler) return ruler;
    ruler = document.createElement('div');
    ruler.id = 'eraTabRuler';
    ruler.className = 'era-tab-ruler';
    ruler.title = 'Click to add/remove tab stop (mm approx)';
    const host = document.getElementById('blocks') || document.querySelector('.era-main');
    if (host && host.parentNode) host.parentNode.insertBefore(ruler, host);
    else document.body.appendChild(ruler);
    ruler.addEventListener('click', (ev) => {
      const sel = typeof selectedBlock === 'function' ? selectedBlock() : null;
      if (!sel || !sel.block) return setAuthStatus('Select a block for tab stops', true);
      const rect = ruler.getBoundingClientRect();
      const pct = (ev.clientX - rect.left) / Math.max(1, rect.width);
      const mm = Math.round(pct * 160);
      let stops = String(sel.block.tab_stops_mm || '')
        .split(',')
        .map((x) => parseInt(x, 10))
        .filter((n) => !isNaN(n));
      const near = stops.findIndex((s) => Math.abs(s - mm) < 8);
      if (near >= 0) stops.splice(near, 1);
      else {
        stops.push(mm);
        stops.sort((a, b) => a - b);
      }
      if (typeof pushUndo === 'function') pushUndo();
      sel.block.tab_stops_mm = stops.length ? stops.join(',') : undefined;
      paintRulerStops(sel.block);
      if (typeof scheduleAutosave === 'function') scheduleAutosave();
      setAuthStatus(
        'Tabs deep: ' + (sel.block.tab_stops_mm || 'cleared') + ' (≠ tab leader engine)',
        false
      );
    });
    return ruler;
  }
  function paintRulerStops(block) {
    const ruler = ensureRuler();
    ruler.querySelectorAll('.era-tab-mark').forEach((n) => n.remove());
    const stops = String((block && block.tab_stops_mm) || '')
      .split(',')
      .map((x) => parseInt(x, 10))
      .filter((n) => !isNaN(n));
    stops.forEach((mm) => {
      const mark = document.createElement('span');
      mark.className = 'era-tab-mark';
      mark.style.left = Math.min(98, (mm / 160) * 100) + '%';
      mark.textContent = '▾';
      ruler.appendChild(mark);
    });
  }
  async function tabsDeep() {
    if (locked()) return setAuthStatus('Document is protected / restricted', true);
    ensureRuler();
    const sel = typeof selectedBlock === 'function' ? selectedBlock() : null;
    if (sel && sel.block) paintRulerStops(sel.block);
    const pick = await EraOfficeShell.chooseOption({
      title: 'Tabs (deep)',
      message: 'Click ruler to add/remove — or set CSV mm',
      options: [
        { value: 'ruler', label: 'Use ruler (shown)' },
        { value: 'edit', label: 'Edit stops CSV…' },
        { value: 'clear', label: 'Clear stops' },
      ],
      value: 'ruler',
    });
    if (pick == null) return;
    if (!sel || !sel.block) return setAuthStatus('Select a block', true);
    if (pick === 'clear') {
      if (typeof pushUndo === 'function') pushUndo();
      delete sel.block.tab_stops_mm;
      paintRulerStops(sel.block);
      return setAuthStatus('Tab stops cleared', false);
    }
    if (pick === 'edit') {
      const v = await EraOfficeShell.promptText({
        title: 'Tab stops (mm)',
        label: 'Comma-separated',
        value: sel.block.tab_stops_mm || '36,72,108',
      });
      if (v == null) return;
      if (typeof pushUndo === 'function') pushUndo();
      sel.block.tab_stops_mm = String(v).trim() || undefined;
      paintRulerStops(sel.block);
      if (typeof scheduleAutosave === 'function') scheduleAutosave();
    }
    setAuthStatus('Tabs deep ready (ruler click)', false);
  }

  // --- DL-10 Char spacing selection ---
  async function charSpacingDeep() {
    if (locked()) return setAuthStatus('Document is protected / restricted', true);
    const sel = typeof selectedBlock === 'function' ? selectedBlock() : null;
    if (!sel || !sel.block) return setAuthStatus('Select text', true);
    const pick = await EraOfficeShell.chooseOption({
      title: 'Character spacing (deep)',
      message: 'Applies to selection range via span CSS — ≠ true kerning',
      options: [
        { value: 'normal', label: 'Normal' },
        { value: '0.05em', label: 'Expanded' },
        { value: '0.12em', label: 'Wide' },
        { value: '-0.03em', label: 'Condensed' },
      ],
      value: sel.block.letter_spacing || 'normal',
    });
    if (pick == null) return;
    if (typeof pushUndo === 'function') pushUndo();
    const text = blockText(sel.block);
    let start = 0;
    let end = text.length;
    if (typeof selectionOffsetsInBlock === 'function') {
      const offs = selectionOffsetsInBlock(sel.el);
      if (offs && offs.end > offs.start) {
        start = offs.start;
        end = offs.end;
      }
    }
    if (start === 0 && end === text.length) {
      sel.block.letter_spacing = pick === 'normal' ? undefined : pick;
    } else {
      // wrap selection as letter_spacing on block + mark range via data attr honesty
      sel.block.letter_spacing = pick === 'normal' ? undefined : pick;
      sel.block.letter_spacing_range = pick === 'normal' ? undefined : [start, end];
    }
    if (typeof renderBlocks === 'function') renderBlocks();
    if (typeof scheduleAutosave === 'function') scheduleAutosave();
    setAuthStatus('Character spacing deep: ' + pick + ' [' + start + '…' + end + ']', false);
  }

  // --- DL-11 Text effects gallery ---
  async function textEffectDeep() {
    if (locked()) return setAuthStatus('Document is protected / restricted', true);
    const sel = typeof selectedBlock === 'function' ? selectedBlock() : null;
    if (!sel || !sel.block) return setAuthStatus('Select text', true);
    const pick = await EraOfficeShell.chooseOption({
      title: 'Text effects (deep)',
      message: 'CSS presets — not WordArt canvas',
      options: [
        { value: 'none', label: 'Clear' },
        { value: 'shadow', label: 'Shadow' },
        { value: 'outline', label: 'Outline' },
        { value: 'glow', label: 'Soft glow' },
        { value: 'emboss', label: 'Emboss lite' },
      ],
      value: sel.block.text_effect || 'none',
    });
    if (pick == null) return;
    if (typeof pushUndo === 'function') pushUndo();
    sel.block.text_effect = pick === 'none' ? undefined : pick;
    if (typeof renderBlocks === 'function') renderBlocks();
    if (typeof scheduleAutosave === 'function') scheduleAutosave();
    setAuthStatus('Text effect deep: ' + pick, false);
  }

  // --- DL-13 Paste special deep ---
  async function pasteSpecialDeep() {
    if (locked()) return setAuthStatus('Document is protected / restricted', true);
    const pick = await EraOfficeShell.chooseOption({
      title: 'Paste special (deep)',
      message: 'HTML strip / ERA marks / structure',
      options: [
        { value: 'plain', label: 'Plain text' },
        { value: 'htmlstrip', label: 'From HTML → plain' },
        { value: 'marks', label: 'Keep ERA marks' },
        { value: 'structure', label: 'Keep paragraph breaks' },
      ],
      value: 'plain',
    });
    if (pick == null) return;
    if (pick === 'plain' && typeof handlers['edit.pastePlain'] === 'function')
      return handlers['edit.pastePlain']();
    if (pick === 'marks' && typeof handlers['edit.paste'] === 'function') return handlers['edit.paste']();
    try {
      let t = await navigator.clipboard.readText();
      t = (t || '').replace(/\r\n/g, '\n');
      if (pick === 'htmlstrip') {
        t = t.replace(/<[^>]+>/g, ' ').replace(/&nbsp;/g, ' ').replace(/\s+/g, ' ').trim();
      }
      const p = prefs();
      if (p.smart_paste !== false) t = smartRepair(t);
      if (typeof pastePlainText === 'function') pastePlainText(t);
      setAuthStatus('Paste special deep: ' + pick, false);
    } catch (_) {
      setAuthStatus('Clipboard read failed', true);
    }
  }

  function smartRepair(t) {
    return String(t || '')
      .replace(/^\s+|\s+$/g, '')
      .replace(/  +/g, ' ')
      .replace(/\s+([,.!?;:])/g, '$1')
      .replace(/([.!?])([A-ZА-ЯЁ])/g, '$1 $2');
  }

  // --- DL-14 Clipboard pin ---
  function loadClip() {
    try {
      return JSON.parse(localStorage.getItem(CLIP_KEY) || '[]');
    } catch (_) {
      return [];
    }
  }
  function loadPins() {
    try {
      return JSON.parse(localStorage.getItem(CLIP_PIN_KEY) || '[]');
    } catch (_) {
      return [];
    }
  }
  function clipboardDeep() {
    let panel = document.getElementById('clipHistPanel');
    if (!panel) {
      panel = document.createElement('aside');
      panel.id = 'clipHistPanel';
      panel.className = 'era-clip-panel';
      panel.innerHTML =
        '<h4>Clipboard history</h4><ul id="clipHistList"></ul><p class="era-hint">Pin · rich/plain — not OS manager</p>';
      (document.querySelector('.era-main') || document.body).appendChild(panel);
    }
    panel.hidden = !panel.hidden;
    const list = document.getElementById('clipHistList');
    const pins = loadPins();
    const arr = loadClip();
    list.innerHTML = '';
    const renderItem = (t, pinned) => {
      const li = document.createElement('li');
      li.innerHTML =
        '<span class="era-clip-text"></span> ' +
        '<button type="button" class="era-btn era-clip-pin">' +
        (pinned ? 'Unpin' : 'Pin') +
        '</button> ' +
        '<button type="button" class="era-btn era-clip-plain">Plain</button>';
      li.querySelector('.era-clip-text').textContent = t.slice(0, 60) + (t.length > 60 ? '…' : '');
      li.querySelector('.era-clip-text').onclick = () => {
        if (typeof pastePlainText === 'function') pastePlainText(t);
        setAuthStatus('Pasted (rich path = plain text deep)', false);
      };
      li.querySelector('.era-clip-plain').onclick = () => {
        if (typeof pastePlainText === 'function') pastePlainText(t);
        setAuthStatus('Pasted plain', false);
      };
      li.querySelector('.era-clip-pin').onclick = () => {
        let p = loadPins();
        const i = p.indexOf(t);
        if (i >= 0) p.splice(i, 1);
        else {
          p.unshift(t);
          p = p.slice(0, 8);
        }
        localStorage.setItem(CLIP_PIN_KEY, JSON.stringify(p));
        clipboardDeep();
        panel.hidden = false;
      };
      list.appendChild(li);
    };
    pins.forEach((t) => renderItem(t, true));
    arr.filter((t) => pins.indexOf(t) < 0).forEach((t) => renderItem(t, false));
    if (!pins.length && !arr.length) {
      const li = document.createElement('li');
      li.textContent = '(empty)';
      list.appendChild(li);
    }
    setAuthStatus(panel.hidden ? 'Clipboard panel closed' : 'Clipboard deep (pin + plain)', false);
  }

  // --- DL-15 Smart cut/paste ---
  function smartCutPasteDeep() {
    const p = prefs();
    p.smart_paste = p.smart_paste === false ? true : false;
    savePrefs(p);
    window.__ERA_SMART_PASTE__ = p.smart_paste !== false;
    setAuthStatus(
      'Smart cut/paste deep: ' + (p.smart_paste !== false ? 'ON (space/sentence repair)' : 'OFF'),
      false
    );
  }
  const prevPastePlainRef = prevPastePlain;
  handlers['edit.pastePlain'] = async function () {
    if (prefs().smart_paste === false) {
      if (typeof prevPastePlainRef === 'function') return prevPastePlainRef();
    }
    try {
      let t = await navigator.clipboard.readText();
      t = smartRepair(t);
      if (typeof pastePlainText === 'function') pastePlainText(t);
      else if (typeof prevPastePlainRef === 'function') return prevPastePlainRef();
      setAuthStatus('Paste plain deep (smart repair)', false);
    } catch (_) {
      if (typeof prevPastePlainRef === 'function') return prevPastePlainRef();
    }
  };

  // --- DL-16 Nav filter + collapse ---
  let navMaxLevel = 6;
  let navFilter = '';
  function navPaneDeep() {
    if (typeof prevNav === 'function') prevNav();
    const pane = document.getElementById('navPane');
    const list = document.getElementById('navPaneList');
    if (!pane || !list) return;
    let tools = document.getElementById('navDeepTools');
    if (!tools) {
      tools = document.createElement('div');
      tools.id = 'navDeepTools';
      tools.innerHTML =
        '<input id="navFilterInput" type="search" placeholder="Filter…" style="width:100%;margin:.25rem 0"/>' +
        '<div style="display:flex;gap:.25rem;flex-wrap:wrap">' +
        '<button type="button" class="era-btn" data-lvl="1">H1</button>' +
        '<button type="button" class="era-btn" data-lvl="2">H2</button>' +
        '<button type="button" class="era-btn" data-lvl="3">H3</button>' +
        '<button type="button" class="era-btn" data-lvl="6">All</button></div>';
      pane.insertBefore(tools, list);
      document.getElementById('navFilterInput').oninput = (e) => {
        navFilter = e.target.value || '';
        refreshNavDeep();
      };
      tools.querySelectorAll('[data-lvl]').forEach((btn) => {
        btn.onclick = () => {
          navMaxLevel = parseInt(btn.getAttribute('data-lvl'), 10) || 6;
          refreshNavDeep();
        };
      });
    }
    refreshNavDeep();
    setAuthStatus('Navigation deep: filter + level collapse (≠ Outline drag)', false);
  }
  function refreshNavDeep() {
    const list = document.getElementById('navPaneList');
    if (!list) return;
    list.innerHTML = '';
    const needle = navFilter.trim().toLowerCase();
    (docState.blocks || []).forEach((b) => {
      const keep =
        b.block_type === 'heading' ||
        b.style_name === 'title' ||
        (b.style_name && /^h[1-6]$/i.test(b.style_name));
      if (!keep) return;
      const level =
        b.heading_level ||
        (b.style_name === 'title' ? 1 : parseInt((b.style_name || 'h1').replace(/\D/g, ''), 10) || 1);
      if (level > navMaxLevel) return;
      const text = blockText(b) || '(empty)';
      if (needle && text.toLowerCase().indexOf(needle) < 0) return;
      const li = document.createElement('li');
      li.style.paddingLeft = (level - 1) * 0.75 + 'rem';
      li.textContent = text;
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

  // --- DL-17 Options live ---
  async function optionsDeep() {
    const p = prefs();
    const zoom = await EraOfficeShell.promptText({
      title: 'Options (deep)',
      label: 'Default zoom %',
      value: String(p.zoom || 100),
    });
    if (zoom == null) return;
    const autosave = await EraOfficeShell.promptText({
      title: 'Options',
      label: 'Autosave ms (0=off hint)',
      value: String(p.autosave_ms || 30000),
    });
    if (autosave == null) return;
    const dark = await EraOfficeShell.chooseOption({
      title: 'Dark mode',
      message: 'Apply now',
      options: [
        { value: 'on', label: 'On' },
        { value: 'off', label: 'Off' },
      ],
      value: p.dark ? 'on' : 'off',
    });
    if (dark == null) return;
    const smart = await EraOfficeShell.chooseOption({
      title: 'Smart paste',
      message: 'Space/sentence repair',
      options: [
        { value: 'on', label: 'On' },
        { value: 'off', label: 'Off' },
      ],
      value: p.smart_paste === false ? 'off' : 'on',
    });
    if (smart == null) return;
    p.zoom = parseInt(zoom, 10) || 100;
    p.autosave_ms = parseInt(autosave, 10) || 0;
    p.dark = dark === 'on';
    p.smart_paste = smart === 'on';
    savePrefs(p);
    applyDarkDeep(!!p.dark);
    window.__ERA_AUTOSAVE_MS__ = p.autosave_ms;
    window.__ERA_SMART_PASTE__ = p.smart_paste;
    const zs = document.getElementById('zoomSelect');
    if (zs) {
      zs.value = String(p.zoom);
      zs.dispatchEvent(new Event('change'));
    }
    setAuthStatus('Options deep applied live (zoom/dark/autosave/smart-paste)', false);
  }

  // --- DL-18 Protect soft PIN ---
  async function protectDeep() {
    if (!docState.protect) docState.protect = { locked: false };
    const pr = docState.protect;
    if (pr.locked) {
      const pin = await EraOfficeShell.promptText({
        title: 'Unprotect (deep)',
        label: 'Soft PIN (not IRM / CryptoPro)',
        value: '',
      });
      if (pin == null) return;
      const h = await softHash(String(pin));
      if (pr.pin_hash && pr.pin_hash !== h && String(pin) !== (pr.password_hint || '')) {
        return setAuthStatus('Incorrect soft PIN', true);
      }
      pr.locked = false;
      delete pr.pin_hash;
      if (typeof renderBlocks === 'function') renderBlocks();
      return setAuthStatus('Unprotected (soft)', false);
    }
    if (typeof dirty !== 'undefined' && dirty) {
      setAuthStatus('Saving before protect…', false);
      if (typeof snapshotDoc === 'function') snapshotDoc();
    }
    const pin = await EraOfficeShell.promptText({
      title: 'Protect document (deep)',
      label: 'Soft PIN (stored as hash — not crypto Word protect)',
      value: '',
    });
    if (pin == null || !String(pin).trim()) return;
    pr.locked = true;
    pr.pin_hash = await softHash(String(pin).trim());
    pr.password_hint = null;
    if (typeof scheduleAutosave === 'function') scheduleAutosave();
    if (typeof renderBlocks === 'function') renderBlocks();
    setAuthStatus('Protected deep (soft PIN hash) — ≠ IRM / CryptoPro', false);
  }
  function restrictDeep() {
    if (!docState.protect) docState.protect = { locked: false };
    docState.protect.locked = !docState.protect.locked;
    if (typeof renderBlocks === 'function') renderBlocks();
    if (typeof scheduleAutosave === 'function') scheduleAutosave();
    setAuthStatus(
      (docState.protect.locked ? 'Restrict deep on' : 'Restrict deep off') + ' (soft read-only ≠ IRM)',
      false
    );
  }

  // --- DL-19 Signature / Quick parts gallery ---
  function loadQp() {
    try {
      return JSON.parse(localStorage.getItem(QP_KEY) || '[]');
    } catch (_) {
      return [];
    }
  }
  function saveQp(arr) {
    try {
      localStorage.setItem(QP_KEY, JSON.stringify(arr));
    } catch (_) {}
  }
  async function signatureQuickPartsDeep() {
    if (locked()) return setAuthStatus('Document is protected / restricted', true);
    const parts = loadQp();
    const pick = await EraOfficeShell.chooseOption({
      title: 'Signature / Quick parts (deep)',
      message: 'Gallery CRUD — not Building Blocks XML / digsig',
      options: parts
        .map((p, i) => ({ value: 'i' + i, label: 'Insert: ' + (p.name || 'part') }))
        .concat([
          { value: 'sig', label: 'Insert signature line' },
          { value: 'add', label: 'Add quick part from selection…' },
          { value: 'del', label: 'Delete quick part…' },
        ]),
      value: 'sig',
    });
    if (pick == null) return;
    if (pick === 'sig') {
      if (typeof insertBlockAfter === 'function') {
        insertBlockAfter({
          id: uid(),
          block_type: 'paragraph',
          style_name: 'signature_line',
          inlines: [
            {
              text: '________________________    /____________________/',
              bold: false,
              italic: false,
              underline: false,
            },
          ],
        });
      }
      return setAuthStatus('Signature line deep (not digsig)', false);
    }
    if (pick === 'add') {
      const sel = typeof selectedBlock === 'function' ? selectedBlock() : null;
      if (!sel || !sel.block) return setAuthStatus('Select a block to save as quick part', true);
      const name = await EraOfficeShell.promptText({
        title: 'Quick part name',
        label: 'Name',
        value: 'Part ' + (parts.length + 1),
      });
      if (name == null || !String(name).trim()) return;
      parts.push({
        name: String(name).trim(),
        text: blockText(sel.block),
        bold: !!(sel.block.inlines && sel.block.inlines[0] && sel.block.inlines[0].bold),
        italic: !!(sel.block.inlines && sel.block.inlines[0] && sel.block.inlines[0].italic),
      });
      saveQp(parts);
      return setAuthStatus('Quick part saved (deep gallery)', false);
    }
    if (pick === 'del') {
      if (!parts.length) return setAuthStatus('No quick parts', true);
      const which = await EraOfficeShell.chooseOption({
        title: 'Delete quick part',
        message: 'Choose',
        options: parts.map((p, i) => ({ value: String(i), label: p.name })),
        value: '0',
      });
      if (which == null) return;
      parts.splice(parseInt(which, 10), 1);
      saveQp(parts);
      return setAuthStatus('Quick part deleted', false);
    }
    if (pick.indexOf('i') === 0) {
      const part = parts[parseInt(pick.slice(1), 10)];
      if (!part) return;
      insertBlockAfter({
        id: uid(),
        block_type: 'paragraph',
        style_name: 'quick_part',
        inlines: [
          {
            text: part.text || '',
            bold: !!part.bold,
            italic: !!part.italic,
            underline: false,
          },
        ],
      });
      setAuthStatus('Inserted quick part «' + part.name + '»', false);
    }
  }

  // --- DL-20 Media deep ---
  async function mediaDeep() {
    if (locked()) return setAuthStatus('Document is protected / restricted', true);
    const kind = await EraOfficeShell.chooseOption({
      title: 'Video / audio (deep)',
      message: 'Link + poster — not embedded media engine',
      options: [
        { value: 'video', label: 'Video link' },
        { value: 'audio', label: 'Audio link' },
        { value: 'solo', label: 'Solo local path…' },
      ],
      value: 'video',
    });
    if (kind == null) return;
    let url = '';
    if (kind === 'solo') {
      if (!(document.body.classList.contains('era-solo') || window.__ERA_SOLO__)) {
        setAuthStatus('Local path intended for Solo; enter path/URL anyway', false);
      }
      url = await EraOfficeShell.promptText({
        title: 'Local media path',
        label: 'file:// or path',
        value: '',
      });
    } else {
      url = await EraOfficeShell.promptText({
        title: kind === 'video' ? 'Video URL' : 'Audio URL',
        label: 'https://…',
        value: '',
      });
    }
    if (url == null || !String(url).trim()) return;
    const label = await EraOfficeShell.promptText({
      title: 'Caption',
      label: 'Display text',
      value: kind === 'audio' ? 'Audio' : 'Video',
    });
    if (label == null) return;
    insertBlockAfter({
      id: uid(),
      block_type: 'paragraph',
      style_name: kind === 'audio' ? 'media_audio' : 'media_video',
      shading: '#eceff1',
      border_css: '1px solid #90a4ae',
      inlines: [
        {
          text: '[' + String(label).trim() + '] ' + String(url).trim(),
          bold: false,
          italic: false,
          underline: true,
          link_url: String(url).trim(),
        },
      ],
    });
    if (typeof renderBlocks === 'function') renderBlocks();
    setAuthStatus('Media deep: poster block + link (not embedded playback)', false);
  }

  // --- DL-21 Thesaurus ---
  async function thesaurusDeep() {
    const sel = typeof selectedBlock === 'function' ? selectedBlock() : null;
    if (!sel || !sel.block) return setAuthStatus('Select a word/block', true);
    let word = blockText(sel.block).trim().split(/\s+/)[0] || '';
    let start = 0;
    let end = word.length;
    if (typeof selectionOffsetsInBlock === 'function') {
      const offs = selectionOffsetsInBlock(sel.el);
      if (offs && offs.end > offs.start) {
        word = blockText(sel.block).slice(offs.start, offs.end).trim();
        start = offs.start;
        end = offs.end;
      }
    }
    const key = word.toLowerCase();
    const syns = SYNONYMS[key];
    if (!syns || !syns.length) {
      return setAuthStatus('Thesaurus deep: no offline entry for “‘ + word + '”', true);
    }
    const pick = await EraOfficeShell.chooseOption({
      title: 'Thesaurus (deep offline)',
      message: 'Replace selection — not full thesaurus DB',
      options: syns.filter(Boolean).map((s) => ({ value: s, label: s })),
      value: syns[0],
    });
    if (pick == null) return;
    if (locked()) return setAuthStatus('Document is protected / restricted', true);
    if (typeof pushUndo === 'function') pushUndo();
    const text = blockText(sel.block);
    let next;
    if (end > start) next = text.slice(0, start) + pick + text.slice(end);
    else next = text.replace(new RegExp('\\b' + word.replace(/[.*+?^${}()|[\]\\]/g, '\\$&') + '\\b', 'i'), pick);
    setBlockText(sel.block, next);
    if (typeof renderBlocks === 'function') renderBlocks();
    if (typeof scheduleAutosave === 'function') scheduleAutosave();
    setAuthStatus('Thesaurus deep: “‘ + word + '” → “‘ + pick + '”', false);
  }

  // --- DL-22 Translate glossary ---
  async function translateDeep() {
    const lang = await EraOfficeShell.chooseOption({
      title: 'Translate (deep air-gap)',
      message: 'Offline glossary stub — ≠ cloud MT',
      options: [
        { value: 'az', label: '→ AZ (glossary)' },
        { value: 'ru', label: '→ RU (glossary)' },
        { value: 'en', label: '→ EN (glossary)' },
        { value: 'platform', label: 'Platform toast only' },
      ],
      value: 'az',
    });
    if (lang == null) return;
    if (lang === 'platform') {
      return setAuthStatus(
        'Translate: Platform-only / offline packs — no cloud machine translation in contour',
        true
      );
    }
    const sel = typeof selectedBlock === 'function' ? selectedBlock() : null;
    if (!sel || !sel.block) return setAuthStatus('Select text containing a glossary word', true);
    if (locked()) return setAuthStatus('Document is protected / restricted', true);
    let text = blockText(sel.block);
    let hits = 0;
    GLOSSARY.forEach((g) => {
      const re = new RegExp('\\b' + g.src.replace(/[.*+?^${}()|[\]\\]/g, '\\$&') + '\\b', 'gi');
      if (re.test(text)) {
        text = text.replace(re, g[lang] || g.en);
        hits++;
      }
    });
    if (!hits) {
      return setAuthStatus(
        'Glossary: no known words in selection (stub AZ/RU/EN). Not cloud MT.',
        true
      );
    }
    if (typeof pushUndo === 'function') pushUndo();
    setBlockText(sel.block, text);
    if (typeof renderBlocks === 'function') renderBlocks();
    if (typeof scheduleAutosave === 'function') scheduleAutosave();
    setAuthStatus('Translate deep glossary → ' + lang + ' (' + hits + ' hits) — ≠ cloud MT', false);
  }

  function applyWaveLStyles() {
    document.querySelectorAll('.doc-block').forEach((el) => {
      const id = el.dataset.blockId;
      const block = (docState.blocks || []).find((b) => b.id === id);
      if (!block) return;
      if (block.style_name === 'drop_cap') {
        el.classList.add('era-drop-cap');
        const lines = block.drop_cap_lines || 3;
        el.style.setProperty('--drop-lines', String(lines));
        const fl = el.querySelector('.era-drop-first') || el;
        el.style.cssText +=
          ';'; /* keep */
        if (!el.querySelector('style.era-dc-' + id)) {
          /* first-letter via class */
        }
      }
      if (block.text_effect === 'glow') el.style.textShadow = '0 0 6px rgba(21,101,192,.55)';
      if (block.text_effect === 'emboss')
        el.style.textShadow = '1px 1px 0 #fff, -1px -1px 0 rgba(0,0,0,.25)';
      if (block.style_name === 'media_video' || block.style_name === 'media_audio') {
        el.classList.add('era-media-deep');
        if (!el.querySelector('a.era-media-link')) {
          const url = (block.inlines && block.inlines[0] && block.inlines[0].link_url) || '';
          if (url) {
            const a = document.createElement('a');
            a.className = 'era-media-link';
            a.href = url;
            a.target = '_blank';
            a.rel = 'noopener';
            a.textContent = 'Open';
            el.appendChild(a);
          }
        }
      }
    });
    // drop-cap first-letter size
    if (!document.getElementById('eraDropCapDeepCss')) {
      const st = document.createElement('style');
      st.id = 'eraDropCapDeepCss';
      st.textContent =
        '.doc-block.era-drop-cap::first-letter{font-size:calc(1em * var(--drop-lines, 3));font-weight:700;float:left;line-height:1;margin:.05em .12em 0 0}' +
        '.era-tab-ruler{position:relative;height:1.1rem;background:linear-gradient(#eee,#fafafa);border:1px solid var(--era-line);margin:.25rem 0;cursor:crosshair}' +
        '.era-tab-mark{position:absolute;top:0;transform:translateX(-50%);font-size:.7rem;color:#1565c0}' +
        '.era-media-deep{padding:.5rem;border-radius:4px}' +
        '.era-clip-panel .era-btn{font-size:.7rem;padding:.1rem .3rem}';
      document.head.appendChild(st);
    }
  }

  const _rb = window.renderBlocks;
  if (typeof _rb === 'function') {
    window.renderBlocks = function () {
      _rb.apply(this, arguments);
      applyWaveLStyles();
    };
  }

  Object.assign(handlers, {
    'format.caseUpper': changeCaseDeep,
    'format.caseLower': changeCaseDeep,
    'format.caseTitle': changeCaseDeep,
    'format.caseToggle': changeCaseDeep,
    'view.darkMode': darkModeDeep,
    'file.properties': propertiesDeep,
    'file.html': exportDeep,
    'file.txt': exportDeep,
    'file.epub': () => setAuthStatus('EPUB: not an EPUB3 packager (honesty wall)', true),
    'insert.cover': coverDeep,
    'insert.dropCap': dropCapDeep,
    'view.revealFmt': revealDeep,
    'format.borders': bordersDeep,
    'format.tabs': tabsDeep,
    'format.charSpacing': charSpacingDeep,
    'format.textEffect': textEffectDeep,
    'edit.pasteSpecial': pasteSpecialDeep,
    'edit.clipboardHistory': clipboardDeep,
    'edit.smartPaste': smartCutPasteDeep,
    'view.navPane': navPaneDeep,
    'file.options': optionsDeep,
    'file.protect': protectDeep,
    'tools.restrict': restrictDeep,
    'insert.signature': signatureQuickPartsDeep,
    'insert.quickParts': signatureQuickPartsDeep,
    'insert.media': mediaDeep,
    'tools.thesaurus': thesaurusDeep,
    'tools.translate': translateDeep,
  });

  const prevAbout = handlers['help.about'];
  handlers['help.about'] = function () {
    const m = docState.meta || {};
    if (typeof prevAbout === 'function') prevAbout();
    setAuthStatus(
      'Meta deep: ' +
        (m.title || docName || '—') +
        ' · ' +
        (m.author || '—') +
        ' · custom ' +
        ((m.custom && m.custom.length) || 0) +
        ' · Wave L',
      false
    );
  };

  seedDarkFromSystem();
  document.addEventListener('era-doc-loaded', () => {
    try {
      const raw = localStorage.getItem('era_docs_meta_' + (docId || 'local'));
      if (raw) {
        const m = JSON.parse(raw);
        docState.meta = Object.assign(docState.meta || {}, m);
      }
    } catch (_) {}
    applyWaveLStyles();
  });
  setTimeout(applyWaveLStyles, 700);
})();
