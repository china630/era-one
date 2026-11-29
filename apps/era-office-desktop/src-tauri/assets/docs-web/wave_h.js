/* Wave H — Docs none→lite (S/M/L): DH-01…23 */
(function () {
  const handlers = window.docsMenuHandlers;
  if (!handlers) return;

  const CLIP_KEY = 'era_docs_clip_hist';
  const PREFS_KEY = 'era_docs_prefs_h';
  const SNIP_KEY = 'era_docs_quick_parts';
  let navPaneOn = false;
  let revealOn = false;
  let smartPaste = true;
  let sessionPw = '';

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

  function ensureMeta() {
    if (!docState.meta) docState.meta = { title: '', author: '', subject: '', keywords: '' };
    return docState.meta;
  }
  function ensureProtect() {
    if (!docState.protect) docState.protect = { locked: false, password_hint: null };
    return docState.protect;
  }

  function downloadBlob(blob, name) {
    const a = document.createElement('a');
    a.href = URL.createObjectURL(blob);
    a.download = name;
    a.click();
    URL.revokeObjectURL(a.href);
  }

  function plainFromBlocks() {
    return (docState.blocks || [])
      .filter((b) => b.block_type !== 'page_break' && b.block_type !== 'section_break')
      .map((b) => (b.inlines || []).map((i) => i.text || '').join(''))
      .join('\n');
  }

  function htmlFromBlocks() {
    const esc = (s) =>
      String(s)
        .replace(/&/g, '&amp;')
        .replace(/</g, '&lt;')
        .replace(/>/g, '&gt;');
    const parts = (docState.blocks || []).map((b) => {
      const t = esc((b.inlines || []).map((i) => i.text || '').join(''));
      if (b.block_type === 'heading') return '<h' + Math.min(6, b.heading_level || 1) + '>' + t + '</h' + Math.min(6, b.heading_level || 1) + '>';
      if (b.block_type === 'page_break') return '<hr data-break="page"/>';
      if (b.style_name === 'horizontal_line') return '<hr/>';
      return '<p>' + t + '</p>';
    });
    const title = (docState.meta && docState.meta.title) || docName || 'ERA Document';
    return (
      '<!DOCTYPE html><html><head><meta charset="utf-8"/><title>' +
      esc(title) +
      '</title></head><body>\n' +
      parts.join('\n') +
      '\n</body></html>'
    );
  }

  function uid() {
    return crypto.randomUUID ? crypto.randomUUID() : 'h-' + Date.now() + '-' + Math.random().toString(16).slice(2);
  }

  function transformCase(mode) {
    if (typeof isBodyLocked === 'function' && isBodyLocked()) return setAuthStatus('Document is protected / restricted', true);
    const sel = typeof selectedBlock === 'function' ? selectedBlock() : null;
    if (!sel || !sel.block) return setAuthStatus('Select a block first', true);
    const text = (sel.block.inlines || []).map((i) => i.text || '').join('');
    if (!text) return setAuthStatus('Nothing to change', true);
    let next = text;
    if (mode === 'upper') next = text.toUpperCase();
    else if (mode === 'lower') next = text.toLowerCase();
    else if (mode === 'title')
      next = text.replace(/\w\S*/g, (w) => w.charAt(0).toUpperCase() + w.slice(1).toLowerCase());
    else if (mode === 'toggle')
      next = text
        .split('')
        .map((c) => (c === c.toUpperCase() ? c.toLowerCase() : c.toUpperCase()))
        .join('');
    if (typeof pushUndo === 'function') pushUndo();
    const first = (sel.block.inlines && sel.block.inlines[0]) || { text: '', bold: false, italic: false, underline: false };
    sel.block.inlines = [Object.assign({}, first, { text: next })];
    if (typeof sendOp === 'function') {
      sendOp({ type: 'delete_range', block_id: sel.block.id, start: 0, end: text.length });
      sendOp({ type: 'insert_text', block_id: sel.block.id, offset: 0, text: next });
    }
    if (typeof renderBlocks === 'function') renderBlocks();
    if (typeof scheduleAutosave === 'function') scheduleAutosave();
    setAuthStatus('Change case: ' + mode, false);
  }

  function applyDarkMode(on) {
    document.body.classList.toggle('era-docs-dark', !!on);
    const p = prefs();
    p.dark = !!on;
    savePrefs(p);
    setAuthStatus(on ? 'Dark mode editor on (chrome CSS)' : 'Dark mode off', false);
  }

  async function openProperties() {
    const m = ensureMeta();
    if (!m.title && typeof docName !== 'undefined') m.title = docName || '';
    const title = await EraOfficeShell.promptText({ title: 'Properties', label: 'Title', value: m.title || '' });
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
    m.title = String(title).trim();
    m.author = String(author).trim();
    m.subject = String(subject).trim();
    m.keywords = String(keywords).trim();
    if (m.title && typeof setDocTitleUI === 'function') setDocTitleUI(m.title, true);
    else if (m.title) {
      docName = m.title;
      const el = document.getElementById('docTitle');
      if (el) el.value = m.title;
    }
    if (typeof scheduleAutosave === 'function') scheduleAutosave();
    setAuthStatus('Properties saved (lite meta — not Word custom XML)', false);
  }

  function exportTxt() {
    const name = typeof exportDownloadName === 'function' ? exportDownloadName('txt') : (docName || 'doc') + '.txt';
    downloadBlob(new Blob([plainFromBlocks()], { type: 'text/plain;charset=utf-8' }), name);
    setAuthStatus('TXT export ready', false);
  }
  function exportHtml() {
    const name = typeof exportDownloadName === 'function' ? exportDownloadName('html') : (docName || 'doc') + '.html';
    downloadBlob(new Blob([htmlFromBlocks()], { type: 'text/html;charset=utf-8' }), name);
    setAuthStatus('HTML lite export ready (not EPUB3)', false);
  }
  function exportEpubHonesty() {
    setAuthStatus('EPUB: not yet (Wave H lite — use TXT/HTML). Full EPUB3 out of scope.', true);
  }

  function insertCoverPage() {
    if (isBodyLocked()) return setAuthStatus('Document is protected / restricted', true);
    const today = new Date().toISOString().slice(0, 10);
    const meta = ensureMeta();
    const title = meta.title || docName || 'Document title';
    const blocks = [
      {
        id: uid(),
        block_type: 'heading',
        heading_level: 1,
        style_name: 'title',
        align: 'center',
        inlines: [{ text: title, bold: true, italic: false, underline: false }],
      },
      {
        id: uid(),
        block_type: 'paragraph',
        style_name: 'caption',
        align: 'center',
        inlines: [{ text: meta.author || 'Author', bold: false, italic: true, underline: false }],
      },
      {
        id: uid(),
        block_type: 'paragraph',
        align: 'center',
        inlines: [{ text: today, bold: false, italic: false, underline: false }],
      },
      {
        id: uid(),
        block_type: 'page_break',
        inlines: [{ text: '', bold: false, italic: false, underline: false }],
      },
    ];
    if (typeof pushUndo === 'function') pushUndo();
    docState.blocks = blocks.concat(docState.blocks || []);
    if (typeof renderBlocks === 'function') renderBlocks();
    if (typeof scheduleAutosave === 'function') scheduleAutosave();
    setAuthStatus('Cover page inserted (lite template — not Word gallery)', false);
  }

  function toggleDropCap() {
    if (isBodyLocked()) return setAuthStatus('Document is protected / restricted', true);
    const sel = selectedBlock();
    if (!sel || !sel.block) return setAuthStatus('Select a paragraph', true);
    if (typeof pushUndo === 'function') pushUndo();
    if (sel.block.style_name === 'drop_cap') sel.block.style_name = 'normal';
    else sel.block.style_name = 'drop_cap';
    if (typeof sendOp === 'function')
      sendOp({ type: 'set_block_format', block_id: sel.block.id, style_name: sel.block.style_name });
    if (typeof renderBlocks === 'function') renderBlocks();
    if (typeof scheduleAutosave === 'function') scheduleAutosave();
    setAuthStatus('Drop cap ' + (sel.block.style_name === 'drop_cap' ? 'on' : 'off') + ' (CSS first-letter)', false);
  }

  function toggleRevealPane() {
    revealOn = !revealOn;
    let pane = document.getElementById('revealFmtPane');
    if (!pane) {
      pane = document.createElement('aside');
      pane.id = 'revealFmtPane';
      pane.className = 'era-reveal-pane';
      pane.innerHTML = '<h4>Reveal formatting</h4><pre id="revealFmtBody"></pre><p class="era-hint">Read-only lite — not Word Reveal Formatting</p>';
      const main = document.querySelector('.era-main') || document.body;
      main.appendChild(pane);
    }
    pane.hidden = !revealOn;
    refreshReveal();
    setAuthStatus(revealOn ? 'Reveal formatting pane on' : 'Reveal formatting pane off', false);
  }

  function refreshReveal() {
    if (!revealOn) return;
    const body = document.getElementById('revealFmtBody');
    if (!body) return;
    const sel = selectedBlock();
    if (!sel || !sel.block) {
      body.textContent = '(no selection)';
      return;
    }
    const b = sel.block;
    const marks = (b.inlines || []).map((i) => ({
      text: (i.text || '').slice(0, 40),
      bold: !!i.bold,
      italic: !!i.italic,
      underline: !!i.underline,
      color: i.color || null,
      font: i.font_family || null,
      size: i.font_size_pt || null,
    }));
    body.textContent = JSON.stringify(
      {
        id: b.id,
        type: b.block_type,
        style: b.style_name,
        align: b.align,
        indent_mm: b.indent_mm,
        border_css: b.border_css,
        shading: b.shading,
        letter_spacing: b.letter_spacing,
        text_effect: b.text_effect,
        tab_stops_mm: b.tab_stops_mm,
        marks,
      },
      null,
      2
    );
  }

  async function setBorderShading() {
    if (isBodyLocked()) return setAuthStatus('Document is protected / restricted', true);
    const sel = selectedBlock();
    if (!sel || !sel.block) return setAuthStatus('Select a paragraph', true);
    const border = await EraOfficeShell.chooseOption({
      title: 'Borders & shading (lite)',
      message: 'Paragraph border',
      options: [
        { value: 'none', label: 'None' },
        { value: '1px solid #333', label: 'Thin box' },
        { value: '2px solid #1565c0', label: 'Blue box' },
        { value: '1px dashed #666', label: 'Dashed' },
      ],
      value: sel.block.border_css || 'none',
    });
    if (border == null) return;
    const shade = await EraOfficeShell.chooseOption({
      title: 'Shading',
      message: 'Background',
      options: [
        { value: 'none', label: 'None' },
        { value: '#fffde7', label: 'Cream' },
        { value: '#e3f2fd', label: 'Blue' },
        { value: '#fce4ec', label: 'Pink' },
      ],
      value: sel.block.shading || 'none',
    });
    if (shade == null) return;
    if (typeof pushUndo === 'function') pushUndo();
    sel.block.border_css = border === 'none' ? undefined : border;
    sel.block.shading = shade === 'none' ? undefined : shade;
    if (typeof renderBlocks === 'function') renderBlocks();
    if (typeof scheduleAutosave === 'function') scheduleAutosave();
    setAuthStatus('Borders/shading applied (CSS lite)', false);
  }

  async function setTabStops() {
    if (isBodyLocked()) return setAuthStatus('Document is protected / restricted', true);
    const sel = selectedBlock();
    if (!sel || !sel.block) return setAuthStatus('Select a paragraph', true);
    const v = await EraOfficeShell.promptText({
      title: 'Tab stops (lite)',
      label: 'Positions in mm (comma-separated)',
      value: sel.block.tab_stops_mm || '36,72,108',
    });
    if (v == null) return;
    if (typeof pushUndo === 'function') pushUndo();
    sel.block.tab_stops_mm = String(v).trim() || undefined;
    if (typeof renderBlocks === 'function') renderBlocks();
    if (typeof scheduleAutosave === 'function') scheduleAutosave();
    setAuthStatus('Tab stops set (lite — Tab inserts spaces toward next stop)', false);
  }

  async function setCharSpacing() {
    if (isBodyLocked()) return setAuthStatus('Document is protected / restricted', true);
    const sel = selectedBlock();
    if (!sel || !sel.block) return setAuthStatus('Select a paragraph', true);
    const pick = await EraOfficeShell.chooseOption({
      title: 'Character spacing',
      message: 'Letter-spacing (not kerning pairs)',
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
    sel.block.letter_spacing = pick === 'normal' ? undefined : pick;
    if (typeof renderBlocks === 'function') renderBlocks();
    if (typeof scheduleAutosave === 'function') scheduleAutosave();
    setAuthStatus('Character spacing: ' + pick, false);
  }

  async function setTextEffect() {
    if (isBodyLocked()) return setAuthStatus('Document is protected / restricted', true);
    const sel = selectedBlock();
    if (!sel || !sel.block) return setAuthStatus('Select a paragraph', true);
    const pick = await EraOfficeShell.chooseOption({
      title: 'Text effects (lite)',
      message: 'CSS effect — not DrawingML WordArt',
      options: [
        { value: 'none', label: 'None' },
        { value: 'shadow', label: 'Shadow' },
        { value: 'outline', label: 'Outline' },
      ],
      value: sel.block.text_effect || 'none',
    });
    if (pick == null) return;
    if (typeof pushUndo === 'function') pushUndo();
    sel.block.text_effect = pick === 'none' ? undefined : pick;
    if (typeof renderBlocks === 'function') renderBlocks();
    if (typeof scheduleAutosave === 'function') scheduleAutosave();
    setAuthStatus('Text effect: ' + pick, false);
  }

  function clipHist() {
    try {
      return JSON.parse(localStorage.getItem(CLIP_KEY) || '[]');
    } catch (_) {
      return [];
    }
  }
  function pushClip(text) {
    if (!text || !String(text).trim()) return;
    const arr = clipHist().filter((t) => t !== text);
    arr.unshift(String(text).slice(0, 2000));
    while (arr.length > 8) arr.pop();
    try {
      localStorage.setItem(CLIP_KEY, JSON.stringify(arr));
    } catch (_) {}
  }

  async function pasteSpecial() {
    if (isBodyLocked()) return setAuthStatus('Document is protected / restricted', true);
    const pick = await EraOfficeShell.chooseOption({
      title: 'Paste special (lite)',
      message: 'How to paste clipboard text',
      options: [
        { value: 'plain', label: 'Plain text' },
        { value: 'marks', label: 'Keep ERA marks (if available)' },
      ],
      value: 'plain',
    });
    if (pick == null) return;
    if (pick === 'plain' && typeof handlers['edit.pastePlain'] === 'function') return handlers['edit.pastePlain']();
    if (typeof handlers['edit.paste'] === 'function') return handlers['edit.paste']();
  }

  async function openClipboardHistory() {
    if (isBodyLocked()) return setAuthStatus('Document is protected / restricted', true);
    const arr = clipHist();
    if (!arr.length) return setAuthStatus('Clipboard history empty (session, max 8)', true);
    const pick = await EraOfficeShell.chooseOption({
      title: 'Clipboard history (session)',
      message: 'Not OS clipboard history',
      options: arr.map((t, i) => ({ value: String(i), label: t.slice(0, 60) + (t.length > 60 ? '…' : '') })),
      value: '0',
    });
    if (pick == null) return;
    const text = arr[parseInt(pick, 10)];
    if (!text) return;
    if (typeof pastePlainText === 'function') pastePlainText(text);
    else if (typeof insertBlockAfter === 'function')
      insertBlockAfter({
        id: uid(),
        block_type: 'paragraph',
        inlines: [{ text: text, bold: false, italic: false, underline: false }],
      });
    setAuthStatus('Pasted from session clipboard history', false);
  }

  function toggleNavPane() {
    navPaneOn = !navPaneOn;
    let pane = document.getElementById('navPane');
    if (!pane) {
      pane = document.createElement('aside');
      pane.id = 'navPane';
      pane.className = 'era-nav-pane';
      pane.innerHTML = '<h4>Navigation</h4><ul id="navPaneList"></ul><p class="era-hint">Headings only — not Outline/Draft modes</p>';
      const wrap = document.querySelector('.era-main') || document.body;
      wrap.insertBefore(pane, wrap.firstChild);
    }
    pane.hidden = !navPaneOn;
    refreshNavPane();
    setAuthStatus(navPaneOn ? 'Navigation pane on' : 'Navigation pane off', false);
  }

  function refreshNavPane() {
    const list = document.getElementById('navPaneList');
    if (!list || !navPaneOn) return;
    list.innerHTML = '';
    (docState.blocks || []).forEach((b) => {
      if (b.block_type !== 'heading' && !(b.style_name && /^h[1-6]$/i.test(b.style_name)) && b.style_name !== 'title')
        return;
      const li = document.createElement('li');
      const level = b.heading_level || (b.style_name === 'title' ? 1 : parseInt((b.style_name || 'h1').replace(/\D/g, ''), 10) || 1);
      li.style.paddingLeft = (level - 1) * 0.75 + 'rem';
      li.textContent = (b.inlines || []).map((i) => i.text || '').join('') || '(empty)';
      li.tabIndex = 0;
      li.onclick = () => {
        const el = blocksEl && blocksEl.querySelector('.doc-block[data-block-id="' + b.id + '"]');
        if (el) {
          el.scrollIntoView({ block: 'center' });
          el.classList.add('find-highlight');
          setTimeout(() => el.classList.remove('find-highlight'), 1000);
        }
      };
      list.appendChild(li);
    });
    if (!list.children.length) {
      const li = document.createElement('li');
      li.textContent = 'No headings';
      list.appendChild(li);
    }
  }

  async function openDeepOptions() {
    const p = prefs();
    const zoom = await EraOfficeShell.promptText({
      title: 'Options (lite)',
      label: 'Default zoom %',
      value: String(p.zoom || 100),
    });
    if (zoom == null) return;
    const auto = await EraOfficeShell.promptText({
      title: 'Options (lite)',
      label: 'Autosave debounce ms',
      value: String(p.autosave_ms || 800),
    });
    if (auto == null) return;
    const dark = await EraOfficeShell.chooseOption({
      title: 'Dark mode',
      message: 'Editor dark chrome',
      options: [
        { value: 'off', label: 'Off' },
        { value: 'on', label: 'On' },
      ],
      value: p.dark ? 'on' : 'off',
    });
    if (dark == null) return;
    const smart = await EraOfficeShell.chooseOption({
      title: 'Smart paste',
      message: 'Trim surrounding spaces on paste',
      options: [
        { value: 'on', label: 'On' },
        { value: 'off', label: 'Off' },
      ],
      value: smartPaste ? 'on' : 'off',
    });
    if (smart == null) return;
    p.zoom = parseInt(zoom, 10) || 100;
    p.autosave_ms = parseInt(auto, 10) || 800;
    p.dark = dark === 'on';
    p.smart_paste = smart === 'on';
    savePrefs(p);
    smartPaste = p.smart_paste !== false;
    applyDarkMode(p.dark);
    const zs = document.getElementById('zoomSelect');
    if (zs) {
      zs.value = String(p.zoom);
      zs.dispatchEvent(new Event('change'));
    }
    setAuthStatus('Options saved (focused prefs — not Word Options parity)', false);
  }

  function isBodyLocked() {
    const pr = docState.protect;
    return !!(pr && pr.locked);
  }
  window.isBodyLocked = isBodyLocked;

  function applyLockUi() {
    const locked = isBodyLocked();
    document.body.classList.toggle('era-docs-locked', locked);
    if (blocksEl) blocksEl.contentEditable = locked ? 'false' : 'true';
  }

  async function protectDocument() {
    const pr = ensureProtect();
    if (pr.locked) {
      const pw = await EraOfficeShell.promptText({
        title: 'Unprotect',
        label: 'Password (soft lock — not crypto)',
        value: '',
      });
      if (pw == null) return;
      if (sessionPw && String(pw) !== sessionPw) return setAuthStatus('Wrong password (soft)', true);
      pr.locked = false;
      applyLockUi();
      if (typeof scheduleAutosave === 'function') scheduleAutosave();
      setAuthStatus('Document unprotected (soft)', false);
      return;
    }
    const pw = await EraOfficeShell.promptText({
      title: 'Protect document (lite)',
      label: 'Set session password (soft lock ≠ Word IRM)',
      value: '',
    });
    if (pw == null || !String(pw).trim()) return;
    sessionPw = String(pw);
    pr.locked = true;
    pr.password_hint = 'set';
    applyLockUi();
    if (typeof scheduleAutosave === 'function') scheduleAutosave();
    setAuthStatus('Protected (soft read-only) — not crypto Word protect', false);
  }

  async function restrictEditing() {
    const pr = ensureProtect();
    pr.locked = !pr.locked;
    applyLockUi();
    if (typeof scheduleAutosave === 'function') scheduleAutosave();
    setAuthStatus(
      pr.locked ? 'Restrict editing on (soft read-only)' : 'Restrict editing off',
      false
    );
  }

  function insertSignatureLine() {
    if (isBodyLocked()) return setAuthStatus('Document is protected / restricted', true);
    if (typeof insertBlockAfter !== 'function') return;
    insertBlockAfter({
      id: uid(),
      block_type: 'paragraph',
      style_name: 'signature_line',
      inlines: [{ text: '________________________    /____________________/', bold: false, italic: false, underline: false }],
    });
    setAuthStatus('Signature line inserted (placeholder — not digital signature)', false);
  }

  function quickParts() {
    let builtins = [
      { id: 'sincerely', label: 'Sincerely closing', text: 'Sincerely,\n\n' },
      { id: 'confidential', label: 'Confidential notice', text: 'CONFIDENTIAL — for intended recipient only.\n' },
      { id: 'date', label: 'Today’s date', text: new Date().toLocaleDateString() + '\n' },
    ];
    try {
      const custom = JSON.parse(localStorage.getItem(SNIP_KEY) || '[]');
      builtins = builtins.concat(custom);
    } catch (_) {}
    return builtins;
  }

  async function insertQuickPart() {
    if (isBodyLocked()) return setAuthStatus('Document is protected / restricted', true);
    const parts = quickParts();
    const pick = await EraOfficeShell.chooseOption({
      title: 'Quick parts (lite)',
      message: 'Not Building Blocks gallery',
      options: parts
        .map((p) => ({ value: p.id, label: p.label }))
        .concat([{ value: '_save', label: 'Save selection as Quick Part…' }]),
      value: parts[0].id,
    });
    if (pick == null) return;
    if (pick === '_save') {
      const sel = selectedBlock();
      const text = sel ? (sel.block.inlines || []).map((i) => i.text || '').join('') : '';
      if (!text) return setAuthStatus('Select text to save', true);
      const label = await EraOfficeShell.promptText({ title: 'Quick Part name', label: 'Name', value: 'Snippet' });
      if (label == null || !String(label).trim()) return;
      let custom = [];
      try {
        custom = JSON.parse(localStorage.getItem(SNIP_KEY) || '[]');
      } catch (_) {}
      custom.push({ id: 'c-' + Date.now(), label: String(label).trim(), text: text });
      localStorage.setItem(SNIP_KEY, JSON.stringify(custom));
      setAuthStatus('Quick Part saved (session storage)', false);
      return;
    }
    const part = parts.find((p) => p.id === pick);
    if (!part) return;
    if (typeof pastePlainText === 'function') pastePlainText(part.text);
    else
      insertBlockAfter({
        id: uid(),
        block_type: 'paragraph',
        inlines: [{ text: part.text, bold: false, italic: false, underline: false }],
      });
    setAuthStatus('Quick Part inserted', false);
  }

  async function insertMediaPlaceholder() {
    if (isBodyLocked()) return setAuthStatus('Document is protected / restricted', true);
    const kind = await EraOfficeShell.chooseOption({
      title: 'Video / audio (lite)',
      message: 'Placeholder/link only — not a media pipeline',
      options: [
        { value: 'video', label: 'Video link' },
        { value: 'audio', label: 'Audio link' },
      ],
      value: 'video',
    });
    if (kind == null) return;
    const url = await EraOfficeShell.promptText({
      title: kind === 'video' ? 'Video URL' : 'Audio URL',
      label: 'URL or path',
      value: 'https://',
    });
    if (url == null || !String(url).trim()) return;
    insertBlockAfter({
      id: uid(),
      block_type: 'paragraph',
      style_name: kind === 'video' ? 'media_video' : 'media_audio',
      inlines: [
        {
          text: '[' + kind.toUpperCase() + '] ' + String(url).trim(),
          bold: false,
          italic: true,
          underline: false,
          link_url: String(url).trim(),
        },
      ],
    });
    setAuthStatus('Media placeholder inserted (not embedded playback)', false);
  }

  async function thesaurusTranslate() {
    const pick = await EraOfficeShell.chooseOption({
      title: 'Thesaurus / Translate',
      message: 'Air-gap: no cloud calls',
      options: [
        { value: 'thes', label: 'Thesaurus (offline stub)' },
        { value: 'tr', label: 'Translate…' },
      ],
      value: 'thes',
    });
    if (pick == null) return;
    const sel = selectedBlock();
    const word = sel ? (sel.block.inlines || []).map((i) => i.text || '').join('').split(/\s+/)[0] : '';
    if (pick === 'thes') {
      const stubs = {
        good: 'fine, well, suitable',
        document: 'file, paper, record',
        important: 'significant, key, critical',
      };
      const key = (word || '').toLowerCase();
      const syn = stubs[key] || '(no offline entry — stub dictionary only)';
      setAuthStatus('Thesaurus lite for “‘ + (word || '…') + '”: ' + syn, false);
      return;
    }
    if (document.body.classList.contains('era-solo') || window.__ERA_SOLO__) {
      setAuthStatus('Translate: Platform-only / offline — Solo has no cloud MT (air-gap)', true);
      return;
    }
    setAuthStatus(
      'Translate: no cloud MT in contour — use local glossaries / Platform offline packs when available',
      true
    );
  }

  function applyWaveHStyles() {
    document.querySelectorAll('.doc-block').forEach((el) => {
      const id = el.dataset.blockId;
      const block = (docState.blocks || []).find((b) => b.id === id);
      if (!block) return;
      if (block.style_name === 'drop_cap') el.classList.add('era-drop-cap');
      else el.classList.remove('era-drop-cap');
      if (block.style_name === 'signature_line') el.classList.add('era-signature-line');
      if (block.style_name === 'media_video' || block.style_name === 'media_audio') el.classList.add('era-media-ph');
      if (block.border_css) {
        el.style.border = block.border_css;
        el.style.padding = '0.35rem 0.5rem';
      }
      if (block.shading) el.style.background = block.shading;
      if (block.letter_spacing) el.style.letterSpacing = block.letter_spacing;
      if (block.text_effect === 'shadow') el.style.textShadow = '1px 1px 2px rgba(0,0,0,.35)';
      if (block.text_effect === 'outline') {
        el.style.webkitTextStroke = '0.5px #333';
        el.style.color = 'transparent';
      }
      if (block.tab_stops_mm) el.dataset.tabStops = block.tab_stops_mm;
    });
    refreshNavPane();
    refreshReveal();
    applyLockUi();
  }

  const _rb = window.renderBlocks;
  if (typeof _rb === 'function') {
    window.renderBlocks = function () {
      _rb.apply(this, arguments);
      applyWaveHStyles();
    };
  }

  // Smart paste wrap
  const prevPastePlain = handlers['edit.pastePlain'];
  handlers['edit.pastePlain'] = async function () {
    if (isBodyLocked()) return setAuthStatus('Document is protected / restricted', true);
    try {
      let t = await navigator.clipboard.readText();
      pushClip(t);
      if (smartPaste && t) t = t.replace(/^\s+|\s+$/g, '').replace(/  +/g, ' ');
      if (typeof pastePlainText === 'function') return pastePlainText(t);
    } catch (_) {}
    if (typeof prevPastePlain === 'function') return prevPastePlain();
  };
  const prevPaste = handlers['edit.paste'];
  handlers['edit.paste'] = async function () {
    if (isBodyLocked()) return setAuthStatus('Document is protected / restricted', true);
    try {
      const t = await navigator.clipboard.readText();
      pushClip(t);
    } catch (_) {}
    if (typeof prevPaste === 'function') return prevPaste();
  };
  const prevCopy = handlers['edit.copy'];
  handlers['edit.copy'] = async function () {
    if (typeof prevCopy === 'function') await prevCopy();
    try {
      const t = await navigator.clipboard.readText();
      pushClip(t);
    } catch (_) {}
  };

  // Tab → spaces toward next stop (lite)
  document.addEventListener(
    'keydown',
    (e) => {
      if (e.key !== 'Tab' || e.shiftKey || isBodyLocked()) return;
      const sel = selectedBlock();
      if (!sel || !sel.block || !sel.block.tab_stops_mm) return;
      const stops = String(sel.block.tab_stops_mm)
        .split(',')
        .map((x) => parseInt(x, 10))
        .filter((n) => !isNaN(n));
      if (!stops.length) return;
      e.preventDefault();
      const spaces = '        ';
      if (typeof sendOp === 'function') {
        const offs = typeof selectionOffsetsInBlock === 'function' ? selectionOffsetsInBlock(sel.el) : null;
        const offset = offs ? offs.start : (sel.block.inlines || []).map((i) => i.text || '').join('').length;
        sendOp({ type: 'insert_text', block_id: sel.block.id, offset: offset, text: spaces });
      }
      if (typeof renderBlocks === 'function') renderBlocks();
    },
    true
  );

  Object.assign(handlers, {
    'format.caseUpper': () => transformCase('upper'),
    'format.caseLower': () => transformCase('lower'),
    'format.caseTitle': () => transformCase('title'),
    'format.caseToggle': () => transformCase('toggle'),
    'view.darkMode': () => applyDarkMode(!document.body.classList.contains('era-docs-dark')),
    'view.navPane': toggleNavPane,
    'view.revealFmt': toggleRevealPane,
    'file.properties': openProperties,
    'file.txt': exportTxt,
    'file.html': exportHtml,
    'file.epub': exportEpubHonesty,
    'file.options': openDeepOptions,
    'file.protect': protectDocument,
    'insert.cover': insertCoverPage,
    'insert.dropCap': toggleDropCap,
    'insert.signature': insertSignatureLine,
    'insert.quickPart': insertQuickPart,
    'insert.media': insertMediaPlaceholder,
    'format.borders': setBorderShading,
    'format.tabs': setTabStops,
    'format.charSpacing': setCharSpacing,
    'format.textEffect': setTextEffect,
    'edit.pasteSpecial': pasteSpecial,
    'edit.clipboardHistory': openClipboardHistory,
    'edit.smartPaste': () => {
      smartPaste = !smartPaste;
      const p = prefs();
      p.smart_paste = smartPaste;
      savePrefs(p);
      setAuthStatus('Smart paste ' + (smartPaste ? 'on' : 'off') + ' (trim spaces)', false);
    },
    'tools.restrict': restrictEditing,
    'tools.thesaurus': thesaurusTranslate,
  });

  // Boot prefs
  const boot = prefs();
  if (boot.dark) applyDarkMode(true);
  if (boot.smart_paste === false) smartPaste = false;
  document.addEventListener('era-doc-loaded', () => {
    applyWaveHStyles();
    applyLockUi();
  });
  setTimeout(applyWaveHStyles, 500);
})();
