/* Wave PA — Presentations H2H none/ui + S/M/L → lite. Requires EraPresAPI. */
(function () {
  'use strict';

  function A() {
    return window.EraPresAPI || {};
  }

  const KEY = 'era_pres_wave_pa';
  const state = {
    formatPainter: null,
    outline: false,
    rulers: false,
    guides: false,
    kiosk: false,
    timedMs: 0,
    slideSize: '16:9',
    handoutN: 1,
    printHeader: '',
    printFooter: '',
    showSlideNum: true,
  };
  let kioskTimer = null;
  let painterArmed = false;

  function load() {
    try {
      Object.assign(state, JSON.parse(localStorage.getItem(KEY) || '{}'));
    } catch (_) {}
  }
  function save() {
    try {
      localStorage.setItem(KEY, JSON.stringify(state));
    } catch (_) {}
  }

  function status(msg, err) {
    if (A().setAuthStatus) A().setAuthStatus(msg, !!err);
  }

  function honesty(title, message) {
    if (window.EraOfficeShell && EraOfficeShell.confirmAction) {
      void EraOfficeShell.confirmAction({ title: title, message: message });
    } else {
      status(title + ': ' + message, true);
    }
  }

  function toggleHideSlide() {
    const s = A().currentSlide && A().currentSlide();
    if (!s) {
      status('Open a deck first', true);
      return;
    }
    A().pushUndo && A().pushUndo();
    A().flushEditorToModel && A().flushEditorToModel();
    s.hidden = !s.hidden;
    A().scheduleSave && A().scheduleSave();
    A().renderAll && A().renderAll();
    status(s.hidden ? 'Slide hidden (skipped in Present/print)' : 'Slide unhidden', false);
  }

  function findReplace() {
    const find = window.prompt('Find text', '');
    if (find == null || !String(find).trim()) return;
    const repl = window.prompt('Replace with', '');
    if (repl == null) return;
    const deck = A().getDeck && A().getDeck();
    const RT = A().RT && A().RT();
    if (!deck || !deck.slides) return;
    A().pushUndo && A().pushUndo();
    A().flushEditorToModel && A().flushEditorToModel();
    let n = 0;
    const needle = String(find);
    deck.slides.forEach((s) => {
      A().ensureSlideFrames && A().ensureSlideFrames(s);
      ['title_frame', 'body_frame', 'body2_frame'].forEach((fk) => {
        const frame = s[fk];
        if (!frame || !frame.blocks) return;
        frame.blocks.forEach((b) => {
          (b.inlines || []).forEach((sp) => {
            if (!sp.text || sp.text.indexOf(needle) < 0) return;
            const before = sp.text;
            sp.text = before.split(needle).join(repl);
            if (sp.text !== before) n++;
          });
        });
      });
      if ((s.notes || '').indexOf(needle) >= 0) {
        s.notes = String(s.notes).split(needle).join(repl);
        n++;
      }
    });
    A().renderAll && A().renderAll();
    A().scheduleSave && A().scheduleSave();
    status('Replace lite: ' + n + ' change(s) (≠ PPT wildcards)', false);
    void RT;
  }

  function toggleMark(markKey) {
    const ctx = A().activeBlockContext && A().activeBlockContext();
    const RT = A().RT && A().RT();
    if (!ctx || !RT) {
      status('Select text in a slide', true);
      return;
    }
    const range = A().selectionOrTypingRange && A().selectionOrTypingRange(ctx);
    if (!range) {
      status('Select a range for ' + markKey, true);
      return;
    }
    let allOn = true;
    let acc = 0;
    for (const sp of ctx.block.inlines || []) {
      const a = acc;
      const b = acc + (sp.text || '').length;
      acc = b;
      if (b <= range.start || a >= range.end) continue;
      if (!sp[markKey]) allOn = false;
    }
    const nextVal = !allOn;
    const patch = {};
    patch[markKey] = nextVal;
    A().pushUndo && A().pushUndo();
    ctx.block.inlines = RT.applyMarksRangeLocal(ctx.block.inlines, range.start, range.end, patch);
    if (ctx.el) ctx.el.innerHTML = RT.renderInlineHtml(ctx.block);
    const op = {
      type: 'set_marks_range',
      block_id: ctx.block.id,
      start: range.start,
      end: range.end,
    };
    op[markKey] = nextVal;
    A().sendFrameOp && A().sendFrameOp(ctx.frameKey, op);
    A().scheduleSave && A().scheduleSave();
    status(markKey + ' ' + (nextVal ? 'on' : 'off'), false);
  }

  function clearFormatting() {
    const ctx = A().activeBlockContext && A().activeBlockContext();
    const RT = A().RT && A().RT();
    if (!ctx || !RT) return;
    const range = A().selectionOrTypingRange && A().selectionOrTypingRange(ctx);
    if (!range) {
      status('Select text to clear formatting', true);
      return;
    }
    A().pushUndo && A().pushUndo();
    ctx.block.inlines = RT.applyMarksRangeLocal(ctx.block.inlines, range.start, range.end, {
      bold: false,
      italic: false,
      underline: false,
      strike: false,
      link_url: '',
      font_size_pt: null,
      font_family: null,
    });
    if (ctx.block.list_type) ctx.block.list_type = '';
    if (ctx.el) ctx.el.innerHTML = RT.renderInlineHtml(ctx.block);
    A().sendFrameOp &&
      A().sendFrameOp(ctx.frameKey, {
        type: 'set_marks_range',
        block_id: ctx.block.id,
        start: range.start,
        end: range.end,
        bold: false,
        italic: false,
      });
    A().scheduleSave && A().scheduleSave();
    status('Clear formatting lite', false);
  }

  function setListType(kind) {
    const ctx = A().activeBlockContext && A().activeBlockContext();
    if (!ctx) {
      status('Select a body/title block', true);
      return;
    }
    A().pushUndo && A().pushUndo();
    ctx.block.list_type = kind || '';
    A().sendFrameOp &&
      A().sendFrameOp(ctx.frameKey, {
        type: 'set_block_format',
        block_id: ctx.block.id,
        list_type: kind || '',
      });
    A().renderAll && A().renderAll();
    A().scheduleSave && A().scheduleSave();
    status(kind ? 'List: ' + kind + ' (lite)' : 'List cleared', false);
  }

  function insertHyperlink() {
    const ctx = A().activeBlockContext && A().activeBlockContext();
    const RT = A().RT && A().RT();
    if (!ctx || !RT) {
      status('Select text for hyperlink', true);
      return;
    }
    const range = A().selectionOrTypingRange && A().selectionOrTypingRange(ctx);
    if (!range) {
      status('Select a range first', true);
      return;
    }
    const url = window.prompt('Hyperlink URL (https://…)', 'https://');
    if (url == null || !String(url).trim()) return;
    A().pushUndo && A().pushUndo();
    ctx.block.inlines = RT.applyMarksRangeLocal(ctx.block.inlines, range.start, range.end, {
      link_url: String(url).trim(),
    });
    if (ctx.el) ctx.el.innerHTML = RT.renderInlineHtml(ctx.block);
    A().sendFrameOp &&
      A().sendFrameOp(ctx.frameKey, {
        type: 'set_marks_range',
        block_id: ctx.block.id,
        start: range.start,
        end: range.end,
        link_url: String(url).trim(),
      });
    A().scheduleSave && A().scheduleSave();
    status('Hyperlink lite applied', false);
  }

  function insertSymbol() {
    const ch = window.prompt('Insert symbol (single character)', '•');
    if (ch == null || !ch) return;
    const ctx = A().activeBlockContext && A().activeBlockContext();
    const RT = A().RT && A().RT();
    if (!ctx || !RT) {
      status('Focus a text frame first', true);
      return;
    }
    A().pushUndo && A().pushUndo();
    const range = (A().selectionOrTypingRange && A().selectionOrTypingRange(ctx)) || {
      start: (RT.framePlain(ctx.frame) || '').length,
      end: (RT.framePlain(ctx.frame) || '').length,
    };
    A().sendFrameOp &&
      A().sendFrameOp(ctx.frameKey, {
        type: 'insert_text',
        block_id: ctx.block.id,
        offset: range.start,
        text: ch.slice(0, 4),
      });
    const plain = (ctx.block.inlines || []).map((sp) => sp.text || '').join('');
    const before = plain.slice(0, range.start);
    const after = plain.slice(range.end);
    ctx.block.inlines = [{ text: before + ch.slice(0, 4) + after }];
    if (ctx.el) ctx.el.innerHTML = RT.renderInlineHtml(ctx.block);
    A().scheduleSave && A().scheduleSave();
    status('Symbol inserted', false);
  }

  function formatPainter() {
    const ctx = A().activeBlockContext && A().activeBlockContext();
    if (!ctx) {
      status('Select text to copy format', true);
      return;
    }
    const sp = (ctx.block.inlines || [])[0] || {};
    state.formatPainter = {
      bold: !!sp.bold,
      italic: !!sp.italic,
      underline: !!sp.underline,
      font_family: sp.font_family || null,
      font_size_pt: sp.font_size_pt || null,
      align: ctx.block.align || 'left',
    };
    painterArmed = true;
    save();
    status('Format Painter armed — select target text, then Format → Apply painter', false);
  }

  function applyPainter() {
    if (!state.formatPainter) {
      status('Arm Format Painter first', true);
      return;
    }
    const ctx = A().activeBlockContext && A().activeBlockContext();
    const RT = A().RT && A().RT();
    const range = A().selectionOrTypingRange && A().selectionOrTypingRange(ctx);
    if (!ctx || !RT || !range) {
      status('Select target range', true);
      return;
    }
    A().pushUndo && A().pushUndo();
    ctx.block.inlines = RT.applyMarksRangeLocal(
      ctx.block.inlines,
      range.start,
      range.end,
      state.formatPainter
    );
    if (state.formatPainter.align) {
      ctx.block.align = state.formatPainter.align;
      if (ctx.el) ctx.el.style.textAlign = state.formatPainter.align;
    }
    if (ctx.el) ctx.el.innerHTML = RT.renderInlineHtml(ctx.block);
    A().scheduleSave && A().scheduleSave();
    painterArmed = false;
    status('Format Painter applied (lite)', false);
  }

  function textColor() {
    const color = window.prompt('Text color (CSS)', '#0b5fff');
    if (color == null) return;
    const ctx = A().activeBlockContext && A().activeBlockContext();
    if (!ctx || !ctx.el) return;
    ctx.el.style.color = color;
    status('Text color lite (CSS; ≠ theme XML)', false);
  }

  function lineSpacing() {
    const v = window.prompt('Line spacing (e.g. 1.15 / 1.5 / 2)', '1.5');
    if (v == null) return;
    const canvas = document.querySelector('.slide-canvas');
    if (canvas) canvas.style.lineHeight = String(v);
    status('Line spacing lite on stage (CSS)', false);
  }

  function toggleOutline() {
    state.outline = !state.outline;
    save();
    const ws = document.getElementById('workspace');
    if (ws) ws.classList.toggle('era-outline-view', state.outline);
    status(state.outline ? 'Outline view lite' : 'Normal view', false);
  }

  function toggleRulers() {
    state.rulers = !state.rulers;
    save();
    document.body.classList.toggle('era-pres-rulers', state.rulers);
    status(state.rulers ? 'Rulers lite on' : 'Rulers off', false);
  }

  function toggleGuides() {
    state.guides = !state.guides;
    save();
    document.body.classList.toggle('era-pres-guides', state.guides);
    status(state.guides ? 'Guides/snap lite on' : 'Guides off', false);
  }

  function focusZoom() {
    const z = document.getElementById('zoomSelect');
    if (z) {
      z.focus();
      status('Zoom control focused', false);
    }
  }

  function slideSize() {
    const pick = window.prompt('Slide size: 16:9 or 4:3', state.slideSize || '16:9');
    if (!pick) return;
    state.slideSize = pick.indexOf('4') === 0 ? '4:3' : '16:9';
    save();
    const canvas = document.querySelector('.slide-canvas');
    const ps = document.getElementById('presentSlide');
    const ar = state.slideSize === '4:3' ? '4 / 3' : '16 / 9';
    if (canvas) canvas.style.aspectRatio = ar;
    if (ps) ps.style.aspectRatio = ar;
    status('Slide size ' + state.slideSize + ' (CSS lite)', false);
  }

  function resetSlide() {
    const s = A().currentSlide && A().currentSlide();
    const deck = A().getDeck && A().getDeck();
    if (!s || !deck) return;
    A().pushUndo && A().pushUndo();
    A().flushEditorToModel && A().flushEditorToModel();
    s.layout = deck.default_layout || 'title_body';
    const RT = A().RT && A().RT();
    if (RT) {
      s.title_frame = RT.frameFromPlain
        ? RT.frameFromPlain(deck.master_title_placeholder || 'Title')
        : s.title_frame;
      if (!RT.frameFromPlain) {
        s.title_frame = { blocks: [{ id: 't', inlines: [{ text: deck.master_title_placeholder || 'Title' }] }] };
        s.body_frame = { blocks: [{ id: 'b', inlines: [{ text: deck.master_body_placeholder || '' }] }] };
      }
    }
    s.background = null;
    A().renderAll && A().renderAll();
    A().scheduleSave && A().scheduleSave();
    status('Reset slide placeholders lite', false);
  }

  function propertiesDlg() {
    const deck = A().getDeck && A().getDeck();
    if (!deck) return;
    const name = window.prompt('Deck title / name', deck.name || '');
    if (name == null) return;
    const author = window.prompt('Author', deck.author || '');
    if (author == null) return;
    const subject = window.prompt('Subject', deck.subject || '');
    if (subject == null) return;
    A().pushUndo && A().pushUndo();
    deck.name = name;
    deck.author = author || '';
    deck.subject = subject || '';
    const titleEl = document.getElementById('deckTitle');
    if (titleEl) titleEl.value = name;
    A().scheduleSave && A().scheduleSave();
    status('Properties saved (lite metadata)', false);
  }

  function headerFooter() {
    state.printHeader = window.prompt('Print header', state.printHeader || '') || '';
    state.printFooter = window.prompt('Print footer', state.printFooter || '') || '';
    const num = window.confirm('Show slide numbers in print?');
    state.showSlideNum = !!num;
    save();
    status('Header/footer lite stored for print', false);
  }

  function insertDate() {
    const s = A().currentSlide && A().currentSlide();
    if (!s) return;
    A().pushUndo && A().pushUndo();
    A().flushEditorToModel && A().flushEditorToModel();
    const d = new Date().toLocaleDateString();
    s.notes = (s.notes ? s.notes + '\n' : '') + 'Date: ' + d;
    A().renderAll && A().renderAll();
    A().scheduleSave && A().scheduleSave();
    status('Date field lite → notes', false);
  }

  function handoutsPrint() {
    const n = parseInt(window.prompt('Handouts N-up (2 / 4 / 6)', '4'), 10) || 4;
    state.handoutN = [2, 4, 6].indexOf(n) >= 0 ? n : 4;
    save();
    window.EraPresPrint = { mode: 'handouts', n: state.handoutN };
    document.body.setAttribute('data-handout-n', String(state.handoutN));
    A().printSetup && A().printSetup();
    status('Handouts print lite (' + state.handoutN + '-up) ≠ PPT handout master', false);
    setTimeout(() => {
      window.EraPresPrint = { mode: 'slides' };
    }, 2000);
  }

  function applyTransitionAll() {
    A().applyMotionToSlide && A().applyMotionToSlide(true);
  }

  function timedAdvance() {
    const sec = parseFloat(window.prompt('Auto-advance seconds (0=off)', String((state.timedMs || 0) / 1000)));
    if (sec == null || isNaN(sec)) return;
    state.timedMs = Math.max(0, sec) * 1000;
    save();
    status(
      state.timedMs
        ? 'Timed advance ' + sec + 's (starts with Present / kiosk)'
        : 'Timed advance off',
      false
    );
  }

  function toggleKiosk() {
    state.kiosk = !state.kiosk;
    save();
    status(state.kiosk ? 'Kiosk mode on — Present will loop / lock Esc' : 'Kiosk off', false);
    if (state.kiosk && A().isPresenting && A().isPresenting()) startKioskTimer();
    else clearKioskTimer();
  }

  function clearKioskTimer() {
    if (kioskTimer) {
      clearInterval(kioskTimer);
      kioskTimer = null;
    }
  }

  function startKioskTimer() {
    clearKioskTimer();
    const ms = state.timedMs || 5000;
    kioskTimer = setInterval(() => {
      if (!A().isPresenting || !A().isPresenting()) {
        clearKioskTimer();
        return;
      }
      const deck = A().getDeck && A().getDeck();
      const idx = A().getSlideIndex && A().getSlideIndex();
      if (!deck) return;
      let next = idx + 1;
      while (next < deck.slides.length && deck.slides[next].hidden) next++;
      if (next >= deck.slides.length) {
        if (state.kiosk) {
          const first = deck.slides.findIndex((s) => !s.hidden);
          if (first >= 0) {
            A().setSlideIndex && A().setSlideIndex(first);
            A().renderAll && A().renderAll();
            A().goSlide && A().goSlide(0);
          }
        }
        return;
      }
      A().goSlide && A().goSlide(1);
    }, ms);
  }

  window.EraPresKiosk = {
    clear: clearKioskTimer,
    maybeStart: function () {
      if ((state.kiosk || state.timedMs > 0) && A().isPresenting && A().isPresenting()) {
        startKioskTimer();
      }
    },
    isKiosk: () => state.kiosk,
  };

  function blackWhiteToggle(mode) {
    const el = document.getElementById('presentBlackout');
    if (!el || !A().isPresenting || !A().isPresenting()) {
      status('Start Present first (B/W blackout)', true);
      return;
    }
    if (el.hidden) {
      el.hidden = false;
      el.classList.toggle('white', mode === 'white');
      status(mode === 'white' ? 'White screen' : 'Black screen', false);
    } else if ((mode === 'white') === el.classList.contains('white')) {
      el.hidden = true;
    } else {
      el.classList.toggle('white', mode === 'white');
    }
  }

  function pasteSpecial() {
    honesty(
      'Paste special',
      'Lite: use browser paste into frames. Keep-source / OOXML paste special is not a twin — Wave PA honesty.'
    );
  }

  function selectAllFrames() {
    const root = document.querySelector('.slide-canvas');
    if (!root) return;
    const sel = window.getSelection();
    const range = document.createRange();
    range.selectNodeContents(root);
    sel.removeAllRanges();
    sel.addRange(range);
    status('Select all frames lite (text only — no free objects)', false);
  }

  function duplicateObjects() {
    honesty(
      'Duplicate selection / objects',
      'Free objects are out of thin-deck scope. Use Slide → Duplicate slide for whole-slide copy.'
    );
  }

  function importOdpHonesty() {
    honesty(
      'Import ODP',
      'Export ODP is live (ERA+). Import ODP is lite honesty for Wave PA — use PPTX import or native .erap.\n' +
        'Full ODP roundtrip deepens in later waves.'
    );
  }

  function packagePortable() {
    honesty(
      'Package for CD / portable',
      'Prefer Solo SKU portable folder (era-office-presentations) — not a PPT Package for CD twin.'
    );
  }

  function notesMaster() {
    honesty(
      'Notes master view',
      'Speaker notes pane is live. Notes master layout designer is lite honesty (≠ Impress notes master).'
    );
  }

  function brandKit() {
    honesty(
      'Brand kit',
      'Use Theme panel + master placeholders for org look. Packaged brand kit XML is later / gov pack.'
    );
  }

  function themeTokens() {
    honesty(
      'Theme colors / fonts',
      'Theme panel applies deck background presets. Full theme XML tokens ≠ PowerPoint theme engine — honest lite.'
    );
  }

  function transitionDuration() {
    const ms = window.prompt('Transition CSS duration (ms)', '450');
    if (ms == null) return;
    document.documentElement.style.setProperty('--era-tr-ms', String(parseInt(ms, 10) || 450) + 'ms');
    status('Transition duration lite (CSS)', false);
  }

  function transitionSound() {
    honesty('Transition sound', 'Air-gap: no phone-home audio CDN. Transition sound not in thin deck.');
  }

  function animationPainter() {
    honesty(
      'Animation painter',
      'Appear stagger is per-slide. Animation painter / timeline is a wall (OSS-Delta NEVER).'
    );
  }

  function laserPen() {
    honesty('Laser / pen', 'Lite: use OS pointer. On-slide ink annotation not in thin deck.');
  }

  function rehearsal() {
    honesty('Rehearsal timings', 'Use timed advance / kiosk lite. Rehearsal recorder ≠ PowerPoint.');
  }

  function customShow() {
    honesty(
      'Custom show',
      'Hide slides (Slide → Hide) to skip in Present. Named custom-show subsets are lite honesty.'
    );
  }

  function rotateFlip() {
    honesty('Rotate / flip', 'Needs free objects / shapes — out of placeholder thin deck (Wave PB stub).');
  }

  function wordArt() {
    honesty('WordArt / text effects', 'Use bold/italic/font size. WordArt engine not in scope.');
  }

  function screenshot() {
    honesty('Screenshot / screen clip', 'Insert image from Drive or URL instead (air-gap).');
  }

  function actionButtons() {
    honesty('Action buttons', 'Hyperlink lite covers click-through. Action button shapes later.');
  }

  function qrCode() {
    honesty('QR / barcode', 'Gov nice-to-have — insert as image from contour generator when needed.');
  }

  function imageCrop() {
    honesty(
      'Image crop / resize',
      'Single slide image slot is live. Crop/wrap engine is lite honesty for Wave PA.'
    );
  }

  function threadedResolve() {
    honesty(
      'Threaded comments resolve',
      'Comments append to speaker notes. Threaded resolve UI deepens with collab — lite honesty.'
    );
  }

  function restrictEditing() {
    honesty(
      'Restrict editing',
      'Use Drive ACL (Share → Manage ACL). In-deck restrict editing is not a Word/PPT twin.'
    );
  }

  function aiSummarize() {
    status('Office AI Summarize — open /office-ai/ with deck context (Platform handoff lite)', false);
    try {
      location.href = '/office-ai/?from=presentations';
    } catch (_) {}
  }

  function aiRewrite() {
    status('AI Rewrite — Docs-class handoff via Office AI (selection not in-deck)', false);
    try {
      location.href = '/office-ai/?from=presentations&mode=rewrite';
    } catch (_) {}
  }

  function presenceLite() {
    status('Presence roster: Platform co-edit not started for Pres — Solo is local-only', false);
  }

  function commsIntent() {
    status('Comms edit-intent links: suite hook lite (deepen like Docs Wave G)', false);
  }

  const handlers = {
    'slide.hide': toggleHideSlide,
    'edit.replace': findReplace,
    'edit.pasteSpecial': pasteSpecial,
    'edit.selectAll': selectAllFrames,
    'edit.duplicateObjects': duplicateObjects,
    'edit.formatPainter': formatPainter,
    'edit.applyPainter': applyPainter,
    'format.italic': () => toggleMark('italic'),
    'format.underline': () => toggleMark('underline'),
    'format.strike': () => toggleMark('strike'),
    'format.clear': clearFormatting,
    'format.color': textColor,
    'format.bullets': () => setListType('bullet'),
    'format.numbered': () => setListType('number'),
    'format.lineSpacing': lineSpacing,
    'insert.hyperlink': insertHyperlink,
    'insert.symbol': insertSymbol,
    'insert.headerFooter': headerFooter,
    'insert.date': insertDate,
    'insert.screenshot': screenshot,
    'insert.action': actionButtons,
    'insert.qr': qrCode,
    'insert.imageCrop': imageCrop,
    'view.outline': toggleOutline,
    'view.zoom': focusZoom,
    'view.rulers': toggleRulers,
    'view.guides': toggleGuides,
    'view.notesMaster': notesMaster,
    'slide.size': slideSize,
    'slide.reset': resetSlide,
    'slide.transitionAll': applyTransitionAll,
    'file.properties': propertiesDlg,
    'file.handouts': handoutsPrint,
    'file.importOdp': importOdpHonesty,
    'file.package': packagePortable,
    'design.brandKit': brandKit,
    'design.themeTokens': themeTokens,
    'transition.duration': transitionDuration,
    'transition.sound': transitionSound,
    'transition.timed': timedAdvance,
    'slideshow.kiosk': toggleKiosk,
    'slideshow.black': () => blackWhiteToggle('black'),
    'slideshow.white': () => blackWhiteToggle('white'),
    'slideshow.laser': laserPen,
    'slideshow.rehearsal': rehearsal,
    'slideshow.customShow': customShow,
    'animations.painter': animationPainter,
    'format.rotate': rotateFlip,
    'format.wordArt': wordArt,
    'review.threaded': threadedResolve,
    'review.restrict': restrictEditing,
    'review.aiSum': aiSummarize,
    'review.aiRewrite': aiRewrite,
    'collab.presence': presenceLite,
    'collab.comms': commsIntent,
  };

  function wire() {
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
        fn(btn);
      },
      true
    );

    document.addEventListener('keydown', function (ev) {
      if (!A().isPresenting || !A().isPresenting()) return;
      if (ev.key === 'b' || ev.key === 'B') {
        ev.preventDefault();
        blackWhiteToggle('black');
      }
      if (ev.key === 'w' || ev.key === 'W') {
        ev.preventDefault();
        blackWhiteToggle('white');
      }
      if (ev.key === 'Escape' && state.kiosk) {
        ev.preventDefault();
        ev.stopPropagation();
        status('Kiosk: Esc locked — exit via toolbar/menu', true);
      }
    });

    const origStart = A().startPresent;
    if (typeof origStart === 'function' && !A()._paWrappedPresent) {
      // Hook after Present starts for kiosk/timer.
      document.addEventListener(
        'click',
        function (ev) {
          const t = ev.target && ev.target.closest && ev.target.closest('[data-cmd="view.present"], #presentBtn');
          if (!t) return;
          setTimeout(() => {
            if (window.EraPresKiosk) EraPresKiosk.maybeStart();
          }, 100);
        },
        true
      );
      A()._paWrappedPresent = true;
    }
  }

  function init() {
    load();
    wire();
    if (state.slideSize === '4:3') {
      const canvas = document.querySelector('.slide-canvas');
      if (canvas) canvas.style.aspectRatio = '4 / 3';
    }
    if (state.rulers) document.body.classList.add('era-pres-rulers');
    if (state.guides) document.body.classList.add('era-pres-guides');
  }

  window.EraPresWavePA = { handlers: handlers, init: init, state: state };
  init();
})();
