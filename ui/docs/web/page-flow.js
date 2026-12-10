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

  var PDF_LINE_MM = 6;
  var CHAR_MM = 11 * 0.352777 * 0.5;

  function metricsFor(page, header) {
    var landscape = page && page.orientation === 'landscape';
    var a4 = !page || !page.size || page.size === 'a4';
    var w = a4 ? 210 : 215.9;
    var h = a4 ? 297 : 279.4;
    if (landscape) {
      var swap = w;
      w = h;
      h = swap;
    }
    var m = page && page.margins_mm != null ? Number(page.margins_mm) : 20;
    var usable = h - m - m - (header ? PDF_LINE_MM : 0);
    return {
      charsPerLine: Math.max(8, Math.floor((w - m - m) / CHAR_MM)),
      linesPerPage: Math.max(1, Math.floor(usable / PDF_LINE_MM)),
      widow: 2,
      orphan: 2,
    };
  }

  function wrapPlain(text, cols) {
    cols = Math.max(1, cols | 0);
    var lines = [];
    var offset = 0;
    var parts = String(text == null ? '' : text).split('\n');
    for (var p = 0; p < parts.length; p++) {
      var part = parts[p];
      if (!part.length) lines.push({ start: offset, end: offset, text: '' });
      else {
        for (var c = 0; c < part.length; c += cols) {
          var end = Math.min(part.length, c + cols);
          lines.push({ start: offset + c, end: offset + end, text: part.slice(c, end) });
        }
      }
      offset += part.length;
      if (p + 1 < parts.length) offset += 1;
    }
    if (!lines.length) lines.push({ start: 0, end: 0, text: '' });
    return lines;
  }

  function takeLineCount(rest, room, pageSize, widow, orphan, atTop) {
    if (!rest) return 0;
    var space = atTop ? Math.max(1, pageSize) : room;
    if (rest <= space) return rest;
    if (rest < widow + orphan) return atTop ? Math.min(rest, Math.max(1, pageSize)) : 0;
    var fit = Math.min(space, rest);
    if (!atTop && fit < orphan) return 0;
    if (rest - fit < widow) fit = rest - widow;
    if (fit < orphan) return atTop ? Math.min(rest, Math.max(1, pageSize)) : 0;
    return fit;
  }

  function paginateFlows(flows, spec) {
    var pageSize = Math.max(1, spec.linesPerPage | 0);
    var widow = spec.widow || 2;
    var orphan = spec.orphan || 2;
    var pages = [];
    var cur = [];
    var used = 0;
    function flush() {
      pages.push(cur);
      cur = [];
      used = 0;
    }
    flows.forEach(function (flow) {
      if (flow.kind === 'break') {
        if (cur.length) flush();
        else if (!pages.length) pages.push([]);
        return;
      }
      if (flow.kind === 'atomic') {
        if (used > 0 && used + 1 > pageSize) flush();
        cur.push(flow);
        used += 1;
        if (used >= pageSize) flush();
        return;
      }
      var rest = flow.lines.slice();
      while (rest.length) {
        var room = pageSize - used;
        var n = takeLineCount(rest.length, room, pageSize, widow, orphan, used === 0);
        if (!n) {
          flush();
          continue;
        }
        cur.push({
          kind: 'para',
          id: flow.id,
          node: flow.node,
          lines: rest.slice(0, n),
          text: flow.text,
        });
        used += n;
        rest = rest.slice(n);
        if (rest.length || used >= pageSize) flush();
      }
    });
    if (cur.length || !pages.length) pages.push(cur);
    return pages.filter(function (p) {
      return p.length;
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
    var spec = metricsFor(doc && doc.page, !!(doc && doc.header && doc.header.text));
    var ordered = [];
    var seen = {};
    nodes.forEach(function (node) {
      var id = node.dataset.blockId || '';
      if (seen[id]) return;
      seen[id] = true;
      ordered.push(node);
    });
    function blockById(id) {
      var blocks = (doc && doc.blocks) || [];
      for (var i = 0; i < blocks.length; i++) if (blocks[i].id === id) return blocks[i];
      return null;
    }
    function plainOf(node) {
      var block = blockById(node.dataset.blockId || '');
      if (block && block.inlines) {
        return block.inlines.map(function (s) { return s.text || ''; }).join('');
      }
      return node.textContent || '';
    }
    var flows = ordered.map(function (node) {
      var id = node.dataset.blockId || '';
      var type = blockType(node) || ((blockById(id) && blockById(id).block_type) || 'paragraph');
      if (isBreak(node) || type === 'page_break' || type === 'section_break' || type === 'column_break') {
        return { kind: 'break', id: id, node: node };
      }
      if (type === 'image' || type === 'table' || type === 'toc' || type === 'bookmark' || type === 'footnote' || type === 'endnote') {
        return { kind: 'atomic', id: id, node: node };
      }
      var text = plainOf(node);
      return { kind: 'para', id: id, node: node, text: text, lines: wrapPlain(text, spec.charsPerLine) };
    });
    var pages = paginateFlows(flows, spec);
    var sig =
      signature(box, pages, doc) +
      '#L' +
      spec.linesPerPage +
      'x' +
      spec.charsPerLine;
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
        if (item.kind === 'break') {
          item.node.classList.add('era-break-marker');
          body.appendChild(item.node);
          return;
        }
        if (item.kind === 'atomic') {
          item.node.classList.remove('doc-block-frag');
          delete item.node.dataset.fragStart;
          delete item.node.dataset.fragEnd;
          body.appendChild(item.node);
          return;
        }
        var lines = item.lines || [];
        var text = item.text || '';
        var start = lines.length ? lines[0].start : 0;
        var last = lines.length ? lines[lines.length - 1] : null;
        var end = text.length;
        if (last) {
          var all = wrapPlain(text, spec.charsPerLine);
          var idx = -1;
          for (var li = 0; li < all.length; li++) {
            if (all[li].start === last.start && all[li].end === last.end) idx = li;
          }
          end = idx >= 0 && idx < all.length - 1 ? all[idx + 1].start : text.length;
        }
        var whole = lines.length && start === 0 && end >= text.length && pages.every(function (p) {
          return p.every(function (other) {
            return other === item || other.id !== item.id || other.kind !== 'para';
          });
        });
        if (whole) {
          item.node.classList.remove('doc-block-frag');
          delete item.node.dataset.fragStart;
          delete item.node.dataset.fragEnd;
          body.appendChild(item.node);
          return;
        }
        var el = item.node.cloneNode(false);
        el.classList.add('doc-block-frag');
        el.dataset.blockId = item.id;
        el.dataset.fragStart = String(start);
        el.dataset.fragEnd = String(end);
        var html = opts.htmlSlice && opts.htmlSlice(item.id, start, end);
        if (html != null && html !== '') el.innerHTML = html;
        else el.textContent = text.slice(start, end);
        body.appendChild(el);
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
    metricsFor: metricsFor,
    wrapPlain: wrapPlain,
    takeLineCount: takeLineCount,
    paginateFlows: paginateFlows,
    layout: layout,
  };
});
