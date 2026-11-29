/* Waves NX–NC — Docs donor extras ladder (none→lite→mid→deep). Requires docsMenuHandlers. */
(function () {
  'use strict';
  const handlers = window.docsMenuHandlers;
  if (!handlers) return;

  const PAGELESS_KEY = 'era_docs_pageless';
  const CHIPS_KEY = 'era_docs_smart_chips';

  function status(msg, err) {
    if (typeof setAuthStatus === 'function') setAuthStatus(msg, !!err);
  }

  function honesty(title, message) {
    if (window.EraOfficeShell && EraOfficeShell.confirmAction) {
      void EraOfficeShell.confirmAction({ title: title, message: message });
    } else {
      status(title + ': ' + message, true);
    }
  }

  function isSolo() {
    return document.body.classList.contains('era-solo');
  }

  function mentionCandidates() {
    const peers = (window.docPresencePeers || []).map((p) => p.name || p.user_id || p.id).filter(Boolean);
    const fromComments = (window.docState && docState.comments ? docState.comments : [])
      .map((c) => c.author_id)
      .filter(Boolean);
    const local = [];
    try {
      const id = typeof identity === 'function' ? identity() : {};
      if (id.userId) local.push(id.userId);
      if (id.displayName) local.push(id.displayName);
    } catch (_) {}
    return Array.from(new Set([...peers, ...fromComments, ...local, 'reviewer', 'author'])).slice(0, 12);
  }

  /** NX→NB: @mentions in comments */
  async function mentionComment() {
    const names = mentionCandidates();
    const pick = await (window.EraOfficeShell && EraOfficeShell.chooseOption
      ? EraOfficeShell.chooseOption({
          title: '@mention in comment',
          message: isSolo()
            ? 'Solo: local mention token (no Platform notify). Platform: peers / author ids.'
            : 'Insert @mention into a new comment on the selection.',
          options: names.map((n) => ({ value: n, label: '@' + n })),
        })
      : Promise.resolve(names[0]));
    if (!pick) return;
    const name = typeof pick === 'string' ? pick : pick.value || pick;
    const text = await (window.EraOfficeShell && EraOfficeShell.promptText
      ? EraOfficeShell.promptText({
          title: 'Comment with @mention',
          label: 'Comment',
          value: '@' + name + ' ',
          multiline: true,
        })
      : Promise.resolve('@' + name + ' please review'));
    if (text == null || !String(text).trim()) return;
    if (typeof addComment !== 'function') {
      status('Comments API unavailable', true);
      return;
    }
    const prev = window.EraOfficeShell && EraOfficeShell.promptText;
    if (window.EraOfficeShell) {
      EraOfficeShell.promptText = async () => text;
    }
    try {
      await addComment();
    } finally {
      if (window.EraOfficeShell && prev) EraOfficeShell.promptText = prev;
    }
    const last = (docState.comments || [])[(docState.comments || []).length - 1];
    if (last) {
      last.mentions = (String(text).match(/@[\w.\-]+/g) || []).map((m) => m.slice(1));
      if (typeof renderComments === 'function') renderComments();
    }
    status(
      isSolo()
        ? 'Mention saved locally (@' + name + ') — Platform notify N/A in Solo'
        : 'Comment with @' + name + ' (deep: parse + rail; notify when contour mail/chat wired)',
      false
    );
  }

  function enhanceCommentRender() {
    const ul = document.getElementById('commentsList');
    if (!ul || ul._eraMentionObs) return;
    const paint = () => {
      ul.querySelectorAll('.era-comment-item').forEach((li) => {
        const body = li.querySelector('.era-comment-body, .era-comment-text, p, div');
        if (!body || body.dataset.eraMentions) return;
        const raw = body.textContent || '';
        if (!/@[\w.\-]+/.test(raw)) return;
        body.dataset.eraMentions = '1';
        body.innerHTML = raw.replace(
          /@([\w.\-]+)/g,
          '<span class="era-mention" title="ERA @mention">@$1</span>'
        );
      });
    };
    const mo = new MutationObserver(paint);
    mo.observe(ul, { childList: true, subtree: true });
    ul._eraMentionObs = mo;
    paint();
  }

  /** NX→NB: Pageless continuous canvas */
  function togglePageless() {
    const on = !document.body.classList.contains('era-pageless');
    document.body.classList.toggle('era-pageless', on);
    try {
      localStorage.setItem(PAGELESS_KEY, on ? '1' : '0');
    } catch (_) {}
    const hint = document.getElementById('eraPagelessHint');
    if (hint) hint.hidden = !on;
    status(
      on
        ? 'Pageless view on — continuous canvas (print still paged)'
        : 'Pageless off — page frames restored',
      false
    );
  }

  function restorePageless() {
    try {
      if (localStorage.getItem(PAGELESS_KEY) === '1') {
        document.body.classList.add('era-pageless');
        const hint = document.getElementById('eraPagelessHint');
        if (hint) hint.hidden = false;
      }
    } catch (_) {}
  }

  /** NY→NC: Smart chips */
  async function insertSmartChip() {
    const kind = await (window.EraOfficeShell && EraOfficeShell.chooseOption
      ? EraOfficeShell.chooseOption({
          title: 'Smart chip',
          message: 'Insert date or person token (export → plain text). ≠ Google chips API.',
          options: [
            { value: 'date', label: 'Date chip (today)' },
            { value: 'person', label: 'Person chip' },
          ],
        })
      : Promise.resolve('date'));
    if (!kind) return;
    const kindVal = typeof kind === 'object' && kind ? kind.value || kind : kind;
    let label = '';
    if (kindVal === 'person') {
      const names = mentionCandidates();
      const p = await (window.EraOfficeShell && EraOfficeShell.chooseOption
        ? EraOfficeShell.chooseOption({
            title: 'Person chip',
            options: names.map((n) => ({ value: n, label: n })),
          })
        : Promise.resolve(names[0]));
      label = typeof p === 'string' ? p : (p && p.value) || names[0];
    } else {
      label = new Date().toISOString().slice(0, 10);
    }
    const chip = { type: kindVal || 'date', label: label, id: 'chip-' + Date.now().toString(36) };
    try {
      const arr = JSON.parse(localStorage.getItem(CHIPS_KEY) || '[]');
      arr.push(chip);
      localStorage.setItem(CHIPS_KEY, JSON.stringify(arr));
    } catch (_) {}
    const sel = typeof selectedBlock === 'function' ? selectedBlock() : null;
    if (sel && sel.block) {
      const text = '[' + (chip.type === 'person' ? '@' : '') + chip.label + ']';
      if (typeof insertPlainAtCaret === 'function') {
        insertPlainAtCaret(text);
      } else if (sel.el) {
        sel.el.focus();
        document.execCommand('insertText', false, text);
      }
      if (typeof scheduleAutosave === 'function') scheduleAutosave();
    }
    status('Smart chip inserted: ' + chip.label + ' (plain on export)', false);
  }

  /** NY→NC: WPS PDF toolkit honesty + first-class Save as PDF */
  function pdfToolkit() {
    honesty(
      'ERA PDF close-out (≠ WPS PDF toolkit)',
      'Deep: File → Print / Save as PDF is first-class close-out in Browser and Solo.\n' +
        'Out of scope: OCR, PDF merge/split suite, WPS cloud convert.\n' +
        'Use browser print dialog → Save as PDF. Contour print path when provisioned.'
    );
    if (window.EraScenarioDepth && EraScenarioDepth.printDocument) {
      EraScenarioDepth.printDocument();
    } else if (handlers['file.pdf']) {
      handlers['file.pdf']();
    } else {
      window.print();
    }
  }

  function injectStyles() {
    if (document.getElementById('era-wave-nx-style')) return;
    const st = document.createElement('style');
    st.id = 'era-wave-nx-style';
    st.textContent =
      'body.era-pageless #editor { background-image: none !important; max-width: 48rem; margin: 0 auto; }' +
      'body.era-pageless .era-page-frame-hint { display: none !important; }' +
      '.era-mention { color: #1565c0; font-weight: 600; background: #e3f2fd; border-radius: 3px; padding: 0 .15rem; }' +
      '#eraPagelessHint { font-size: .8rem; color: var(--era-muted, #666); padding: .25rem .75rem; }';
    document.head.appendChild(st);
  }

  function injectHint() {
    if (document.getElementById('eraPagelessHint')) return;
    const bar = document.querySelector('.era-status, #statusBar, #teBanner');
    const el = document.createElement('div');
    el.id = 'eraPagelessHint';
    el.hidden = true;
    el.textContent = 'Pageless · continuous canvas · print remains paged';
    if (bar && bar.parentNode) bar.parentNode.insertBefore(el, bar.nextSibling);
    else document.body.appendChild(el);
  }

  handlers['insert.mention'] = mentionComment;
  handlers['view.pageless'] = togglePageless;
  handlers['insert.smartChip'] = insertSmartChip;
  handlers['file.pdfToolkit'] = pdfToolkit;

  /** DP-D: before print, remind pageless → paged */
  const prevPrint = handlers['file.print'];
  const prevPdf = handlers['file.pdf'];
  function withPagelessPrintNote(fn) {
    return function () {
      if (document.body.classList.contains('era-pageless')) {
        status('Print uses paged layout (pageless is screen-only)', false);
      }
      if (typeof fn === 'function') return fn.apply(this, arguments);
      window.print();
    };
  }
  if (prevPrint) handlers['file.print'] = withPagelessPrintNote(prevPrint);
  if (prevPdf) handlers['file.pdf'] = withPagelessPrintNote(prevPdf);

  injectStyles();
  injectHint();
  restorePageless();
  enhanceCommentRender();
  status('Waves NX–NC + DP-D Docs extras ready', false);
})();
