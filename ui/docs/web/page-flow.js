/* Постраничный вид Documents.
   Пагинация по высоте блока (не построчный движок Word).
   Модель остаётся era-docs-core: блоки + спаны, snapshot без второго редактора.
   Tiptap Pages не используется: коммерческий пакет и чужой документ рядом с .erad. */
(function (root, factory) {
  var api = factory();
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  root.EraPageFlow = api;
})(typeof globalThis !== 'undefined' ? globalThis : this, function () {
  'use strict';

  function paginate(items, pageContentPx) {
    var limit = Math.max(80, pageContentPx | 0);
    var pages = [];
    var cur = [];
    var used = 0;
    function flush() {
      pages.push(cur);
      cur = [];
      used = 0;
    }
    for (var i = 0; i < items.length; i++) {
      var item = items[i];
      if (item.breakBefore) {
        if (cur.length) flush();
        else if (!pages.length) pages.push([]);
        else pages.push([]);
        continue;
      }
      var h = Math.max(1, item.height | 0);
      if (cur.length && used + h > limit) flush();
      cur.push(item);
      used += h;
      if (h >= limit) flush();
    }
    if (cur.length || !pages.length) pages.push(cur);
    return pages;
  }

  function pageBox(page) {
    var setup = page || {};
    var a4 = !setup.size || setup.size === 'a4';
    var landscape = setup.orientation === 'landscape';
    var w = a4 ? 794 : 816;
    var h = a4 ? 1123 : 1056;
    if (landscape) {
      var t = w;
      w = h;
      h = t;
    }
    var mm = setup.margins_mm != null ? Number(setup.margins_mm) : 20;
    var marginPx = (mm / 25.4) * 96;
    var chrome = 36 * 2;
    return {
      w: w,
      h: h,
      marginPx: marginPx,
      contentH: Math.max(120, Math.round(h - marginPx * 2 - chrome)),
    };
  }

  function blockType(node) {
    return (node && node.dataset && node.dataset.type) || '';
  }

  function isBreak(node) {
    var t = blockType(node);
    return t === 'page_break' || t === 'section_break';
  }

  function unwrap(host) {
    var sheets = host.querySelectorAll(':scope > .era-sheet');
    if (!sheets.length) return;
    var blocks = Array.from(host.querySelectorAll('.doc-block'));
    host.textContent = '';
    blocks.forEach(function (b) {
      b.classList.remove('era-break-marker');
      host.appendChild(b);
    });
  }

  function signature(box, pages, doc) {
    var h = (doc && doc.header) || {};
    var f = (doc && doc.footer) || {};
    return (
      box.w +
      'x' +
      box.h +
      '@' +
      box.contentH +
      '#' +
      (h.text || '') +
      '/' +
      (f.text || '') +
      (h.page_numbers || f.page_numbers ? 'N' : '') +
      (h.different_first ? 'D' : '') +
      ':' +
      pages
        .map(function (p) {
          return p
            .map(function (item) {
              return item.id || '';
            })
            .join(',');
        })
        .join('|')
    );
  }

  function headerText(doc, pageIndex) {
    var header = (doc && doc.header) || {};
    if (pageIndex === 0 && header.different_first) return '';
    return header.text || '';
  }

  function footerText(doc) {
    var footer = (doc && doc.footer) || {};
    return footer.text || '';
  }

  function showNumbers(doc) {
    var h = (doc && doc.header) || {};
    var f = (doc && doc.footer) || {};
    return !!(h.page_numbers || f.page_numbers);
  }

  function bindChrome(el, zone, doc, onChrome) {
    el.setAttribute('contenteditable', 'true');
    el.setAttribute('role', 'textbox');
    el.addEventListener('input', function () {
      var text = el.textContent || '';
      if (zone === 'header') {
        if (!doc.header) doc.header = { text: '', page_numbers: false };
        if (doc.header.different_first && el.dataset.pageIndex === '0') return;
        doc.header.text = text;
      } else {
        if (!doc.footer) doc.footer = { text: '', page_numbers: false };
        doc.footer.text = text;
      }
      var root = el.closest('.era-page-stack') || el.parentElement;
      if (root) {
        root.querySelectorAll(zone === 'header' ? '.era-sheet-header' : '.era-sheet-footer-text').forEach(function (other) {
          if (other === el) return;
          if (zone === 'header' && other.dataset.pageIndex === '0' && doc.header && doc.header.different_first) return;
          if (other.textContent !== text) other.textContent = text;
        });
      }
      if (typeof onChrome === 'function') onChrome(zone, text);
    });
  }

  function layout(host, doc, opts) {
    if (!host) return { pages: 0 };
    opts = opts || {};
    if (opts.enabled === false) {
      unwrap(host);
      host.classList.remove('era-page-stack');
      delete host.dataset.flowSig;
      delete host.dataset.pageCount;
      return { pages: 0 };
    }
    var active = typeof document !== 'undefined' ? document.activeElement : null;
    if (
      active &&
      active.closest &&
      active.closest('.era-sheet-header, .era-sheet-footer-text')
    ) {
      return { pages: parseInt(host.dataset.pageCount || '1', 10) || 1, skipped: true };
    }
    var box = pageBox(doc && doc.page);
    var sheeted = !!host.querySelector(':scope > .era-sheet');
    var nodes = sheeted
      ? Array.from(host.querySelectorAll('.doc-block'))
      : Array.from(host.children).filter(function (n) {
          return n.classList && n.classList.contains('doc-block');
        });
    var measured = nodes.map(function (node) {
      return {
        id: node.dataset.blockId || '',
        node: node,
        height: node.offsetHeight || 24,
        breakBefore: isBreak(node),
      };
    });
    var pages = paginate(measured, box.contentH);
    var sig = signature(box, pages, doc);
    if (sheeted && host.dataset.flowSig === sig) {
      host.dataset.pageCount = String(Math.max(1, pages.length));
      return { pages: pages.length, skipped: true };
    }
    if (sheeted) unwrap(host);
    host.textContent = '';
    var avail = host.parentElement ? host.parentElement.clientWidth : box.w;
    var sheetW = Math.min(box.w, Math.max(280, avail - 16));
    host.classList.add('era-page-stack');
    host.classList.remove('era-doc-page');
    host.style.padding = '0';
    host.style.width = sheetW + 'px';
    host.style.maxWidth = '100%';
    host.style.minHeight = '0';
    host.style.background = 'transparent';
    host.style.boxShadow = 'none';
    host.style.border = 'none';
    var numbers = showNumbers(doc);
    pages.forEach(function (items, index) {
      var sheet = document.createElement('section');
      sheet.className = 'era-sheet';
      sheet.dataset.page = String(index + 1);
      sheet.style.width = sheetW + 'px';
      sheet.style.minHeight = box.h + 'px';
      var header = document.createElement('div');
      header.className = 'era-sheet-header';
      header.dataset.pageIndex = String(index);
      header.textContent = headerText(doc, index);
      header.setAttribute('aria-label', 'Header');
      bindChrome(header, 'header', doc, opts.onChrome);
      var body = document.createElement('div');
      body.className = 'era-sheet-body';
      body.style.minHeight = box.contentH + 'px';
      body.style.paddingLeft = box.marginPx + 'px';
      body.style.paddingRight = box.marginPx + 'px';
      items.forEach(function (item) {
        if (item.breakBefore) {
          item.node.classList.add('era-break-marker');
        }
        body.appendChild(item.node);
      });
      var footer = document.createElement('div');
      footer.className = 'era-sheet-footer';
      var ft = document.createElement('div');
      ft.className = 'era-sheet-footer-text';
      ft.textContent = footerText(doc);
      ft.setAttribute('aria-label', 'Footer');
      bindChrome(ft, 'footer', doc, opts.onChrome);
      var num = document.createElement('div');
      num.className = 'era-sheet-pagenum';
      num.textContent = numbers ? String(index + 1) : '';
      num.setAttribute('aria-hidden', numbers ? 'false' : 'true');
      footer.appendChild(ft);
      footer.appendChild(num);
      sheet.appendChild(header);
      sheet.appendChild(body);
      sheet.appendChild(footer);
      host.appendChild(sheet);
    });
    var bin = document.createElement('div');
    bin.className = 'era-break-bin';
    bin.hidden = true;
    nodes.forEach(function (node) {
      if (!node.parentElement) bin.appendChild(node);
    });
    if (bin.childNodes.length) host.appendChild(bin);
    host.dataset.flowSig = sig;
    host.dataset.pageCount = String(pages.length);
    return { pages: pages.length };
  }

  return {
    paginate: paginate,
    pageBox: pageBox,
    layout: layout,
  };
});
