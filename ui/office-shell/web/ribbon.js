/* Вкладки ленты Documents. Группы тулбара помечены data-ribbon. */
(function () {
  'use strict';

  var TABS = [
    { id: 'home', label: 'Главная' },
    { id: 'insert', label: 'Вставка' },
    { id: 'layout', label: 'Макет' },
    { id: 'review', label: 'Рецензирование' },
    { id: 'view', label: 'Вид' },
  ];

  function run(cmd) {
    return function () {
      var handlers = window.docsMenuHandlers;
      var fn = handlers && handlers[cmd];
      if (typeof fn === 'function') fn();
    };
  }

  function setTab(id) {
    document.body.classList.remove(
      'era-ribbon-home',
      'era-ribbon-insert',
      'era-ribbon-layout',
      'era-ribbon-review',
      'era-ribbon-view'
    );
    document.body.classList.add('era-ribbon-' + id);
    document.querySelectorAll('.era-ribbon-tab').forEach(function (btn) {
      var on = btn.getAttribute('data-ribbon-tab') === id;
      btn.classList.toggle('is-active', on);
      btn.setAttribute('aria-selected', on ? 'true' : 'false');
    });
    try {
      localStorage.setItem('era_docs_ribbon_tab', id);
    } catch (_) {}
  }

  function mount() {
    var rail = document.querySelector('.era-toolbar-rail');
    if (!rail || document.getElementById('eraRibbonTabs')) return;
    var bar = document.createElement('div');
    bar.id = 'eraRibbonTabs';
    bar.className = 'era-ribbon-tabs';
    bar.setAttribute('role', 'tablist');
    bar.setAttribute('aria-label', 'Лента');
    TABS.forEach(function (tab) {
      var btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'era-ribbon-tab';
      btn.setAttribute('role', 'tab');
      btn.setAttribute('data-ribbon-tab', tab.id);
      btn.textContent = tab.label;
      btn.addEventListener('click', function () {
        setTab(tab.id);
      });
      bar.appendChild(btn);
    });
    rail.parentNode.insertBefore(bar, rail);
    var saved = 'home';
    try {
      saved = localStorage.getItem('era_docs_ribbon_tab') || 'home';
    } catch (_) {}
    if (!TABS.some(function (t) { return t.id === saved; })) saved = 'home';
    setTab(saved);

    [
      ['styleH1Btn', 'format.h1'],
      ['styleH2Btn', 'format.h2'],
      ['ribbonTableBtn', 'insert.table'],
      ['ribbonImageBtn', 'insert.image'],
      ['ribbonBreakBtn', 'insert.pageBreak'],
      ['ribbonHeaderBtn', 'insert.header'],
      ['ribbonFooterBtn', 'insert.footer'],
      ['ribbonPageNumBtn', 'insert.pageNumbers'],
      ['ribbonPageSetupBtn', 'file.pageSetup'],
      ['ribbonWordCountBtn', 'view.wordCount'],
      ['ribbonPrintLayoutBtn', 'view.printLayout'],
    ].forEach(function (pair) {
      var el = document.getElementById(pair[0]);
      if (el) el.addEventListener('click', run(pair[1]));
    });
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', mount);
  } else {
    mount();
  }
})();
