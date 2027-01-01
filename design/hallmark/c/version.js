/* C, Moon. Cece is a moon; so is every day. How full it is says how long you were on. */
(function () {
  const K = {}, NS = 'http://www.w3.org/2000/svg';
  /* a moon with a heavy lid: one disc cut straight across, and a dot that rests against the cut */
  function build(svg, size, el, tray) {
    svg.setAttribute('viewBox', '0 0 32 32');
    const r = tray ? 14.6 : 15, dot = tray && size <= 24 ? 4.8 : 4.6, line = size <= 24 ? 3.2 : 2.2;
    const moon = el('path', { class: 'eye-moon' }, svg), pupil = el('circle', { r: dot, class: 'eye-dot' }, svg);
    const cross = el('path', { d: 'M11 11 L21 21 M21 11 L11 21', class: 'eye-cross', 'stroke-width': size <= 24 ? 4 : 3 }, svg);
    const shut = el('path', { d: 'M8.5 17.5 Q16 23.5 23.5 17.5', class: 'eye-cross', 'stroke-width': line }, svg);
    return (p) => {
      const closed = p.lid > 0.97, cut = 16 - r + 2 * r * p.lid * 0.72, x = Math.sqrt(Math.max(0, r * r - (cut - 16) * (cut - 16)));
      moon.setAttribute('d', p.dead || closed || p.lid <= 0.01 ? 'M16 ' + (16 - r) + ' A' + r + ' ' + r + ' 0 1 1 15.99 ' + (16 - r) + ' Z'
        : 'M' + (16 - x) + ' ' + cut + ' A' + r + ' ' + r + ' 0 ' + (cut < 16 ? 1 : 0) + ' 0 ' + (16 + x) + ' ' + cut + ' Z');
      pupil.setAttribute('cx', 16 + p.gx * 6.4); pupil.setAttribute('cy', Math.max(16 + p.gy * 5, cut + dot * 0.8));
      pupil.style.display = p.dead || closed ? 'none' : ''; cross.style.display = p.dead ? '' : 'none'; shut.style.display = closed && !p.dead ? '' : 'none';
      svg.classList.toggle('is-shut', svg.dataset.pose === 'hush');
    };
  }
  /* a phase: full means the longest one here */
  function phase(f, size) {
    const s = document.createElementNS(NS, 'svg'), r = 10, mk = (n, a) => { const e = document.createElementNS(NS, n); for (const k in a) e.setAttribute(k, a[k]); s.append(e); };
    s.setAttribute('viewBox', '0 0 22 22'); s.setAttribute('width', size); s.setAttribute('height', size); s.setAttribute('aria-hidden', 'true'); s.setAttribute('class', 'phase');
    mk('circle', { cx: 11, cy: 11, r, class: 'phase-dark' });
    if (f > 0) { const q = Math.max(0.07, Math.min(1, f)), rx = Math.abs(1 - 2 * q) * r; mk('path', { d: 'M11 1 A10 10 0 0 1 11 21 A' + rx.toFixed(2) + ' 10 0 0 ' + (q > 0.5 ? 1 : 0) + ' 11 1 Z', class: 'phase-lit' }); }
    return s;
  }
  const sky = (m, w, scale, size) => K.h('section', { class: 'sky', 'aria-label': m.line ? 'Cece says' : m.under }, K.eye(size, m), K.h('span', { class: 'name' }, 'Cece'), K.line(m, w, scale));
  const sum = (x) => K.h('div', { class: 'total' }, x.sum && K.h('b', {}, x.sum), x.read.node);
  const trio = (x) => K.h('div', { class: 'trio', role: 'group', 'aria-label': 'Top three apps' }, x.apps.map((a, i) => x.app(i, { class: 'mini' }, K.h('span', { class: 'app' }, a[0]), K.h('span', { class: 'time' }, K.time(a[1])))));
  const rows = (x, apps, top, delta) => apps.map((a, i) => x.app(i, { class: 'moon-row' }, phase(a[1] / top, 22), K.h('span', { class: 'app' }, a[0]), delta && K.h('span', { class: 'delta' }, K.short(a[1], a[2])), K.h('span', { class: 'time' }, K.time(a[1]))));

  window.VERSION = {
    id: 'c', kit: K, credit: 'Set in Young Serif and Instrument Sans.',
    eye: { build, poses: { away: { gx: 0.95, gy: 0.3, lid: 0.56 }, you: { gx: 0, gy: 0, lid: 0.38 }, hush: { gx: 0, gy: 0.8, lid: 1 }, dead: { gx: 0, gy: 0, lid: 0, dead: true } } },
    joke: { font: '400 *px "Young Serif"', big: [[34, 1], [28, 2], [24, 3], [21, 9]], panel: [[34, 1], [27, 2], [23, 3], [20, 9]], tight: [[26, 1], [22, 2], [19, 9]], set: [[24, 1], [19, 9]], figure: [[48, 1], [40, 1], [32, 2]] },
    card: (x) => [sky(x.m, 256, 'big', 72), x.plain ? K.h('p', { class: 'note' }, x.plain) : [K.h('div', { class: 'total' }, x.m.line && K.h('b', {}, x.total), x.read.node), K.h('div', { class: 'list' }, rows(x, x.apps, x.top))]],
    today: (x) => [sky(x.m, 290, 'panel', 64), x.empty ? K.h('p', { class: 'note' }, x.note) : [K.h('div', { class: 'total' }, x.m.line && K.h('b', {}, K.time(x.t.total)), x.read.node),
      K.h('div', { class: 'list' }, rows(x, x.t.apps, x.top, true), K.h('p', { class: 'moon-row moon-row--rest' }, phase(x.t.rest / x.top, 22), K.h('span', { class: 'app' }, 'Everything else'), K.h('span', { class: 'time' }, K.time(x.t.rest))))]],
    week: (x) => [sky(x.m, 290, 'tight', 52), x.pager, K.h('div', { class: 'arc', role: 'group', 'aria-label': 'Time per day, a fuller moon is a longer day' }, x.o.days.map((d, i) => x.day(i, { class: 'night', style: { '--rise': [26, 11, 3, 0, 3, 11, 26][i] + 'px' } },
      phase(d ? d / x.max : 0, 36), K.h('span', { class: 'night-day' }, x.short[i]), K.h('span', { class: 'night-time' }, d == null ? '\u00a0' : d ? K.time(d) : '0')))), sum(x), x.facts && [trio(x), x.facts]],
    month: (x) => [sky(x.m, 290, 'tight', 48), x.pager, K.h('div', { class: 'cal-head', 'aria-hidden': 'true' }, x.short.map((d) => K.h('span', {}, d))),
      K.h('div', { class: 'cal', role: 'group', 'aria-label': 'Days of ' + x.o.label }, Array.from({ length: x.first }, () => K.h('span')), Array.from({ length: x.count }, (_, i) => { const v = x.o.days[i]; return x.day(i, { class: 'day' + (v == null ? ' is-later' : '') }, phase(v ? v / x.max : 0, 18), K.h('span', {}, String(i + 1))); })), sum(x), x.facts && [trio(x), x.facts]],
    settings: (x) => [sky(x.m, 290, 'set', 48), x.level, K.h('div', { class: 'rows' }, x.rows), x.credits],
    first: (x) => [sky(x.m, 290, 'panel', 64), x.ask, x.how, x.done],
    broken: (x) => [sky(x.m, 290, 'panel', 64), x.note, x.retry]
  };
})();
