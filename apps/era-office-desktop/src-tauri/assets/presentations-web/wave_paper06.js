/* R06 — full object canvas: drag, resize, select, delete, z-order, image. */
(function () {
  'use strict';

  let selectedId = null;
  let drag = null;

  function layer() {
    const canvas = document.querySelector('.slide-canvas');
    if (!canvas) return null;
    let el = document.getElementById('objectCanvasLayer');
    if (!el) {
      el = document.createElement('div');
      el.id = 'objectCanvasLayer';
      el.className = 'era-object-canvas';
      el.style.cssText = 'position:absolute;inset:0;z-index:4;';
      if (getComputedStyle(canvas).position === 'static') canvas.style.position = 'relative';
      canvas.appendChild(el);
    }
    return el;
  }

  function currentSlideObj() {
    if (typeof deck === 'undefined' || !deck.slides) return null;
    return deck.slides[typeof slideIndex !== 'undefined' ? slideIndex : 0] || null;
  }

  function emitUpdate(obj) {
    const s = currentSlideObj();
    if (!s) return;
    if (typeof sendDeckOp === 'function') {
      sendDeckOp({ type: 'update_object', slide_id: s.id, object: obj });
    }
    if (typeof scheduleSave === 'function') scheduleSave();
  }

  function renderObjects() {
    const ly = layer();
    const s = currentSlideObj();
    if (!ly || !s) return;
    if (!s.objects) s.objects = [];
    ly.innerHTML = '';
    s.objects
      .slice()
      .sort(function (a, b) {
        return (a.z || 0) - (b.z || 0);
      })
      .forEach(function (o) {
        const el = document.createElement('div');
        el.className = 'era-slide-object';
        el.dataset.objectId = o.id;
        el.style.cssText =
          'position:absolute;left:' +
          (o.x || 0) * 100 +
          '%;top:' +
          (o.y || 0) * 100 +
          '%;width:' +
          (o.w || 0.2) * 100 +
          '%;height:' +
          (o.h || 0.1) * 100 +
          '%;border:1px solid ' +
          (o.stroke || '#666') +
          ';background:' +
          (o.fill || (o.kind === 'shape_rect' ? '#90caf9' : 'rgba(255,255,255,.9)')) +
          ';box-sizing:border-box;padding:4px;font-size:12px;overflow:hidden;cursor:move;';
        if (selectedId === o.id) el.style.outline = '2px solid #1565c0';
        if (o.kind === 'image' && o.image_url) {
          el.style.backgroundImage = 'url(' + o.image_url + ')';
          el.style.backgroundSize = 'cover';
        } else if (o.text_frame && window.EraRichText && EraRichText.framePlain) {
          el.textContent = EraRichText.framePlain(o.text_frame);
        } else if (o.kind === 'text_box') {
          el.textContent = 'Text';
        }
        const handle = document.createElement('div');
        handle.style.cssText =
          'position:absolute;right:0;bottom:0;width:10px;height:10px;background:#1565c0;cursor:nwse-resize;';
        el.appendChild(handle);
        el.onmousedown = function (ev) {
          if (ev.target === handle) {
            drag = { mode: 'resize', id: o.id, startX: ev.clientX, startY: ev.clientY, ow: o.w, oh: o.h };
          } else {
            selectedId = o.id;
            drag = { mode: 'move', id: o.id, startX: ev.clientX, startY: ev.clientY, ox: o.x, oy: o.y };
          }
          renderObjects();
          ev.preventDefault();
        };
        ly.appendChild(el);
      });
  }

  document.addEventListener('mousemove', function (ev) {
    if (!drag) return;
    const s = currentSlideObj();
    if (!s) return;
    const obj = s.objects.find(function (x) {
      return x.id === drag.id;
    });
    if (!obj) return;
    const canvas = document.querySelector('.slide-canvas');
    const rect = canvas.getBoundingClientRect();
    const dx = (ev.clientX - drag.startX) / rect.width;
    const dy = (ev.clientY - drag.startY) / rect.height;
    if (drag.mode === 'move') {
      obj.x = Math.max(0, Math.min(0.9, drag.ox + dx));
      obj.y = Math.max(0, Math.min(0.9, drag.oy + dy));
    } else {
      obj.w = Math.max(0.05, Math.min(0.9, drag.ow + dx));
      obj.h = Math.max(0.05, Math.min(0.9, drag.oh + dy));
    }
    renderObjects();
  });

  document.addEventListener('mouseup', function () {
    if (!drag) return;
    const s = currentSlideObj();
    const obj = s && s.objects.find(function (x) {
      return x.id === drag.id;
    });
    if (obj) emitUpdate(obj);
    drag = null;
  });

  document.addEventListener('keydown', function (ev) {
    if (!selectedId || (ev.target && /INPUT|TEXTAREA|SELECT/.test(ev.target.tagName))) return;
    const s = currentSlideObj();
    if (!s || !s.objects) return;
    if (ev.key === 'Delete' || ev.key === 'Backspace') {
      const id = selectedId;
      s.objects = s.objects.filter(function (o) {
        return o.id !== id;
      });
      if (typeof sendDeckOp === 'function') {
        sendDeckOp({ type: 'delete_object', slide_id: s.id, object_id: id });
      }
      selectedId = null;
      if (typeof scheduleSave === 'function') scheduleSave();
      renderObjects();
      ev.preventDefault();
    }
    if (ev.key === ']' || ev.key === '[') {
      const obj = s.objects.find(function (o) {
        return o.id === selectedId;
      });
      if (!obj) return;
      obj.z = (obj.z || 0) + (ev.key === ']' ? 1 : -1);
      if (typeof sendDeckOp === 'function') {
        sendDeckOp({
          type: 'reorder_object_z',
          slide_id: s.id,
          object_id: obj.id,
          z: obj.z,
        });
      }
      if (typeof scheduleSave === 'function') scheduleSave();
      renderObjects();
    }
  });

  function addObject(kind) {
    const s = currentSlideObj();
    if (!s) return;
    if (!s.objects) s.objects = [];
    const id =
      typeof crypto !== 'undefined' && crypto.randomUUID
        ? crypto.randomUUID()
        : 'o-' + Date.now();
    const obj = {
      id: id,
      kind: kind,
      x: 0.15,
      y: 0.2,
      w: kind === 'image' ? 0.35 : 0.3,
      h: kind === 'image' ? 0.3 : 0.18,
      z: s.objects.length,
      fill: kind === 'shape_rect' ? '#90caf9' : undefined,
      stroke: '#1565c0',
    };
    if (kind === 'text_box') {
      obj.text_frame = window.EraRichText && EraRichText.emptyFrame
        ? EraRichText.emptyFrame('Text box')
        : { blocks: [{ id: 'b1', inlines: [{ text: 'Text box' }] }] };
    }
    if (kind === 'image') {
      const url = prompt('Image URL', '');
      if (!url) return;
      obj.image_url = url;
    }
    s.objects.push(obj);
    if (typeof sendDeckOp === 'function') {
      sendDeckOp({ type: 'add_object', slide_id: s.id, object: obj });
    }
    if (typeof scheduleSave === 'function') scheduleSave();
    selectedId = id;
    renderObjects();
  }

  const _rs = typeof renderStage === 'function' ? renderStage : null;
  if (_rs) {
    window.renderStage = function () {
      _rs.apply(this, arguments);
      renderObjects();
    };
  }

  document.addEventListener('DOMContentLoaded', function () {
    const tb = document.getElementById('toolbar');
    if (!tb || document.getElementById('paper06RectBtn')) return;
    [
      ['paper06RectBtn', '▭', 'shape_rect'],
      ['paper06TextBtn', 'T□', 'text_box'],
      ['paper06ImgBtn', '🖼', 'image'],
    ].forEach(function (row) {
      const b = document.createElement('button');
      b.id = row[0];
      b.type = 'button';
      b.className = 'era-icon-btn';
      b.textContent = row[1];
      b.title = 'Insert ' + row[2] + ' (R06)';
      b.onclick = function () {
        addObject(row[2]);
      };
      tb.appendChild(b);
    });
  });

  window.EraPaper06 = { renderObjects: renderObjects, addObject: addObject };
})();
