/* Wave LATER — Docs: RTF, line numbers, text box, columns, review, compare, mail merge. */
(function () {
  const handlers = window.docsMenuHandlers;
  if (!handlers) return;

  let lineNumbersOn = false;

  function downloadRtf() {
    if (!docId) return setAuthStatus('Open a document first', true);
    setAuthStatus('Exporting RTF…', false);
    fetch('/api/v1/docs/' + encodeURIComponent(docId) + '/export/rtf', {
      method: 'POST',
      headers: authHeaders(),
    })
      .then((res) => {
        if (!res.ok) throw new Error(String(res.status));
        return res.blob();
      })
      .then((blob) => {
        const a = document.createElement('a');
        a.href = URL.createObjectURL(blob);
        a.download = (docId || 'export') + '.rtf';
        a.click();
        URL.revokeObjectURL(a.href);
        setAuthStatus('RTF export ready', false);
      })
      .catch(() => setAuthStatus('RTF export failed', true));
  }

  function toggleLineNumbers() {
    lineNumbersOn = !lineNumbersOn;
    const hint = document.getElementById('lineNumHint');
    if (hint) hint.hidden = !lineNumbersOn;
    if (blocksEl) {
      blocksEl.classList.toggle('line-numbers', lineNumbersOn);
      // Honest mid: block indices, not wrapped visual lines.
      let n = 1;
      Array.from(blocksEl.querySelectorAll('.doc-block')).forEach((el) => {
        if (el.dataset.type === 'page_break' || el.dataset.type === 'section_break' || el.dataset.type === 'column_break') return;
        if (lineNumbersOn) el.dataset.line = String(n++);
        else delete el.dataset.line;
      });
    }
    setAuthStatus(
      lineNumbersOn ? 'Block numbers on (not wrapped lines)' : 'Block numbers off',
      false
    );
  }

  function broadcastRevision(action, revision) {
    if (typeof ws === 'undefined' || !ws || ws.readyState !== WebSocket.OPEN) return;
    const { userId } = identity();
    ws.send(
      JSON.stringify({
        type: 'revision_event',
        action,
        from: userId,
        revision,
      })
    );
  }

  async function insertTextBox() {
    const raw = await EraOfficeShell.promptText({
      title: 'Insert text box',
      label: 'Content (optional: text | width%)',
      value: 'Text box',
      message: 'Tip: append " | 60" for 60% width (40–100).',
      multiline: true,
    });
    if (raw == null) return;
    let text = String(raw).trim() || 'Text box';
    let widthPct = 100;
    const m = text.match(/^(.*?)\s*\|\s*(\d{2,3})\s*%?\s*$/);
    if (m) {
      text = m[1].trim() || 'Text box';
      widthPct = Math.min(100, Math.max(40, parseInt(m[2], 10) || 100));
    }
    const id = crypto.randomUUID ? crypto.randomUUID() : 'tb-' + Date.now();
    const block = {
      id,
      block_type: 'text_box',
      heading_level: 0,
      align: 'left',
      indent_mm: undefined,
      box_width_pct: widthPct,
      inlines: [{ text, bold: false, italic: false, underline: false }],
    };
    if (typeof insertBlockAfter === 'function') insertBlockAfter(block);
    else {
      pushUndo();
      const after = selectedBlock();
      let idx = docState.blocks.length - 1;
      if (after) idx = docState.blocks.findIndex((b) => b.id === after.block.id);
      docState.blocks.splice(idx + 1, 0, block);
      sendOp({ type: 'insert_block', after_id: after ? after.block.id : null, block });
      renderBlocks();
      scheduleAutosave();
    }
    setAuthStatus('Text box inserted (' + widthPct + '% width)', false);
  }

  async function setColumns() {
    const dlg = document.getElementById('columnsDlg');
    const cur = (docState.page && docState.page.columns) || 1;
    const sel = document.getElementById('columnsSelect');
    if (sel) sel.value = String(cur);
    if (dlg && typeof dlg.showModal === 'function') {
      dlg.showModal();
      return;
    }
    const raw = await EraOfficeShell.chooseOption({
      title: 'Columns',
      message: 'Page columns (1–3)',
      options: [
        { value: '1', label: '1 column' },
        { value: '2', label: '2 columns' },
        { value: '3', label: '3 columns' },
      ],
      value: String(cur),
    });
    if (raw == null) return;
    applyColumns(Math.min(3, Math.max(1, parseInt(raw, 10) || 1)));
  }

  function applyColumns(n) {
    pushUndo();
    if (!docState.page) docState.page = { size: 'a4', orientation: 'portrait', margins_mm: 20, columns: 1 };
    docState.page.columns = n;
    applyPageChrome();
    const pageSize = document.getElementById('pageColumns');
    if (pageSize) pageSize.value = String(n);
    scheduleAutosave();
    setAuthStatus('Columns: ' + n, false);
  }

  const columnsDlg = document.getElementById('columnsDlg');
  if (columnsDlg) {
    columnsDlg.addEventListener('close', () => {
      if (columnsDlg.returnValue !== 'ok') return;
      const sel = document.getElementById('columnsSelect');
      applyColumns(Math.min(3, Math.max(1, parseInt(sel && sel.value, 10) || 1)));
    });
  }

  let reviewCursor = 0;

  function pendingRevisions() {
    return docState.revisions || [];
  }

  function focusRevision(r) {
    if (!r || !blocksEl) return;
    const el = blocksEl.querySelector('.doc-block[data-block-id="' + r.block_id + '"]');
    if (el) {
      el.scrollIntoView({ block: 'center' });
      el.classList.add('find-highlight');
      setTimeout(() => el.classList.remove('find-highlight'), 1200);
    }
  }

  function updateReviewNavStatus() {
    const st = document.getElementById('reviewNavStatus');
    const revs = pendingRevisions();
    if (!st) return;
    if (!revs.length) {
      st.textContent = 'No pending revisions';
      return;
    }
    if (reviewCursor < 0 || reviewCursor >= revs.length) reviewCursor = 0;
    st.textContent = 'Revision ' + (reviewCursor + 1) + ' of ' + revs.length;
  }

  function acceptRevision(r) {
    if (!r) return;
    docState.revisions = (docState.revisions || []).filter((x) => x.id !== r.id);
    broadcastRevision('remove', r);
    renderBlocks();
    renderRevisionsList();
    scheduleAutosave();
    setAuthStatus('Revision accepted', false);
  }

  function rejectRevision(r) {
    if (!r) return;
    const block = (docState.blocks || []).find((b) => b.id === r.block_id);
    if (block) {
      pushUndo();
      block.inlines = [spanFromMarks(r.before || '', blockMarks(block))];
    }
    docState.revisions = (docState.revisions || []).filter((x) => x.id !== r.id);
    broadcastRevision('remove', r);
    renderBlocks();
    renderRevisionsList();
    scheduleAutosave();
    setAuthStatus('Revision rejected', false);
  }

  function renderRevisionsList() {
    const list = document.getElementById('revisionsList');
    if (!list) return;
    const revs = pendingRevisions();
    list.innerHTML = '';
    if (!revs.length) {
      list.innerHTML = '<li class="era-hint">No revisions yet</li>';
      reviewCursor = 0;
      updateReviewNavStatus();
      return;
    }
    if (reviewCursor >= revs.length) reviewCursor = revs.length - 1;
    if (reviewCursor < 0) reviewCursor = 0;
    revs.forEach((r, idx) => {
      const li = document.createElement('li');
      li.style.marginBottom = '.35rem';
      if (idx === reviewCursor) li.classList.add('is-current');
      li.innerHTML =
        '<div><code>' +
        escapeHtml(r.kind) +
        '</code> · ' +
        escapeHtml(r.author_id || '') +
        '</div><div class="rev-del">' +
        escapeHtml(r.before || '') +
        '</div><div class="rev-ins">' +
        escapeHtml(r.after || '') +
        '</div>';
      li.addEventListener('click', (ev) => {
        if (ev.target.tagName === 'BUTTON') return;
        reviewCursor = idx;
        focusRevision(r);
        renderRevisionsList();
      });
      const accept = document.createElement('button');
      accept.type = 'button';
      accept.className = 'era-btn';
      accept.textContent = 'Accept';
      accept.style.marginRight = '.25rem';
      accept.addEventListener('click', () => acceptRevision(r));
      const reject = document.createElement('button');
      reject.type = 'button';
      reject.className = 'era-btn';
      reject.textContent = 'Reject';
      reject.addEventListener('click', () => rejectRevision(r));
      li.appendChild(accept);
      li.appendChild(reject);
      list.appendChild(li);
    });
    updateReviewNavStatus();
  }

  function openReview() {
    const dlg = document.getElementById('reviewDlg');
    const chk = document.getElementById('trackChangesChk');
    const soloHint = document.getElementById('reviewSoloHint');
    if (chk) chk.checked = !!docState.track_changes;
    if (soloHint) {
      soloHint.hidden = !(
        document.body.classList.contains('era-solo') ||
        (typeof window.__ERA_SOLO__ !== 'undefined' && window.__ERA_SOLO__)
      );
    }
    renderRevisionsList();
    if (dlg && dlg.showModal) dlg.showModal();
  }

  function openCompare() {
    const dlg = document.getElementById('compareDlg');
    const out = document.getElementById('compareOut');
    if (out) out.textContent = '';
    if (dlg && dlg.showModal) dlg.showModal();
  }

  async function loadCompareOther(otherId) {
    const isSolo =
      document.body.classList.contains('era-solo') ||
      (typeof window.__ERA_SOLO__ !== 'undefined' && window.__ERA_SOLO__);
    if (isSolo && otherId && (otherId.endsWith('.erad') || otherId.endsWith('.json') || otherId.indexOf('/') >= 0 || otherId.indexOf('\\') >= 0)) {
      if (window.__ERA_SOLO_READ__) {
        const raw = await window.__ERA_SOLO_READ__(otherId);
        return typeof raw === 'string' ? JSON.parse(raw) : raw;
      }
    }
    if (otherId.trim().startsWith('{')) {
      return JSON.parse(otherId);
    }
    const res = await fetch('/api/v1/docs/' + encodeURIComponent(otherId), { headers: authHeaders() });
    if (!res.ok) throw new Error(String(res.status));
    return res.json();
  }

  function renderCompareDiff(other) {
    const out = document.getElementById('compareOut');
    const left = document.getElementById('compareLeft');
    const right = document.getElementById('compareRight');
    const sbs = document.getElementById('compareSideBySide');
    const a = (docState.blocks || []).map(blockText);
    const b = (other.blocks || []).map((bl) =>
      (bl.inlines || []).map((i) => i.text || '').join('')
    );
    const max = Math.max(a.length, b.length);
    const lines = [];
    for (let i = 0; i < max; i++) {
      const L = a[i] != null ? a[i] : '';
      const R = b[i] != null ? b[i] : '';
      if (L === R) lines.push('  ' + L);
      else {
        if (L) lines.push('- ' + L);
        if (R) lines.push('+ ' + R);
      }
    }
    if (out) {
      out.textContent = lines.join('\n') || '(identical)';
      out.title = 'Select a + line then click to apply as new paragraph';
      out.onclick = () => {
        const sel = window.getSelection && window.getSelection();
        if (!sel) return;
        const line = (sel.toString() || '').split('\n')[0] || '';
        if (line[0] === '+' && typeof window.eraApplyCompareHunk === 'function') {
          window.eraApplyCompareHunk(line);
        }
      };
    }
    if (left) left.textContent = a.join('\n') || '(empty)';
    if (right) right.textContent = b.join('\n') || '(empty)';
    if (sbs) sbs.style.display = 'grid';
  }

  async function runCompare() {
    const otherId = (document.getElementById('compareDocId').value || '').trim();
    const out = document.getElementById('compareOut');
    if (!otherId || !out) return;
    out.textContent = 'Loading…';
    try {
      const other = await loadCompareOther(otherId);
      renderCompareDiff(other);
      setAuthStatus('Compare done (select + line + click to apply hunk)', false);
    } catch (_) {
      out.textContent = 'Compare failed — check Drive id or Solo .erad path/JSON';
    }
  }

  function openMerge() {
    const dlg = document.getElementById('mergeDlg');
    const prev = document.getElementById('mergePreview');
    if (prev) {
      prev.style.display = 'none';
      prev.textContent = '';
    }
    if (dlg && dlg.showModal) dlg.showModal();
  }

  function parseCsv(text) {
    const rows = String(text || '')
      .split(/\r?\n/)
      .map((l) => l.trim())
      .filter(Boolean);
    if (rows.length < 2) return [];
    const headers = splitCsvLine(rows[0]);
    return rows.slice(1).map((line) => {
      const cols = splitCsvLine(line);
      const obj = {};
      headers.forEach((h, i) => {
        obj[h] = cols[i] || '';
      });
      return obj;
    });
  }

  function splitCsvLine(line) {
    const out = [];
    let cur = '';
    let q = false;
    for (let i = 0; i < line.length; i++) {
      const ch = line[i];
      if (ch === '"') {
        if (q && line[i + 1] === '"') {
          cur += '"';
          i++;
        } else q = !q;
      } else if (ch === ',' && !q) {
        out.push(cur.trim());
        cur = '';
      } else cur += ch;
    }
    out.push(cur.trim());
    return out;
  }

  function mergeBodyForRecord(rec) {
    let body = (docState.blocks || []).map(blockText).join('\n');
    Object.keys(rec).forEach((k) => {
      body = body.split('<<' + k + '>>').join(rec[k]);
    });
    return body;
  }

  function previewMerge() {
    const records = parseCsv(document.getElementById('mergeCsv').value || '');
    const prev = document.getElementById('mergePreview');
    if (!prev) return;
    if (!records.length) {
      prev.style.display = 'block';
      prev.textContent = 'Need CSV header + at least one row';
      return;
    }
    prev.style.display = 'block';
    prev.textContent = 'Preview record 1:\n\n' + mergeBodyForRecord(records[0]);
  }

  function applyMergeFirstRow() {
    const records = parseCsv(document.getElementById('mergeCsv').value || '');
    if (!records.length) {
      setAuthStatus('Need CSV header + at least one row', true);
      return;
    }
    applyMergeRecords(records.slice(0, 1), false);
  }

  function applyMergeAllRows() {
    const records = parseCsv(document.getElementById('mergeCsv').value || '');
    if (!records.length) {
      setAuthStatus('Need CSV header + at least one row', true);
      return;
    }
    applyMergeRecords(records, true);
  }

  function applyMergeRecords(records, multi) {
    pushUndo();
    if (!multi) {
      const rec = records[0];
      (docState.blocks || []).forEach((b) => {
        if (!b.inlines || b.block_type === 'table' || b.block_type === 'image') return;
        let t = blockText(b);
        Object.keys(rec).forEach((k) => {
          t = t.split('<<' + k + '>>').join(rec[k]);
        });
        b.inlines = [{ text: t, bold: false, italic: false, underline: false }];
      });
    } else {
      const template = (docState.blocks || []).map(blockText).join('\n');
      const newBlocks = [];
      records.forEach((rec, idx) => {
        let body = template;
        Object.keys(rec).forEach((k) => {
          body = body.split('<<' + k + '>>').join(rec[k]);
        });
        body.split('\n').forEach((line) => {
          newBlocks.push({
            id: crypto.randomUUID ? crypto.randomUUID() : 'm-' + Date.now() + '-' + newBlocks.length,
            block_type: 'paragraph',
            heading_level: 0,
            inlines: [{ text: line, bold: false, italic: false, underline: false }],
          });
        });
        if (idx < records.length - 1) {
          newBlocks.push({
            id: crypto.randomUUID ? crypto.randomUUID() : 'pb-' + idx,
            block_type: 'page_break',
            heading_level: 0,
            inlines: [],
          });
        }
      });
      docState.blocks = newBlocks;
    }
    renderBlocks();
    scheduleAutosave();
    setAuthStatus(
      multi
        ? 'Mail merge: applied ' + records.length + ' row(s) into document'
        : 'Mail merge: applied first row',
      false
    );
  }

  function runMerge() {
    const records = parseCsv(document.getElementById('mergeCsv').value || '');
    if (!records.length) {
      setAuthStatus('Need CSV header + at least one row', true);
      return;
    }
    const parts = records.map((rec, idx) => {
      return '--- Record ' + (idx + 1) + ' ---\n' + mergeBodyForRecord(rec);
    });
    const blob = new Blob([parts.join('\n\n')], { type: 'text/plain;charset=utf-8' });
    const a = document.createElement('a');
    a.href = URL.createObjectURL(blob);
    a.download = (docId || 'merge') + '-merged.txt';
    a.click();
    URL.revokeObjectURL(a.href);
    setAuthStatus('Mail merge TXT: ' + records.length + ' record(s)', false);
  }

  const trackChk = document.getElementById('trackChangesChk');
  if (trackChk) {
    trackChk.addEventListener('change', () => {
      docState.track_changes = !!trackChk.checked;
      document.body.classList.toggle('era-suggesting', !!docState.track_changes);
      scheduleAutosave();
      renderBlocks();
      setAuthStatus(docState.track_changes ? 'Track changes on' : 'Track changes off', false);
    });
  }
  const reviewNextBtn = document.getElementById('reviewNextBtn');
  if (reviewNextBtn) {
    reviewNextBtn.addEventListener('click', () => {
      const revs = pendingRevisions();
      if (!revs.length) return;
      reviewCursor = (reviewCursor + 1) % revs.length;
      focusRevision(revs[reviewCursor]);
      renderRevisionsList();
    });
  }
  const reviewPrevBtn = document.getElementById('reviewPrevBtn');
  if (reviewPrevBtn) {
    reviewPrevBtn.addEventListener('click', () => {
      const revs = pendingRevisions();
      if (!revs.length) return;
      reviewCursor = (reviewCursor - 1 + revs.length) % revs.length;
      focusRevision(revs[reviewCursor]);
      renderRevisionsList();
    });
  }
  const reviewAcceptCurrent = document.getElementById('reviewAcceptCurrent');
  if (reviewAcceptCurrent) {
    reviewAcceptCurrent.addEventListener('click', () => {
      const revs = pendingRevisions();
      if (!revs.length) return;
      acceptRevision(revs[reviewCursor] || revs[0]);
    });
  }
  const reviewRejectCurrent = document.getElementById('reviewRejectCurrent');
  if (reviewRejectCurrent) {
    reviewRejectCurrent.addEventListener('click', () => {
      const revs = pendingRevisions();
      if (!revs.length) return;
      rejectRevision(revs[reviewCursor] || revs[0]);
    });
  }
  const acceptAll = document.getElementById('reviewAcceptAll');
  if (acceptAll) {
    acceptAll.addEventListener('click', () => {
      docState.revisions = [];
      reviewCursor = 0;
      renderBlocks();
      renderRevisionsList();
      scheduleAutosave();
      setAuthStatus('All revisions accepted', false);
    });
  }
  const rejectAll = document.getElementById('reviewRejectAll');
  if (rejectAll) {
    rejectAll.addEventListener('click', () => {
      const revs = (docState.revisions || []).slice().reverse();
      pushUndo();
      revs.forEach((r) => {
        const block = (docState.blocks || []).find((b) => b.id === r.block_id);
        if (block) block.inlines = [spanFromMarks(r.before || '', blockMarks(block))];
      });
      docState.revisions = [];
      reviewCursor = 0;
      renderBlocks();
      renderRevisionsList();
      scheduleAutosave();
      setAuthStatus('All revisions rejected', false);
    });
  }
  const compareRun = document.getElementById('compareRunBtn');
  if (compareRun) compareRun.addEventListener('click', () => runCompare().catch(() => {}));
  const comparePick = document.getElementById('comparePickFileBtn');
  const compareFile = document.getElementById('compareFile');
  if (comparePick && compareFile) {
    comparePick.addEventListener('click', () => compareFile.click());
    compareFile.addEventListener('change', () => {
      const f = compareFile.files && compareFile.files[0];
      if (!f) return;
      const reader = new FileReader();
      reader.onload = () => {
        try {
          const other = JSON.parse(String(reader.result || ''));
          document.getElementById('compareDocId').value = f.name;
          renderCompareDiff(other);
          setAuthStatus('Compare from local file', false);
        } catch (_) {
          setAuthStatus('Invalid .erad JSON', true);
        }
      };
      reader.readAsText(f);
    });
  }
  const mergeDlg = document.getElementById('mergeDlg');
  if (mergeDlg) {
    mergeDlg.addEventListener('close', () => {
      if (mergeDlg.returnValue === 'run') runMerge();
      else if (mergeDlg.returnValue === 'apply') applyMergeFirstRow();
      else if (mergeDlg.returnValue === 'apply_all') applyMergeAllRows();
    });
  }
  const mergePick = document.getElementById('mergePickFileBtn');
  const mergeFile = document.getElementById('mergeFile');
  if (mergePick && mergeFile) {
    mergePick.addEventListener('click', () => mergeFile.click());
    mergeFile.addEventListener('change', () => {
      const f = mergeFile.files && mergeFile.files[0];
      if (!f) return;
      const reader = new FileReader();
      reader.onload = () => {
        const ta = document.getElementById('mergeCsv');
        if (ta) ta.value = String(reader.result || '');
        setAuthStatus('CSV loaded: ' + f.name, false);
      };
      reader.readAsText(f);
    });
  }
  const mergePreviewBtn = document.getElementById('mergePreviewBtn');
  if (mergePreviewBtn) mergePreviewBtn.addEventListener('click', previewMerge);

  Object.assign(handlers, {
    'file.rtf': downloadRtf,
    'view.lineNumbers': toggleLineNumbers,
    'insert.textbox': insertTextBox,
    'format.columns': setColumns,
    'tools.review': openReview,
    'tools.compare': openCompare,
    'tools.merge': openMerge,
  });
})();
