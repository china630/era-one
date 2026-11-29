/* ADR-0028 — Office collaboration class banners (A/B/C). */
(function (global) {
  'use strict';

  var LABELS = {
    A: {
      short: 'Class A',
      banner:
        'Co-edit: <strong>fan-out / last-write lab</strong> (ADR-0028 Class A) — not Excel OT / CRDT.',
    },
    B: {
      short: 'Class B',
      banner:
        'Co-edit: <strong>OpLog + insert OT lite</strong> (ADR-0028 Class B) — not full CRDT / Word OT.',
    },
    C: {
      short: 'Class C',
      banner: 'Single-writer local (ADR-0028 Class C) — no multi-peer channel on Solo.',
    },
  };

  function normalize(c) {
    var u = String(c || '').toUpperCase();
    return LABELS[u] ? u : '';
  }

  function banner(cls) {
    var k = normalize(cls);
    return k ? LABELS[k].banner : '';
  }

  function syncClassLabel(cls) {
    var k = normalize(cls);
    return k ? LABELS[k].short : '';
  }

  function applyToElement(el, cls) {
    if (!el) return;
    var html = banner(cls);
    if (html) el.innerHTML = '<span>' + html + '</span>';
  }

  global.EraCollabHonesty = {
    banner: banner,
    syncClassLabel: syncClassLabel,
    applyToElement: applyToElement,
    LABELS: LABELS,
  };
})(typeof window !== 'undefined' ? window : globalThis);
