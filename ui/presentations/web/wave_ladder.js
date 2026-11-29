/* Waves PB–PF — Presentations H2H ladder (XL stubs · walls · lite→mid→deep). Requires EraPresAPI. */
(function () {
  'use strict';

  function A() {
    return window.EraPresAPI || {};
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

  function wall(feature) {
    honesty(
      'ERA wall — ' + feature + ' (closed / out of scope)',
      'Closed wall — not in the ERA Presentations product contour (air-gap / thin deck).\n' +
        'Out of scope: animation timeline · rich Morph engine · SmartArt · OLE · Designer cloud · Presenter coach · VBA · Add-ins/COM.\n' +
        'Use placeholders, Drive ACL, Solo .erap, and CSS motion lite instead.'
    );
  }

  /* ── PB: XL/Epic lite stubs ── */
  function passwordEncrypt() {
    honesty(
      'Protect / password encrypt',
      'Lite honesty: contour KMS/OS ACLs when provisioned — not PPT Crypto / CryptoPro twin.\n' +
        'Solo: OS file ACLs; Platform: Drive ACL. No password-in-.pptx claim.'
    );
  }

  function digitalSignature() {
    honesty(
      'Digital signature',
      'Lite honesty: use contour signing / Drive audit. Not a PowerPoint signature-line twin.'
    );
  }

  function spellCheck() {
    honesty(
      'Spell check',
      'Air-gap wordlists planned (Docs path). Presentations spell UI is honesty stub — not Hunspell twin.'
    );
  }

  function handoutMaster() {
    honesty(
      'Handout master view',
      'File → Handouts N-up print is live lite. Handout master designer ≠ Impress/PPT.'
    );
  }

  function customLayout() {
    honesty(
      'Custom layout designer',
      'Four layouts live (title_body / title_only / section / two_column). Custom layout designer is Epic honesty.'
    );
  }

  function layoutMasters() {
    honesty(
      'Edit layout masters',
      'Slide → Edit master covers deck placeholders + theme bg. Per-layout master pages ≠ Impress.'
    );
  }

  function insertTable() {
    const s = A().currentSlide && A().currentSlide();
    const RT = A().RT && A().RT();
    if (!s || !RT) {
      status('Open a slide first', true);
      return;
    }
    A().pushUndo && A().pushUndo();
    A().flushEditorToModel && A().flushEditorToModel();
    A().ensureSlideFrames && A().ensureSlideFrames(s);
    const tsv = 'A\tB\tC\n1\t2\t3\n4\t5\t6';
    const plain = (RT.framePlain(s.body_frame) || '') + (RT.framePlain(s.body_frame) ? '\n' : '') + tsv;
    s.body_frame = {
      blocks: plain.split('\n').map((line, i) => ({
        id: 'tbl' + i + '_' + Date.now().toString(36),
        inlines: [{ text: line }],
      })),
    };
    A().renderAll && A().renderAll();
    A().scheduleSave && A().scheduleSave();
    status('Table lite (TSV in body) ≠ PPT table engine', false);
  }

  function insertChart() {
    honesty(
      'Insert chart',
      'Lite stub: paste chart image from Tables export / Drive. ≠ DrawingML chart XML engine.'
    );
  }

  function insertShapes() {
    honesty(
      'Insert shapes',
      'Free-form canvas / shapes are Epic — thin deck uses placeholders + image slot only.'
    );
  }

  function insertTextBox() {
    honesty(
      'Insert text box (free)',
      'Title/body/body2 placeholders cover text. Free text boxes need canvas engine (Epic).'
    );
  }

  function insertVideo() {
    honesty('Insert video', 'Air-gap media policy — no cloud video. Link/image stub only.');
  }

  function insertAudio() {
    honesty('Insert audio', 'Air-gap — audio embed not in thin deck.');
  }

  function insertMath() {
    honesty('Insert equation / Math', 'OMML/MathML out of thin deck. Use Unicode / image.');
  }

  function objectAlign() {
    honesty('Object align / distribute', 'Needs free objects — placeholder deck only.');
  }

  function zOrder() {
    honesty('Bring forward / send back', 'Needs free objects / z-stack — out of thin deck.');
  }

  function groupUngroup() {
    honesty('Group / ungroup', 'Epic — free-object canvas required.');
  }

  function shapeFill() {
    honesty('Shape fill / stroke / effects', 'Epic — use slide background / theme panel.');
  }

  function emphasisExit() {
    honesty(
      'Emphasis / exit effects',
      'Appear stagger is live. Emphasis/exit packs are XL honesty — not animation timeline.'
    );
  }

  function motionPaths() {
    honesty('Motion paths', 'Epic — not in CSS motion lite.');
  }

  function triggerSeq() {
    honesty('Trigger / on-click sequence', 'XL honesty — Present uses slide-level appear only.');
  }

  function compareDecks() {
    honesty('Compare / merge decks', 'Epic — use Drive versions / export diff externally.');
  }

  function coEdit() {
    honesty(
      'Realtime co-edit',
      'PRD Out for Pres. Drive PutVersion + Solo local are live. No WS fan-out / OT yet — honesty wall until epic.'
    );
  }

  function conflictHonesty() {
    honesty(
      'Conflict / OpLog honesty',
      'Needs co-edit first. Today: last PutVersion wins; banner when engine adds OpLog.'
    );
  }

  function pptxMasters() {
    honesty(
      'PPTX transitions / masters fidelity',
      'Import drops masters/transitions/shapes (honesty banner). Export covers text/notes/image/bg lite.'
    );
  }

  function pptxShapes() {
    honesty('PPTX shapes / DrawingML', 'Epic — sovereign engine does not claim DrawingML twin.');
  }

  function freeCanvas() {
    honesty(
      'True free-form canvas',
      'Thin deck = placeholders by design. Free canvas is Epic architecture, not Wave PB lite.'
    );
  }

  /* ── PC–PF deepen ── */
  function deepenAbout() {
    honesty(
      'ERA Presentations depth (Waves PA–PF + NX–NC extras)',
      'Scenario depth ladder + donor extras (Q&A layout · embed snapshot · notes co-edit).\n' +
        '• Thin deck placeholders + CSS motion — not PowerPoint Morph / DrawingML\n' +
        '• pptx/odp progressive — honesty banners on drop\n' +
        '• Co-edit Class A notes (set_notes); Solo Class C\n' +
        '• Walls: animation timeline · Morph engine · SmartArt · OLE · Designer · coach · VBA · Add-ins'
    );
  }

  function bannerDeep() {
    const ban = document.getElementById('teBanner');
    if (ban) {
      ban.innerHTML =
        '<span>ERA Presentations — thin deck in your contour (<strong>not PowerPoint</strong>). Waves <strong>PA–PF</strong> + <strong>NX–NC</strong> extras. Closed walls (OOS): Morph · timeline · SmartArt · VBA · Designer.</span>' +
        '<button type="button" class="era-banner-dismiss" data-dismiss="1" aria-label="Dismiss">✕</button>';
    }
    status('Waves PA–PF + NX–NC extras active (honest deep ≠ PPT twin)', false);
  }

  function presenterDeep() {
    honesty(
      'Presenter view',
      'Notes strip + keyboard nav are deep for ERA model. Dual-monitor Presenter View / laser ink remain honesty walls vs PPT.'
    );
  }

  function morphDeep() {
    honesty(
      'Morph transition',
      'CSS morph lite persists on slide — honest deep for ERA motion model. ≠ PowerPoint / Google Morph object engine (wall).'
    );
  }

  function pptxRoundtripDeep() {
    honesty(
      'PPTX text/notes/image roundtrip',
      'golden_pptx subset + multi-slide export/import progressive. deep ≠ full OOXML fidelity.'
    );
  }

  function odpRoundtripDeep() {
    honesty(
      'ODP roundtrip',
      'Export thicker (notes/cols/marks). Import honesty in PA — deepen when import_odp lands.'
    );
  }

  function masterDeep() {
    honesty(
      'Edit slide master',
      'Deck placeholders + default layout + theme bg sync — honest deep for ERA master lite. ≠ Impress master pages.'
    );
  }

  function airGapDeep() {
    status('Air-gap invariant deep: no phone-home / Designer / cloud coach', false);
  }

  const handlers = {
    'file.password': passwordEncrypt,
    'file.signature': digitalSignature,
    'edit.spell': spellCheck,
    'view.handoutMaster': handoutMaster,
    'slide.customLayout': customLayout,
    'slide.layoutMasters': layoutMasters,
    'insert.table': insertTable,
    'insert.chart': insertChart,
    'insert.shapes': insertShapes,
    'insert.textbox': insertTextBox,
    'insert.video': insertVideo,
    'insert.audio': insertAudio,
    'insert.math': insertMath,
    'insert.smartart': () => wall('SmartArt / org chart'),
    'insert.ole': () => wall('OLE / embedded objects'),
    'format.alignObjects': objectAlign,
    'format.zOrder': zOrder,
    'format.group': groupUngroup,
    'format.shapeFill': shapeFill,
    'design.designer': () => wall('Designer / AI layout suggestions'),
    'animations.emphasis': emphasisExit,
    'animations.paths': motionPaths,
    'animations.timeline': () => wall('Animation pane / timeline'),
    'animations.trigger': triggerSeq,
    'animations.morphWall': () => wall('Rich Morph object morph'),
    'slideshow.coach': () => wall('Presenter coach / AI tips'),
    'slideshow.presenterDeep': presenterDeep,
    // NX–NC extras owned by wave_nx.js (Q&A · embed snapshot · notes co-edit)
    'review.compare': compareDecks,
    'collab.coedit': coEdit,
    'collab.conflict': conflictHonesty,
    'engine.pptxMasters': pptxMasters,
    'engine.pptxShapes': pptxShapes,
    'engine.vba': () => wall('VBA / macros / ActiveX'),
    'engine.addins': () => wall('Add-ins / COM / Office.js'),
    'engine.canvas': freeCanvas,
    'engine.pptxRoundtrip': pptxRoundtripDeep,
    'engine.odpRoundtrip': odpRoundtripDeep,
    'engine.airgap': airGapDeep,
    'slide.masterDeep': masterDeep,
    'transition.morphDeep': morphDeep,
    'help.depthLadder': deepenAbout,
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
  }

  function init() {
    wire();
    bannerDeep();
  }

  window.EraPresWaveLadder = { handlers: handlers, init: init };
  init();
})();
