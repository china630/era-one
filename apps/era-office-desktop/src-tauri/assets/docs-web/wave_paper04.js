/* R04 — Header/Footer + Section props dialog (PAPER-04 remediation). */
(function () {
  'use strict';

  function ensureSectionUi() {
    if (document.getElementById('paper04SectionBtn')) return;
    const tb = document.getElementById('toolbar') || document.querySelector('.era-toolbar');
    if (!tb) return;
    const btn = document.createElement('button');
    btn.id = 'paper04SectionBtn';
    btn.type = 'button';
    btn.className = 'era-btn';
    btn.textContent = 'Section…';
    btn.title = 'Section margins / orientation (R04)';
    btn.onclick = openSectionDialog;
    tb.appendChild(btn);

    const prev = document.createElement('button');
    prev.id = 'paper04PreviewBtn';
    prev.type = 'button';
    prev.className = 'era-btn';
    prev.textContent = 'Print preview HF';
    prev.title = 'Show header/footer preview';
    prev.onclick = showHfPreview;
    tb.appendChild(prev);
  }

  function openSectionDialog() {
    if (typeof docState === 'undefined') return;
    if (!docState.sections) docState.sections = [];
    const orient = prompt('Section orientation (portrait|landscape)', 'portrait');
    if (orient == null) return;
    const margins = prompt('Section margins mm', '20');
    if (margins == null) return;
    const sec = {
      id: 'sec-' + Date.now(),
      orientation: orient || 'portrait',
      margins_mm: parseInt(margins, 10) || 20,
      restart_page_numbers: false,
    };
    docState.sections.push(sec);
    if (typeof sendOp === 'function') {
      sendOp({ type: 'set_sections', sections: docState.sections });
    } else if (typeof scheduleSave === 'function') {
      scheduleSave();
    }
    if (typeof setAuthStatus === 'function') {
      setAuthStatus('Section props saved (PDF uses orient/margins)', false);
    }
  }

  function showHfPreview() {
    if (typeof docState === 'undefined') return;
    const host = document.querySelector('main.era-main') || document.body;
    let pane = document.getElementById('paper04HfPreview');
    if (!pane) {
      pane = document.createElement('div');
      pane.id = 'paper04HfPreview';
      pane.className = 'era-banner-warn';
      host.insertBefore(pane, host.firstChild);
    }
    const h = (docState.header && docState.header.text) || '(no header)';
    const f = (docState.footer && docState.footer.text) || '(no footer)';
    const pn = docState.footer && docState.footer.page_numbers ? ' · page# on' : '';
    pane.innerHTML =
      '<strong>Print preview HF</strong><br/>Header: ' +
      h +
      '<br/>Footer: ' +
      f +
      pn +
      ' <em>(≠ Word layout twin)</em>';
  }

  function pushHfOp() {
    if (typeof docState === 'undefined') return;
    if (typeof sendOp === 'function') {
      sendOp({
        type: 'set_header_footer',
        header_text: (docState.header && docState.header.text) || '',
        footer_text: (docState.footer && docState.footer.text) || '',
        footer_page_numbers: !!(docState.footer && docState.footer.page_numbers),
        header_page_numbers: !!(docState.header && docState.header.page_numbers),
        different_first: !!(docState.header && docState.header.different_first),
      });
    }
  }

  document.addEventListener('DOMContentLoaded', function () {
    ensureSectionUi();
    ['headerInput', 'footerInput'].forEach(function (id) {
      const el = document.getElementById(id);
      if (el) el.addEventListener('change', pushHfOp);
    });
  });

  window.EraPaper04 = { openSectionDialog: openSectionDialog, showHfPreview: showHfPreview };
})();
