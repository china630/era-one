/* Waves NX–NC Presentations — real dual-target extras. Requires EraPresAPI. */
(function () {
  'use strict';

  function A() {
    return window.EraPresAPI || {};
  }

  function status(msg, err) {
    if (A().setAuthStatus) A().setAuthStatus(msg, !!err);
  }

  function RT() {
    return (A().RT && A().RT()) || window.EraRichText;
  }

  function insertQaSlide() {
    if (!A().getDeckId || !A().getDeckId()) {
      status('Open a deck first', true);
      return;
    }
    const body =
      'Questions / topics (static collect — not live polls):\n1.\n2.\n3.';
    if (A().addSlide) {
      A().addSlide({
        layout: 'qa',
        title: 'Audience Q&A',
        body: body,
      });
    } else {
      A().pushUndo && A().pushUndo();
      A().flushEditorToModel && A().flushEditorToModel();
      const deck = A().getDeck && A().getDeck();
      if (!deck) return;
      if (!Array.isArray(deck.slides)) deck.slides = [];
      const rt = RT();
      const id =
        typeof crypto !== 'undefined' && crypto.randomUUID
          ? crypto.randomUUID()
          : 'qa-' + Date.now().toString(36);
      const slide = {
        id: id,
        layout: 'qa',
        notes: '',
        title_frame: rt && rt.emptyFrame ? rt.emptyFrame('Audience Q&A') : { blocks: [] },
        body_frame:
          rt && rt.frameFromPlain
            ? rt.frameFromPlain(body)
            : { blocks: [{ id: 'b', inlines: [{ text: body }] }] },
        body2_frame: rt && rt.emptyFrame ? rt.emptyFrame('') : { blocks: [] },
      };
      deck.slides.push(slide);
      if (A().setSlideIndex) A().setSlideIndex(deck.slides.length - 1);
      A().renderAll && A().renderAll();
      A().scheduleSave && A().scheduleSave();
      A().pushLocalSlideOps && A().pushLocalSlideOps();
    }
    status('Q&A slide added (layout=qa; ≠ live polls)', false);
  }

  function embedSheetsSnapshot() {
    const s = A().currentSlide && A().currentSlide();
    if (!s) {
      status('Open a slide first', true);
      return;
    }
    const url = window.prompt('Drive / chart URL or label (stale-link)', '') || '';
    A().pushUndo && A().pushUndo();
    A().flushEditorToModel && A().flushEditorToModel();
    A().ensureSlideFrames && A().ensureSlideFrames(s);
    const line =
      '[ERA embed snapshot' +
      (url ? ': ' + url : '') +
      ' — not live Sheets; refresh manually]';
    const rt = RT();
    const prev =
      (rt && rt.framePlain && rt.framePlain(s.body_frame)) ||
      (s.body_frame && s.body_frame.blocks
        ? s.body_frame.blocks.map((b) => (b.inlines || []).map((i) => i.text || '').join('')).join('\n')
        : '');
    const text = (prev ? prev + '\n' : '') + line;
    s.body_frame = {
      blocks: text.split('\n').map((t, i) => ({
        id: 'emb' + i + '_' + Date.now().toString(36),
        inlines: [{ text: t }],
      })),
    };
    // Non-URL labels stay as badge via syncSlideImage (never break <img>).
    if (url) s.image_url = url;
    A().syncSlideImage && A().syncSlideImage();
    A().renderAll && A().renderAll();
    A().scheduleSave && A().scheduleSave();
    A().pushLocalSlideOps && A().pushLocalSlideOps();
    status('Embed snapshot on slide (stale-link; image_url=' + (url || '—') + ')', false);
  }

  function notesCoEditLive() {
    const solo = document.body.classList.contains('era-solo');
    const el = document.getElementById('speakerNotes');
    if (!el) {
      status('Speaker notes UI missing', true);
      return;
    }
    el.focus();
    el.placeholder = solo
      ? 'Solo notes (local .erap) — Class C, no multi-peer'
      : 'Notes sync via set_notes on deck co-edit…';
    let ban = document.getElementById('eraPresNotesBanner');
    if (!ban) {
      ban = document.createElement('div');
      ban.id = 'eraPresNotesBanner';
      ban.setAttribute(
        'style',
        'padding:.35rem .75rem;background:#e3f2fd;border-bottom:1px solid #90caf9;font-size:.8rem;'
      );
      el.parentNode && el.parentNode.insertBefore(ban, el);
    }
    ban.textContent = solo
      ? 'Speaker notes: Solo Class C (local only)'
      : 'Speaker notes: Class A set_notes co-edit path active';
    const s = A().currentSlide && A().currentSlide();
    if (s) {
      s.notes = el.value || s.notes || '';
      A().scheduleSave && A().scheduleSave();
      A().pushLocalSlideOps && A().pushLocalSlideOps();
    }
    if (!el._eraNxNotesBound) {
      el._eraNxNotesBound = true;
      el.addEventListener('input', () => {
        const cur = A().currentSlide && A().currentSlide();
        if (!cur) return;
        cur.notes = el.value || '';
        A().scheduleSave && A().scheduleSave();
        A().pushLocalSlideOps && A().pushLocalSlideOps();
      });
    }
    status(solo ? 'Notes co-edit: Solo Class C' : 'Notes co-edit: set_notes path live', false);
  }

  const handlers = {
    'slideshow.qa': insertQaSlide,
    'insert.sheetsEmbed': embedSheetsSnapshot,
    'collab.notesCoedit': notesCoEditLive,
  };

  document.addEventListener(
    'click',
    function (ev) {
      const btn = ev.target && ev.target.closest && ev.target.closest('[data-cmd]');
      if (!btn) return;
      const cmd = btn.getAttribute('data-cmd');
      const fn = handlers[cmd];
      if (!fn) return;
      ev.preventDefault();
      ev.stopPropagation();
      fn();
    },
    true
  );

  status('Presentations Wave NX–NC dual-target ready (Q&A · embed · notes co-edit)', false);
  window.EraPresWaveNX = { handlers: handlers };
})();
