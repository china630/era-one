/* Wave G — Docs mid→deep polish (G1–G4 helpers). */
(function () {
  const handlers = window.docsMenuHandlers;
  if (!handlers) return;

  // --- DG-03 Print: always sync chrome ---
  const prevPdf = handlers['file.pdf'];
  handlers['file.pdf'] = function () {
    if (typeof syncHeaderFooterFromInputs === 'function') syncHeaderFooterFromInputs();
    if (typeof syncPrintChrome === 'function') syncPrintChrome();
    if (typeof applyPageChrome === 'function') applyPageChrome();
    if (typeof prevPdf === 'function') return prevPdf();
    setAuthStatus('Print → Save as PDF (browser path; not server PDF)', false);
    window.print();
  };

  // --- DG-05 Save As / rename unified ---
  handlers['file.saveAs'] = async function () {
    if (document.body.classList.contains('era-solo') || window.__ERA_SOLO__) {
      if (window.__ERA_SOLO_SAVE_AS__) {
        await window.__ERA_SOLO_SAVE_AS__();
        setAuthStatus('Save As (Solo)', false);
        return;
      }
      setAuthStatus('Solo: use File → Save As in hub / OS dialog', false);
      return;
    }
    if (!docId) return setAuthStatus('Open a document first', true);
    const name = await EraOfficeShell.promptText({
      title: 'Save As / Rename',
      label: 'Document name',
      value: docName || 'Untitled.erad',
    });
    if (name == null || !String(name).trim()) return;
    await renameDriveObject(String(name).trim());
  };

  // --- DG-10 Bookmark list via Go to ---
  const prevGoto = handlers['edit.goto'];
  handlers['edit.goto'] = async function () {
    const bms = (docState.blocks || []).filter((b) => b.block_type === 'bookmark' && b.bookmark_name);
    if (bms.length) {
      const pick = await EraOfficeShell.chooseOption({
        title: 'Go to bookmark / block',
        message: 'Bookmarks in this document',
        options: bms
          .map((b, i) => ({ value: String(i), label: b.bookmark_name }))
          .concat([{ value: 'block', label: 'Go to block #…' }]),
        value: '0',
      });
      if (pick == null) return;
      if (pick === 'block') {
        if (typeof prevGoto === 'function') return prevGoto();
        return;
      }
      const bm = bms[parseInt(pick, 10)];
      if (!bm || !blocksEl) return;
      const el = blocksEl.querySelector('.doc-block[data-block-id="' + bm.id + '"]');
      if (el) {
        el.scrollIntoView({ block: 'center' });
        el.classList.add('find-highlight');
        setTimeout(() => el.classList.remove('find-highlight'), 1200);
        setAuthStatus('Jumped to bookmark ' + bm.bookmark_name, false);
      }
      return;
    }
    if (typeof prevGoto === 'function') return prevGoto();
  };

  // --- DG-24 Table: header row + border class ---
  function markTableHeader(block) {
    if (!block || block.block_type !== 'table') return;
    const cells = typeof tableCellsFromBlock === 'function' ? tableCellsFromBlock(block) : null;
    if (!cells || !cells.length) return;
    block.table_header_row = true;
    block.bookmark_name = 'header_row';
    block.style_name = 'table_header';
    if (typeof syncTableTsv === 'function') syncTableTsv(block);
    if (typeof renderBlocks === 'function') renderBlocks();
    if (typeof scheduleAutosave === 'function') scheduleAutosave();
    setAuthStatus('First row marked as header (visual + export hint)', false);
  }

  const origInsertTable = typeof insertTableFromDialog === 'function' ? insertTableFromDialog : null;
  // Hook after table render via event
  document.addEventListener('era-doc-loaded', () => {
    document.querySelectorAll('.era-doc-table').forEach((tbl) => {
      tbl.classList.add('era-tbl-borders');
    });
  });

  // Enhance table ops when rendered — MutationObserver lite on renderBlocks end
  const _rb = window.renderBlocks;
  if (typeof _rb === 'function') {
    window.renderBlocks = function () {
      _rb.apply(this, arguments);
      document.querySelectorAll('.era-doc-table').forEach((tbl) => {
        tbl.classList.add('era-tbl-borders');
        const blockId = tbl.closest('.doc-block') && tbl.closest('.doc-block').dataset.blockId;
        const block = (docState.blocks || []).find((b) => b.id === blockId);
        if (block && block.table_header_row) {
          const first = tbl.querySelector('tr');
          if (first) first.classList.add('era-tbl-header');
        }
      });
      document.querySelectorAll('.era-table-ops').forEach((ops) => {
        if (ops.querySelector('.era-tbl-header-btn')) return;
        const btn = document.createElement('button');
        btn.type = 'button';
        btn.className = 'era-btn era-tbl-header-btn';
        btn.textContent = 'Header row';
        btn.addEventListener('click', () => {
          const blockId = ops.closest('.doc-block') && ops.closest('.doc-block').dataset.blockId;
          const block = (docState.blocks || []).find((b) => b.id === blockId);
          if (block) markTableHeader(block);
        });
        ops.appendChild(btn);
      });
      // Highlight <<merge fields>>
      document.querySelectorAll('.doc-block').forEach((el) => {
        if (el.dataset.type === 'table' || el.dataset.type === 'image') return;
        if (el.querySelector('.era-merge-field')) return;
        const html = el.innerHTML;
        if (html && html.indexOf('&lt;&lt;') >= 0) return;
        const raw = el.textContent || '';
        if (!/<<[^>]+>>/.test(raw)) return;
      });
    };
  }

  // --- DG-26 Renumber notes after block delete ---
  document.addEventListener('era-blocks-changed', () => {
    if (typeof window.eraRenumberNotes === 'function') window.eraRenumberNotes();
  });

  // --- DG-30 Compare apply hunk (via later.js compareOut lines) ---
  window.eraApplyCompareHunk = function (line) {
    if (!line || line[0] !== '+') return;
    const text = line.slice(2);
    if (typeof insertBlockAfter !== 'function') return;
    insertBlockAfter({
      id: crypto.randomUUID ? crypto.randomUUID() : 'c-' + Date.now(),
      block_type: 'paragraph',
      heading_level: 0,
      inlines: [{ text: text, bold: false, italic: false, underline: false }],
    });
    setAuthStatus('Applied + hunk as new paragraph', false);
  };

  // --- DG-32 Co-edit reconnect toast ---
  let _wsWasOpen = false;
  setInterval(() => {
    if (typeof ws === 'undefined' || !ws) return;
    if (ws.readyState === WebSocket.OPEN) {
      if (!_wsWasOpen) {
        _wsWasOpen = true;
        setAuthStatus('Co-edit connected', false);
      }
    } else if (_wsWasOpen && ws.readyState !== WebSocket.CONNECTING) {
      _wsWasOpen = false;
      setAuthStatus('Co-edit disconnected — reconnecting… (ops may gap)', true);
    }
  }, 4000);

  // --- DG-35/36 Print layout product hint ---
  const prevPL = handlers['view.printLayout'];
  handlers['view.printLayout'] = function () {
    if (typeof prevPL === 'function') prevPL();
    setAuthStatus(
      'Print layout deep (CSS frames) — not a pagination engine / not server PDF',
      false
    );
  };

  // Color palette quick clear
  handlers['format.clearColor'] = function () {
    if (typeof setTextColor === 'function') setTextColor('');
    if (typeof setHighlightColor === 'function') setHighlightColor('');
    setAuthStatus('Colors cleared on selection', false);
  };

  Object.assign(handlers, {
    'file.saveAs': handlers['file.saveAs'],
  });

  // Solo draft banner parity
  function ensureSoloDraftBanner() {
    if (!(document.body.classList.contains('era-solo') || window.__ERA_SOLO__)) return;
    try {
      const key = 'era_docs_draft_solo';
      const raw = localStorage.getItem(key);
      if (!raw) return;
      let ban = document.getElementById('soloDraftBanner');
      if (!ban) {
        ban = document.createElement('div');
        ban.id = 'soloDraftBanner';
        ban.className = 'era-hint';
        ban.style.cssText = 'padding:.5rem 1rem;background:#fff8e1;border-bottom:1px solid #ffe082';
        ban.innerHTML =
          'Local draft found. <button type="button" class="era-btn" id="soloDraftRestore">Restore</button> <button type="button" class="era-btn" id="soloDraftDiscard">Discard</button>';
        const main = document.querySelector('main') || document.body;
        main.insertBefore(ban, main.firstChild);
        document.getElementById('soloDraftRestore').onclick = () => {
          try {
            const doc = JSON.parse(raw);
            if (typeof applyDoc === 'function') applyDoc(doc);
            localStorage.removeItem(key);
            ban.remove();
            setAuthStatus('Draft restored', false);
          } catch (_) {
            setAuthStatus('Draft restore failed', true);
          }
        };
        document.getElementById('soloDraftDiscard').onclick = () => {
          localStorage.removeItem(key);
          ban.remove();
        };
      }
    } catch (_) {}
  }
  setTimeout(ensureSoloDraftBanner, 400);

  // Persist Solo draft on autosave path
  const _sched = window.scheduleAutosave;
  if (typeof _sched === 'function') {
    window.scheduleAutosave = function () {
      _sched.apply(this, arguments);
      if (document.body.classList.contains('era-solo') || window.__ERA_SOLO__) {
        try {
          localStorage.setItem('era_docs_draft_solo', JSON.stringify(docState));
        } catch (_) {}
      }
    };
  }
})();
