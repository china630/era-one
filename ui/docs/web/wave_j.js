/* Wave J — Docs lite→mid (S/M/L): DJ-01…22 — deepens Wave H handlers */
(function () {
  const handlers = window.docsMenuHandlers;
  if (!handlers) return;

  const SYNONYMS = {
    good: ['fine', 'well', 'suitable', 'proper'],
    document: ['file', 'paper', 'record', 'text'],
    important: ['significant', 'key', 'critical', 'vital'],
    report: ['summary', 'account', 'brief'],
    please: ['kindly', ''],
    help: ['assist', 'aid', 'support'],
    change: ['modify', 'alter', 'update'],
    new: ['fresh', 'recent', 'novel'],
  };

  function blockText(block) {
    return (block.inlines || []).map((i) => i.text || '').join('');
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

  // --- DJ-01 Change case (selection range) ---
  async function changeCaseMid() {
    if (typeof isBodyLocked === 'function' && isBodyLocked())
      return setAuthStatus('Document is protected / restricted', true);
    const sel = typeof selectedBlock === 'function' ? selectedBlock() : null;
    if (!sel || !sel.block) return setAuthStatus('Select text first', true);
    const mode = await EraOfficeShell.chooseOption({
      title: 'Change case (mid)',
      message: 'Applies to selection when present; else whole block',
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
    const next = applyCaseToRange(text, start, end, mode);
    if (next === text) return setAuthStatus('Nothing changed', false);
    if (typeof pushUndo === 'function') pushUndo();
    const first = (sel.block.inlines && sel.block.inlines[0]) || {
      text: '',
      bold: false,
      italic: false,
      underline: false,
    };
    sel.block.inlines = [Object.assign({}, first, { text: next })];
    if (typeof sendOp === 'function') {
      sendOp({ type: 'delete_range', block_id: sel.block.id, start: 0, end: text.length });
      sendOp({ type: 'insert_text', block_id: sel.block.id, offset: 0, text: next });
    }
    if (typeof renderBlocks === 'function') renderBlocks();
    if (typeof scheduleAutosave === 'function') scheduleAutosave();
    setAuthStatus('Change case mid: ' + mode + ' [' + start + '…' + end + ']', false);
  }

  // --- DJ-02 Dark mode mid ---
  function darkModeMid() {
    const on = !document.body.classList.contains('era-docs-dark');
    document.body.classList.toggle('era-docs-dark', on);
    document.body.classList.toggle('era-docs-dark-mid', on);
    try {
      const p = JSON.parse(localStorage.getItem('era_docs_prefs_h') || '{}');
      p.dark = on;
      localStorage.setItem('era_docs_prefs_h', JSON.stringify(p));
    } catch (_) {}
    // Print chrome: ensure print media not forced dark
    let st = document.getElementById('eraDarkPrintGuard');
    if (!st) {
      st = document.createElement('style');
      st.id = 'eraDarkPrintGuard';
      st.textContent =
        '@media print{body.era-docs-dark,body.era-docs-dark #blocks,body.era-docs-dark .era-toolbar{background:#fff!important;color:#000!important}}';
      document.head.appendChild(st);
    }
    setAuthStatus(on ? 'Dark mode mid (persist; print stays light)' : 'Dark mode off', false);
  }

  // --- DJ-03 Properties mid ---
  async function propertiesMid() {
    if (!docState.meta) docState.meta = { title: '', author: '', subject: '', keywords: '' };
    const m = docState.meta;
    if (!m.title && typeof docName !== 'undefined') m.title = docName || '';
    const title = await EraOfficeShell.promptText({ title: 'Properties (mid)', label: 'Title', value: m.title || '' });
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
    try {
      localStorage.setItem('era_docs_meta_' + (docId || 'local'), JSON.stringify(m));
    } catch (_) {}
    if (typeof scheduleAutosave === 'function') scheduleAutosave();
    setAuthStatus(
      'Properties mid saved (meta on doc + local) — not Word custom XML. Author: ' + (m.author || '—'),
      false
    );
  }

  function richerHtml() {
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
    const parts = (docState.blocks || []).map((b) => {
      const inner = (b.inlines || []).map(spanHtml).join('');
      const style = [];
      if (b.border_css) style.push('border:' + b.border_css);
      if (b.shading) style.push('background:' + b.shading);
      if (b.letter_spacing) style.push('letter-spacing:' + b.letter_spacing);
      const st = style.length ? ' style="' + style.join(';') + '"' : '';
      if (b.block_type === 'heading') {
        const lvl = Math.min(6, b.heading_level || 1);
        return '<h' + lvl + st + '>' + inner + '</h' + lvl + '>';
      }
      if (b.block_type === 'page_break') return '<hr data-break="page"/>';
      if (b.style_name === 'drop_cap') return '<p class="drop-cap"' + st + '>' + inner + '</p>';
      return '<p' + st + '>' + inner + '</p>';
    });
    const meta = docState.meta || {};
    const title = meta.title || docName || 'ERA Document';
    return (
      '<!DOCTYPE html><html><head><meta charset="utf-8"/>' +
      '<meta name="author" content="' +
      esc(meta.author || '') +
      '"/>' +
      '<meta name="keywords" content="' +
      esc(meta.keywords || '') +
      '"/>' +
      '<title>' +
      esc(title) +
      '</title></head><body>\n' +
      parts.join('\n') +
      '\n</body></html>'
    );
  }

  function exportHtmlMid() {
    const name = typeof exportDownloadName === 'function' ? exportDownloadName('html') : (docName || 'doc') + '.html';
    const a = document.createElement('a');
    a.href = URL.createObjectURL(new Blob([richerHtml()], { type: 'text/html;charset=utf-8' }));
    a.download = name;
    a.click();
    URL.revokeObjectURL(a.href);
    setAuthStatus('HTML mid export (marks/meta) — EPUB still not EPUB3', false);
  }

  // --- DJ-05 Cover options ---
  const prevCover = handlers['insert.cover'];
  async function coverMid() {
    if (typeof isBodyLocked === 'function' && isBodyLocked())
      return setAuthStatus('Document is protected / restricted', true);
    const style = await EraOfficeShell.chooseOption({
      title: 'Cover page (mid)',
      message: 'Template style — not Word gallery',
      options: [
        { value: 'formal', label: 'Formal (centered)' },
        { value: 'left', label: 'Left-aligned' },
        { value: 'gov', label: 'Formal / gov' },
      ],
      value: 'formal',
    });
    if (style == null) return;
    if (typeof prevCover === 'function') await prevCover();
    const align = style === 'left' ? 'left' : 'center';
    (docState.blocks || []).slice(0, 3).forEach((b) => {
      b.align = align;
      if (style === 'gov') b.style_name = b.style_name || 'title';
    });
    if (typeof renderBlocks === 'function') renderBlocks();
    setAuthStatus('Cover mid: ' + style, false);
  }

  const prevBorders = handlers['format.borders'];
  const prevTabs = handlers['format.tabs'];
  const prevCharSp = handlers['format.charSpacing'];
  const prevEffect = handlers['format.textEffect'];
  async function bordersMid() {
    if (typeof prevBorders === 'function') await prevBorders();
    setAuthStatus('Borders/shading mid (CSS persist on block; export via HTML mid)', false);
  }
  async function tabsMid() {
    if (typeof prevTabs === 'function') await prevTabs();
    setAuthStatus('Tabs mid — stops on block; Tab key jumps (Wave H) + ruler honesty', false);
  }
  async function charSpacingMid() {
    if (typeof prevCharSp === 'function') await prevCharSp();
    setAuthStatus('Character spacing mid on block (letter-spacing CSS)', false);
  }
  async function textEffectMid() {
    if (typeof prevEffect === 'function') await prevEffect();
    setAuthStatus('Text effects mid (shadow/outline CSS — not DrawingML)', false);
  }

  const prevProtect = handlers['file.protect'];
  const prevRestrict = handlers['tools.restrict'];
  const prevMedia = handlers['insert.media'];
  const prevNav = handlers['view.navPane'];
  const prevReveal = handlers['view.revealFmt'];
  const prevOptions = handlers['file.options'];
  const prevClip = handlers['edit.clipboardHistory'];
  const prevPasteSp = handlers['edit.pasteSpecial'];


  // --- DJ-06 Drop cap mid ---
  function dropCapMid() {
    if (typeof isBodyLocked === 'function' && isBodyLocked())
      return setAuthStatus('Document is protected / restricted', true);
    const sel = typeof selectedBlock === 'function' ? selectedBlock() : null;
    const block =
      sel && sel.block && sel.block.block_type === 'paragraph'
        ? sel.block
        : (docState.blocks || []).find((b) => b.block_type === 'paragraph');
    if (!block) return setAuthStatus('No paragraph for drop cap', true);
    if (typeof pushUndo === 'function') pushUndo();
    block.style_name = block.style_name === 'drop_cap' ? 'normal' : 'drop_cap';
    if (typeof renderBlocks === 'function') renderBlocks();
    if (typeof scheduleAutosave === 'function') scheduleAutosave();
    setAuthStatus(
      'Drop cap mid ' +
        (block.style_name === 'drop_cap' ? 'on' : 'off') +
        ' (CSS first-letter; not float frame)',
      false
    );
  }

  // --- DJ-07 Reveal live ---
  function revealLiveMid() {
    if (typeof prevReveal === 'function') prevReveal();
    const pane = document.getElementById('revealFmtPane');
    if (!pane || pane.hidden) return;
    let btn = document.getElementById('revealCopyBtn');
    if (!btn) {
      btn = document.createElement('button');
      btn.id = 'revealCopyBtn';
      btn.type = 'button';
      btn.className = 'era-btn';
      btn.textContent = 'Copy summary';
      btn.onclick = () => {
        const pre = document.getElementById('revealFmtBody');
        if (pre && navigator.clipboard) navigator.clipboard.writeText(pre.textContent || '');
        setAuthStatus('Reveal summary copied', false);
      };
      pane.appendChild(btn);
    }
    document.addEventListener('selectionchange', () => {
      if (pane.hidden) return;
      const body = document.getElementById('revealFmtBody');
      const sel = typeof selectedBlock === 'function' ? selectedBlock() : null;
      if (!body || !sel || !sel.block) return;
      const b = sel.block;
      body.textContent = JSON.stringify(
        {
          id: b.id,
          type: b.block_type,
          style: b.style_name,
          align: b.align,
          border_css: b.border_css,
          shading: b.shading,
          letter_spacing: b.letter_spacing,
          text_effect: b.text_effect,
          marks: (b.inlines || []).slice(0, 8).map((i) => ({
            text: (i.text || '').slice(0, 32),
            bold: !!i.bold,
            italic: !!i.italic,
          })),
        },
        null,
        2
      );
    });
    setAuthStatus('Reveal formatting mid (live selection)', false);
  }

  // --- DJ-14 Clipboard panel ---
  function clipboardPanelMid() {
    let panel = document.getElementById('clipHistPanel');
    if (!panel) {
      panel = document.createElement('aside');
      panel.id = 'clipHistPanel';
      panel.className = 'era-clip-panel';
      panel.innerHTML =
        '<h4>Clipboard history</h4><ul id="clipHistList"></ul><p class="era-hint">Session only (max 8) — not OS history</p>';
      (document.querySelector('.era-main') || document.body).appendChild(panel);
    }
    panel.hidden = !panel.hidden;
    const list = document.getElementById('clipHistList');
    let arr = [];
    try {
      arr = JSON.parse(localStorage.getItem('era_docs_clip_hist') || '[]');
    } catch (_) {}
    list.innerHTML = '';
    arr.forEach((t, i) => {
      const li = document.createElement('li');
      li.textContent = t.slice(0, 80) + (t.length > 80 ? '…' : '');
      li.onclick = () => {
        if (typeof pastePlainText === 'function') pastePlainText(t);
        setAuthStatus('Pasted history #' + (i + 1), false);
      };
      list.appendChild(li);
    });
    if (!arr.length) {
      const li = document.createElement('li');
      li.textContent = '(empty)';
      list.appendChild(li);
    }
    setAuthStatus(panel.hidden ? 'Clipboard panel closed' : 'Clipboard panel mid open', false);
  }

  // --- DJ-16 Nav active heading ---
  function navPaneMid() {
    if (typeof prevNav === 'function') prevNav();
    const list = document.getElementById('navPaneList');
    if (!list) return;
    const sync = () => {
      const sel = typeof selectedBlock === 'function' ? selectedBlock() : null;
      list.querySelectorAll('li').forEach((li) => li.classList.remove('era-nav-active'));
      if (!sel) return;
      const text = blockText(sel.block).slice(0, 40);
      list.querySelectorAll('li').forEach((li) => {
        if (li.textContent && text && li.textContent.indexOf(text.slice(0, 20)) >= 0)
          li.classList.add('era-nav-active');
      });
    };
    document.addEventListener('selectionchange', sync);
    if (typeof blocksEl !== 'undefined' && blocksEl) blocksEl.addEventListener('scroll', sync, { passive: true });
    sync();
    setAuthStatus('Navigation pane mid (active heading highlight)', false);
  }

  // --- DJ-17 Options wired ---
  async function optionsMid() {
    if (typeof prevOptions === 'function') await prevOptions();
    try {
      const p = JSON.parse(localStorage.getItem('era_docs_prefs_h') || '{}');
      if (p.dark) document.body.classList.add('era-docs-dark', 'era-docs-dark-mid');
      if (p.zoom) {
        const zs = document.getElementById('zoomSelect');
        if (zs) {
          zs.value = String(p.zoom);
          zs.dispatchEvent(new Event('change'));
        }
      }
      if (p.autosave_ms) window.__ERA_AUTOSAVE_MS__ = p.autosave_ms;
      setAuthStatus('Options mid applied to session (zoom/dark/autosave hint)', false);
    } catch (_) {}
  }

  // --- DJ-18 Protect dirty guard ---
  function protectMid() {
    if (typeof dirty !== 'undefined' && dirty && docState.protect && !docState.protect.locked) {
      setAuthStatus('Saving before protect…', false);
      if (typeof snapshotDoc === 'function') snapshotDoc();
    }
    if (typeof prevProtect === 'function') return prevProtect();
  }
  function restrictMid() {
    if (typeof prevRestrict === 'function') prevRestrict();
    setAuthStatus(
      (docState.protect && docState.protect.locked ? 'Restrict mid on' : 'Restrict mid off') +
        ' (soft read-only ≠ IRM)',
      false
    );
  }

  // --- DJ-19 Signature at caret ---
  function signatureMid() {
    if (typeof isBodyLocked === 'function' && isBodyLocked())
      return setAuthStatus('Document is protected / restricted', true);
    const sel = typeof selectedBlock === 'function' ? selectedBlock() : null;
    const block = {
      id: crypto.randomUUID ? crypto.randomUUID() : 'sig-' + Date.now(),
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
    };
    if (typeof insertBlockAfter === 'function') insertBlockAfter(block);
    else if (sel && docState.blocks) {
      const idx = docState.blocks.indexOf(sel.block);
      docState.blocks.splice(idx + 1, 0, block);
      if (typeof renderBlocks === 'function') renderBlocks();
    }
    setAuthStatus('Signature line mid (at caret) — not digital signature', false);
  }

  // --- DJ-20 Media mid ---
  async function mediaMid() {
    if (typeof prevMedia === 'function') await prevMedia();
    document.querySelectorAll('.doc-block').forEach((el) => {
      const blockId = el.dataset && el.dataset.blockId;
      const block = blockId && (docState.blocks || []).find((b) => b.id === blockId);
      if (!block || (block.style_name !== 'media_video' && block.style_name !== 'media_audio')) return;
      el.classList.add('era-media-mid');
      const url = (block.inlines && block.inlines[0] && block.inlines[0].link_url) || '';
      if (url && !el.querySelector('a.era-media-link')) {
        const a = document.createElement('a');
        a.className = 'era-media-link';
        a.href = url;
        a.target = '_blank';
        a.rel = 'noopener';
        a.textContent = 'Open link';
        el.appendChild(a);
      }
    });
    setAuthStatus('Media mid: clickable link (not embedded playback)', false);
  }

  // --- DJ-21 Thesaurus expand ---
  async function thesaurusMid() {
    const sel = typeof selectedBlock === 'function' ? selectedBlock() : null;
    if (!sel || !sel.block) return setAuthStatus('Select a word/block', true);
    let word = blockText(sel.block).trim().split(/\s+/)[0] || '';
    if (typeof selectionOffsetsInBlock === 'function') {
      const offs = selectionOffsetsInBlock(sel.el);
      if (offs && offs.end > offs.start) word = blockText(sel.block).slice(offs.start, offs.end).trim();
    }
    const key = word.toLowerCase();
    const syns = SYNONYMS[key];
    if (!syns || !syns.length) {
      setAuthStatus('Thesaurus mid: no offline entry for “‘ + word + '” (stub dictionary)', true);
      return;
    }
    const pick = await EraOfficeShell.chooseOption({
      title: 'Thesaurus (mid offline)',
      message: 'Replace “‘ + word + '” — not cloud',
      options: syns.filter(Boolean).map((s) => ({ value: s, label: s })),
      value: syns[0],
    });
    if (pick == null) return;
    if (typeof isBodyLocked === 'function' && isBodyLocked())
      return setAuthStatus('Document is protected / restricted', true);
    const text = blockText(sel.block);
    const next = text.replace(new RegExp('\\b' + word.replace(/[.*+?^${}()|[\]\\]/g, '\\$&') + '\\b', 'i'), pick);
    if (typeof pushUndo === 'function') pushUndo();
    const first = (sel.block.inlines && sel.block.inlines[0]) || {
      text: '',
      bold: false,
      italic: false,
      underline: false,
    };
    sel.block.inlines = [Object.assign({}, first, { text: next })];
    if (typeof renderBlocks === 'function') renderBlocks();
    if (typeof scheduleAutosave === 'function') scheduleAutosave();
    setAuthStatus('Replaced with “‘ + pick + '” (offline thesaurus mid)', false);
  }

  function translateMid() {
    if (document.body.classList.contains('era-solo') || window.__ERA_SOLO__) {
      setAuthStatus('Translate: Solo air-gap — no cloud MT; use offline glossaries when available', true);
      return;
    }
    setAuthStatus(
      'Translate mid: Platform-only / offline packs — no cloud machine translation in contour',
      true
    );
  }

  // --- DJ-13 Paste special mid ---
  async function pasteSpecialMid() {
    if (typeof isBodyLocked === 'function' && isBodyLocked())
      return setAuthStatus('Document is protected / restricted', true);
    const pick = await EraOfficeShell.chooseOption({
      title: 'Paste special (mid)',
      message: 'Choose paste mode',
      options: [
        { value: 'plain', label: 'Plain text' },
        { value: 'marks', label: 'Keep ERA marks (if available)' },
        { value: 'structure', label: 'Keep paragraph breaks only' },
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
      if (typeof pastePlainText === 'function') pastePlainText(t);
      setAuthStatus('Pasted with paragraph structure (mid)', false);
    } catch (_) {
      setAuthStatus('Clipboard read failed', true);
    }
  }

  // Wrap About to show meta
  const prevAbout = handlers['help.about'];
  handlers['help.about'] = function () {
    const m = docState.meta || {};
    if (typeof prevAbout === 'function') prevAbout();
    setAuthStatus(
      'Meta: ' +
        (m.title || docName || '—') +
        ' · ' +
        (m.author || '—') +
        ' · Wave J mid S/M/L',
      false
    );
  };

  Object.assign(handlers, {
    'format.caseUpper': changeCaseMid,
    'format.caseLower': changeCaseMid,
    'format.caseTitle': changeCaseMid,
    'format.caseToggle': changeCaseMid,
    'view.darkMode': darkModeMid,
    'file.properties': propertiesMid,
    'file.html': exportHtmlMid,
    'insert.cover': coverMid,
    'insert.dropCap': dropCapMid,
    'view.revealFmt': revealLiveMid,
    'format.borders': bordersMid,
    'format.tabs': tabsMid,
    'format.charSpacing': charSpacingMid,
    'format.textEffect': textEffectMid,
    'edit.pasteSpecial': pasteSpecialMid,
    'edit.clipboardHistory': clipboardPanelMid,
    'view.navPane': navPaneMid,
    'file.options': optionsMid,
    'file.protect': protectMid,
    'tools.restrict': restrictMid,
    'insert.signature': signatureMid,
    'insert.media': mediaMid,
    'tools.thesaurus': thesaurusMid,
    'tools.translate': translateMid,
  });

  document.addEventListener('era-doc-loaded', () => {
    try {
      const raw = localStorage.getItem('era_docs_meta_' + (docId || 'local'));
      if (raw && !docState.meta) docState.meta = JSON.parse(raw);
    } catch (_) {}
  });

  if (!document.getElementById('waveJStyles')) {
    const st = document.createElement('style');
    st.id = 'waveJStyles';
    st.textContent =
      'body.era-docs-dark-mid .era-toolbar,body.era-docs-dark-mid .era-menubar{background:#333;color:#f0f0f0}' +
      '.era-clip-panel{position:fixed;right:.5rem;bottom:2rem;width:14rem;max-height:40vh;overflow:auto;background:#fff;border:1px solid var(--era-line);padding:.5rem;z-index:16;font-size:.85rem}' +
      'body.era-docs-dark .era-clip-panel{background:#2a2a2a;color:#eee}' +
      '.era-clip-panel li{cursor:pointer;padding:.2rem 0;border-bottom:1px solid var(--era-line)}' +
      '.era-nav-active{font-weight:700;color:#1565c0!important}' +
      '.era-media-mid{position:relative}.era-media-link{display:inline-block;margin-left:.5rem;font-size:.8rem}';
    document.head.appendChild(st);
  }
})();
