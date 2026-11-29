/* Wave Paper-05 — shared chart renderer (legend, axis labels, bar/line/pie/combo). */
(function () {
  'use strict';

  function A() {
    return window.EraTablesAPI || {};
  }

  function escapeHtml(s) {
    return String(s || '')
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;');
  }

  const W = 400;
  const H = 240;
  const PAD_L = 52;
  const PAD_R = 16;
  const PAD_T = 28;
  const PAD_B = 44;
  const COLOR_BAR = '#3a6ea5';
  const COLOR_BAR_ALT = '#9ec5e8';
  const COLOR_LINE = '#c45c5c';
  const COLOR_AXIS = '#c5cad3';
  const COLOR_TEXT = '#5c6770';
  const PIE_COLORS = ['#3a6ea5', '#6ba368', '#c45c5c', '#e8a838', '#8b6bb8', '#4aabb8'];

  function plotW() {
    return W - PAD_L - PAD_R;
  }

  function plotH() {
    return H - PAD_T - PAD_B;
  }

  function fmt1(v) {
    return (Math.round(v * 10) / 10).toFixed(1);
  }

  function legendNames(ch) {
    if (Array.isArray(ch.series) && ch.series.length) {
      return ch.series.map(function (s) {
        return s.name && String(s.name).trim() ? String(s.name) : String(s.range || 'Series');
      });
    }
    if (ch.title && String(ch.title).trim()) return [String(ch.title)];
    return ['Values'];
  }

  function legendSvg(ch, colors) {
    if (ch.legend === false) return '';
    const names = legendNames(ch);
    let out = '<g class="era-chart-legend">';
    let x = PAD_L;
    const y = 12;
    names.forEach(function (name, i) {
      const color = colors[i] || COLOR_BAR;
      out +=
        '<rect x="' + x.toFixed(1) + '" y="' + (y - 8).toFixed(1) + '" width="10" height="10" fill="' + color + '"/>';
      out +=
        '<text x="' +
        (x + 14).toFixed(1) +
        '" y="' +
        y.toFixed(1) +
        '" font-size="10" fill="' +
        COLOR_TEXT +
        '">' +
        escapeHtml(name) +
        '</text>';
      x += 14 + Math.max(36, name.length * 5.5);
    });
    out += '</g>';
    return out;
  }

  function titleSvg(ch) {
    if (!ch.title || !String(ch.title).trim()) return '';
    return (
      '<text x="' +
      (W / 2).toFixed(1) +
      '" y="18" text-anchor="middle" font-size="12" font-weight="bold" fill="' +
      COLOR_TEXT +
      '">' +
      escapeHtml(ch.title) +
      '</text>'
    );
  }

  function axisLabelsSvg(ch) {
    let out = '';
    if (ch.x_label && String(ch.x_label).trim()) {
      out +=
        '<text x="' +
        (PAD_L + plotW() / 2).toFixed(1) +
        '" y="' +
        (H - 6).toFixed(1) +
        '" text-anchor="middle" font-size="10" fill="' +
        COLOR_TEXT +
        '">' +
        escapeHtml(ch.x_label) +
        '</text>';
    }
    if (ch.y_label && String(ch.y_label).trim()) {
      const cy = PAD_T + plotH() / 2;
      out +=
        '<text x="10" y="' +
        cy.toFixed(1) +
        '" font-size="10" fill="' +
        COLOR_TEXT +
        '" transform="rotate(-90 10 ' +
        cy.toFixed(1) +
        ')">' +
        escapeHtml(ch.y_label) +
        '</text>';
    }
    return out;
  }

  function valueSpan(vals) {
    const max = Math.max(1, ...vals);
    const min = Math.min(0, ...vals);
    const span = max - min || 1;
    return { min: min, max: max, span: span };
  }

  function axisFrame(min, max) {
    const x0 = PAD_L;
    const y0 = PAD_T;
    const x1 = W - PAD_R;
    const y1 = PAD_T + plotH();
    return (
      '<line x1="' +
      x0 +
      '" y1="' +
      y1 +
      '" x2="' +
      x1 +
      '" y2="' +
      y1 +
      '" stroke="' +
      COLOR_AXIS +
      '" stroke-width="1"/>' +
      '<line x1="' +
      x0 +
      '" y1="' +
      y0 +
      '" x2="' +
      x0 +
      '" y2="' +
      y1 +
      '" stroke="' +
      COLOR_AXIS +
      '" stroke-width="1"/>' +
      '<text x="4" y="' +
      (y0 + 10) +
      '" font-size="10" fill="' +
      COLOR_TEXT +
      '">' +
      fmt1(max) +
      '</text>' +
      '<text x="4" y="' +
      y1 +
      '" font-size="10" fill="' +
      COLOR_TEXT +
      '">' +
      fmt1(min) +
      '</text>'
    );
  }

  function buildSvg(ch, body, legendColors) {
    return (
      '<svg xmlns="http://www.w3.org/2000/svg" width="' +
      W +
      '" height="' +
      H +
      '" viewBox="0 0 ' +
      W +
      ' ' +
      H +
      '" class="era-chart-svg">' +
      titleSvg(ch) +
      legendSvg(ch, legendColors) +
      body +
      axisLabelsSvg(ch) +
      '</svg>'
    );
  }

  function renderBar(ch, vals) {
    const span = valueSpan(vals);
    const n = vals.length;
    const barW = Math.max(4, plotW() / n - 2);
    let body = axisFrame(span.min, span.max);
    vals.forEach(function (v, i) {
      const bh = Math.round(((v - span.min) / span.span) * plotH());
      const x = PAD_L + i * (barW + 2) + 1;
      const y = PAD_T + plotH() - bh;
      body +=
        '<rect x="' +
        x.toFixed(1) +
        '" y="' +
        y.toFixed(1) +
        '" width="' +
        barW.toFixed(1) +
        '" height="' +
        Math.max(1, bh) +
        '" fill="' +
        COLOR_BAR +
        '"/>';
    });
    return buildSvg(ch, body, [COLOR_BAR]);
  }

  function renderLine(ch, vals) {
    const span = valueSpan(vals);
    const n = vals.length;
    let body = axisFrame(span.min, span.max);
    const pts = vals
      .map(function (v, i) {
        const x = n <= 1 ? PAD_L + plotW() / 2 : PAD_L + (i * plotW()) / (n - 1);
        const y = PAD_T + plotH() - ((v - span.min) / span.span) * plotH();
        return x.toFixed(1) + ',' + y.toFixed(1);
      })
      .join(' ');
    body += '<polyline fill="none" stroke="' + COLOR_LINE + '" stroke-width="2" points="' + pts + '"/>';
    vals.forEach(function (v, i) {
      const x = n <= 1 ? PAD_L + plotW() / 2 : PAD_L + (i * plotW()) / (n - 1);
      const y = PAD_T + plotH() - ((v - span.min) / span.span) * plotH();
      body +=
        '<circle cx="' + x.toFixed(1) + '" cy="' + y.toFixed(1) + '" r="2.5" fill="' + COLOR_LINE + '"/>';
    });
    return buildSvg(ch, body, [COLOR_LINE]);
  }

  function renderCombo(ch, vals) {
    const span = valueSpan(vals);
    const n = vals.length;
    const barW = Math.max(4, plotW() / n - 2);
    let body = axisFrame(span.min, span.max);
    vals.forEach(function (v, i) {
      const bh = Math.round(((v - span.min) / span.span) * plotH());
      const x = PAD_L + i * (barW + 2) + 1;
      const y = PAD_T + plotH() - bh;
      body +=
        '<rect x="' +
        x.toFixed(1) +
        '" y="' +
        y.toFixed(1) +
        '" width="' +
        barW.toFixed(1) +
        '" height="' +
        Math.max(1, bh) +
        '" fill="' +
        COLOR_BAR_ALT +
        '" opacity="0.85"/>';
    });
    const pts = vals
      .map(function (v, i) {
        const x = n <= 1 ? PAD_L + plotW() / 2 : PAD_L + (i * plotW()) / (n - 1);
        const y = PAD_T + plotH() - ((v - span.min) / span.span) * plotH();
        return x.toFixed(1) + ',' + y.toFixed(1);
      })
      .join(' ');
    body += '<polyline fill="none" stroke="' + COLOR_LINE + '" stroke-width="2" points="' + pts + '"/>';
    return buildSvg(ch, body, [COLOR_BAR_ALT, COLOR_LINE]);
  }

  function renderPie(ch, vals) {
    let total = vals.reduce(function (a, v) {
      return a + Math.abs(v);
    }, 0);
    if (total <= 0) total = 1;
    const cx = PAD_L + plotW() / 2;
    const cy = PAD_T + plotH() / 2;
    const r = Math.min(plotH(), plotW()) / 2 - 8;
    let angle = -90;
    let body = '';
    const colors = [];
    vals.forEach(function (v, i) {
      const frac = Math.abs(v) / total;
      const sweep = frac * 360;
      const color = PIE_COLORS[i % PIE_COLORS.length];
      colors.push(color);
      if (sweep >= 359.9) {
        body += '<circle cx="' + cx.toFixed(1) + '" cy="' + cy.toFixed(1) + '" r="' + r.toFixed(1) + '" fill="' + color + '"/>';
        return;
      }
      const a0 = (angle * Math.PI) / 180;
      const a1 = ((angle + sweep) * Math.PI) / 180;
      const x0 = cx + r * Math.cos(a0);
      const y0 = cy + r * Math.sin(a0);
      const x1 = cx + r * Math.cos(a1);
      const y1 = cy + r * Math.sin(a1);
      const large = sweep > 180 ? 1 : 0;
      body +=
        '<path d="M ' +
        cx.toFixed(1) +
        ' ' +
        cy.toFixed(1) +
        ' L ' +
        x0.toFixed(1) +
        ' ' +
        y0.toFixed(1) +
        ' A ' +
        r.toFixed(1) +
        ' ' +
        r.toFixed(1) +
        ' 0 ' +
        large +
        ' 1 ' +
        x1.toFixed(1) +
        ' ' +
        y1.toFixed(1) +
        ' Z" fill="' +
        color +
        '"/>';
      angle += sweep;
    });
    return buildSvg(ch, body, colors);
  }

  function renderChartSvg(ch, vals) {
    const type = String(ch.chart_type || 'bar').toLowerCase();
    if (!vals || !vals.length) {
      return buildSvg(
        ch,
        '<text x="' +
          W / 2 +
          '" y="' +
          H / 2 +
          '" text-anchor="middle" font-size="11" fill="' +
          COLOR_TEXT +
          '">No data</text>',
        [COLOR_BAR]
      );
    }
    if (type === 'line') return renderLine(ch, vals);
    if (type === 'pie') return renderPie(ch, vals);
    if (type === 'combo') return renderCombo(ch, vals);
    return renderBar(ch, vals);
  }

  function typeButtons(type) {
    return (
      '<button type="button" class="era-btn era-chart-type' +
      (type === 'bar' ? ' era-btn-primary' : '') +
      '" data-type="bar">Bar</button>' +
      '<button type="button" class="era-btn era-chart-type' +
      (type === 'line' ? ' era-btn-primary' : '') +
      '" data-type="line">Line</button>' +
      '<button type="button" class="era-btn era-chart-type' +
      (type === 'pie' ? ' era-btn-primary' : '') +
      '" data-type="pie">Pie</button>' +
      '<button type="button" class="era-btn era-chart-type' +
      (type === 'combo' ? ' era-btn-primary' : '') +
      '" data-type="combo">Combo</button>'
    );
  }

  function render(host, ch, collected) {
    if (!host || !collected) return;
    const vals = collected.vals || [];
    const range = ch.range || collected.label || '';
    const type = String(ch.chart_type || 'bar').toLowerCase();
    if (!vals.length) {
      host.innerHTML =
        '<div class="era-chart-card"><div class="era-chart-card-head"><strong>Chart</strong>' +
        '<button type="button" class="era-btn era-chart-clear">Clear</button></div>' +
        '<p class="era-hint">No numeric values in range ' +
        escapeHtml(range) +
        '.</p></div>';
      const c = host.querySelector('.era-chart-clear');
      if (c) c.onclick = function () {
        A().clearSheetCharts && A().clearSheetCharts();
      };
      return;
    }
    const headTitle =
      (ch.title && String(ch.title).trim() ? escapeHtml(ch.title) + ' · ' : '') + escapeHtml(range);
    host.innerHTML =
      '<div class="era-chart-card">' +
      '<div class="era-chart-card-head"><strong>' +
      headTitle +
      '</strong>' +
      '<span class="era-chart-card-actions">' +
      typeButtons(type) +
      '<button type="button" class="era-btn era-chart-clear" data-tip="Remove chart">Clear</button>' +
      '</span></div>' +
      renderChartSvg(ch, vals) +
      '<p class="era-hint">SVG chart floor (≠ Excel DrawingML)</p></div>';

    const clearBtn = host.querySelector('.era-chart-clear');
    if (clearBtn) {
      clearBtn.onclick = function () {
        A().clearSheetCharts && A().clearSheetCharts();
      };
    }
    host.querySelectorAll('.era-chart-type').forEach(function (btn) {
      btn.onclick = function () {
        const t = btn.getAttribute('data-type') || 'bar';
        const next = Object.assign({}, ch, { chart_type: t });
        A().persistChart && A().persistChart(next, collected);
      };
    });
  }

  function refreshActiveChart() {
    const api = A();
    const host = document.getElementById('chartHost');
    if (!host || !host.querySelector('.era-chart-card')) return;
    const st = api.getSheetState && api.getSheetState();
    if (!st || !st.sheets || !st.sheets.length) return;
    const idx = st.active_sheet || 0;
    const tab = st.sheets[idx];
    if (!tab || !Array.isArray(tab.charts) || !tab.charts.length) return;
    const ch = tab.charts[0];
    const collected = api.collectRangeValues && api.collectRangeValues(ch.range);
    if (!collected) return;
    render(host, ch, collected);
  }

  window.EraChartPaper05 = {
    render: render,
    renderChartSvg: renderChartSvg,
    refreshActiveChart: refreshActiveChart,
  };

  if (A().addPaintHook) {
    A().addPaintHook(refreshActiveChart);
  }
})();
