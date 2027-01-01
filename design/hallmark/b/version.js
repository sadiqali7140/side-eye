/* B, Peek. The day is a wall of tiles sized by time, and Cece hides behind the biggest one. */
(function () {
  const K = {};
  /* two flat discs, two dots, two lids. Nothing else. */
  function build(svg, size, el, tray) {
    svg.setAttribute('viewBox', tray ? '0 0 32 32' : '0 6 32 20');
    const r = tray ? 7.9 : 7.6, dot = tray && size <= 24 ? 3.4 : 3.1, id = 'b' + Math.random().toString(36).slice(2), ring = tray ? (size <= 16 ? 1.8 : 1.5) : 0;
    const eyes = [8, 24].map((cx, n) => {
      el('circle', { cx, cy: 16, r }, el('clipPath', { id: id + n }, svg));
      const g = el('g', { 'clip-path': 'url(#' + id + n + ')' }, svg);
      el('rect', { x: cx - 8, y: 8, width: 16, height: 16, class: 'eye-white' }, g);
      const d = el('circle', { r: dot, class: 'eye-dot' }, g), lid = el('rect', { x: cx - 8, y: 8, width: 16, class: 'eye-lid' }, g);
      const cross = el('path', { d: tray ? 'M' + (cx - 4.4) + ' 11.6 l8.8 8.8 m0 -8.8 l-8.8 8.8' : 'M' + (cx - 3) + ' 13 l6 6 m0 -6 l-6 6', class: 'eye-cross', 'stroke-width': tray ? 4 : 2.2 }, g);
      if (ring) el('circle', { cx, cy: 16, r: r - ring / 2, class: 'eye-ring', 'stroke-width': ring }, svg);
      const shut = el('path', { d: 'M' + (cx - 5.6) + ' 17 q5.6 5 11.2 0', class: 'eye-shut', 'stroke-width': tray ? (size <= 16 ? 4.4 : 3.4) : 2.2 }, svg);
      return { cx, d, lid, cross, g, shut };
    });
    return (p) => eyes.forEach((e) => {
      e.d.setAttribute('cx', e.cx + p.gx * 3.6); e.d.setAttribute('cy', 16 + p.gy * 3.6);
      e.lid.setAttribute('height', 1 + 15 * p.lid);
      const shut = p.lid > 0.97;
      e.shut.style.display = shut ? '' : 'none'; e.g.style.display = shut ? 'none' : ''; svg.classList.toggle('is-shut', shut); svg.classList.toggle('is-bare', !!p.dead && tray);
      e.cross.style.display = p.dead ? '' : 'none'; e.d.style.display = p.dead ? 'none' : '';
    });
  }

  const say = (m, w, scale) => K.h('section', { class: 'say', 'aria-label': m.line ? 'Cece says' : m.under }, K.h('span', { class: 'name' }, 'Cece'), K.line(m, w, scale));
  const peek = (m, size) => K.h('span', { class: 'peek' }, K.eye(size, m));
  /* the biggest app takes the left; the others share the right, taller for longer. Areas match the time until a strip gets too thin to read. */
  function wall(x, W, H, rest) {
    const list = x.t.apps.map((a, i) => ({ app: a, i, v: a[1] })).sort((p, q) => q.v - p.v), big = list.shift();
    if (rest) list.push({ v: x.t.rest, i: -1 });
    const thin = 26, right = list.reduce((s, t) => s + t.v, 0), least = (t) => (rest && t.app && !t.app[2] ? 40 : thin), split = Math.min(0.56, Math.max(0.42, big.v / (big.v + right)));
    let spare = H, share = right;
    list.forEach((t) => (t.h = t.v / right * H));
    list.filter((t) => t.h < least(t)).forEach((t) => { t.h = least(t); t.fixed = true; spare -= t.h; share -= t.v; });
    list.filter((t) => !t.fixed).forEach((t) => (t.h = Math.max(thin, t.v / share * spare)));
    const tile = (t, cls) => {
      const kids = K.h('span', { class: 'tile-in' }, K.h('span', { class: 'app' }, t.i < 0 ? 'Everything else' : t.app[0]), rest && t.i >= 0 && K.h('span', { class: 'delta' }, K.short(t.app[1], t.app[2])), K.h('span', { class: 'time' }, K.time(t.v)));
      const style = { '--th': (t.h || H).toFixed(1) + 'px' };
      return t.i < 0 ? K.h('p', { class: 'tile tile--rest is-strip', style }, kids) : x.app(t.i, { class: 'tile ' + cls, style }, kids);
    };
    return K.h('div', { class: 'wall', style: { '--split': (split * 100).toFixed(1) + '%' } }, tile(big, 'tile--top'), K.h('div', { class: 'stack' }, list.map((t) => tile(t, t.h < 40 || (!rest && t.h < 64) ? 'is-strip' : t.h < 72 ? 'is-mid' : ''))));
  }
  const foot = (x) => K.h('div', { class: 'foot' }, x.sum && K.h('b', {}, x.sum), x.read.node);
  const trio = (x) => K.h('div', { class: 'trio', role: 'group', 'aria-label': 'Top three apps' }, x.apps.map((a, i) => x.app(i, { class: 'mini' }, K.h('span', { class: 'app' }, a[0]), K.h('span', { class: 'time' }, K.time(a[1])))));

  window.VERSION = {
    id: 'b', kit: K, credit: 'Set in Gabarito and Manrope.',
    eye: { build, wide: 1.6, poses: { away: { gx: 1, gy: 0.2, lid: 0.5 }, you: { gx: 0, gy: 0, lid: 0.22 }, hush: { gx: 0, gy: 0, lid: 1 }, dead: { gx: 0, gy: 0, lid: 0, dead: true } } },
    joke: { font: '800 *px Gabarito', big: [[40, 2], [34, 2], [30, 3], [26, 4], [22, 9]], panel: [[36, 1], [30, 2], [26, 3], [22, 9]], tight: [[28, 1], [24, 2], [21, 9]], set: [[26, 1], [21, 9]], figure: [[52, 1], [44, 1], [36, 2]] },
    card: (x) => [say(x.m, 262, 'big'), x.plain ? K.h('p', { class: 'note' }, x.plain) : [K.h('div', { class: 'seam' }, peek(x.m, 40), x.m.line && K.h('b', { class: 'sum' }, x.total)), wall(Object.assign({}, x, { t: Object.assign({}, x.t, { apps: x.apps }) }), 268, 116), x.read.node]],
    today: (x) => [say(x.m, 304, 'panel'), x.empty ? K.h('div', { class: 'under-peek' }, peek(x.m, 44), K.h('p', { class: 'slab note' }, x.note)) : [K.h('div', { class: 'seam' }, peek(x.m, 44), x.m.line && K.h('b', { class: 'sum' }, K.time(x.t.total))), wall(x, 308, 216, true), x.read.node]],
    week: (x) => [say(x.m, 304, 'tight'), x.pager, K.h('div', { class: 'week', role: 'group', 'aria-label': 'Time per day' },
      x.o.days.map((d, i) => x.day(i, { class: 'col' + (i === (x.busy < 0 ? 0 : x.busy) ? ' is-busy' : ''), style: { '--h': (d ? Math.max(6, d / x.max * 100) : 6).toFixed(1) + '%' } }, K.h('span', { class: 'col-space' }, i === (x.busy < 0 ? 0 : x.busy) && peek(x.m, 24), K.h('i', { class: d ? '' : 'is-none' })), K.h('span', { class: 'col-day' }, x.short[i]), K.h("span", { class: "col-time" }, d == null ? "\u00a0" : d ? K.time(d) : "0"))),
    ), foot(x), x.facts && [trio(x), x.facts]],
    month: (x) => [say(x.m, 304, 'tight'), K.h('div', { class: 'seam seam--cal' }, peek(x.m, 34), x.pager), K.h('div', { class: 'slab cal-slab' }, K.h('div', { class: 'cal-head', 'aria-hidden': 'true' }, x.short.map((d) => K.h('span', {}, d))),
      K.h('div', { class: 'cal', role: 'group', 'aria-label': 'Days of ' + x.o.label }, Array.from({ length: x.first }, () => K.h('span')), Array.from({ length: x.count }, (_, i) => { const v = x.o.days[i]; return x.day(i, { class: 'day heat-' + (v == null ? 'later' : !v ? 0 : Math.min(4, 1 + Math.floor(v / x.max * 3.999))) }, String(i + 1)); }))), foot(x), x.facts && [trio(x), x.facts]],
    settings: (x) => [say(x.m, 304, 'set'), K.h('div', { class: 'seam seam--set' }, peek(x.m, 34)), K.h('div', { class: 'slab slab--set' }, x.level, x.rows), x.credits],
    first: (x) => [say(x.m, 304, 'panel'), K.h('div', { class: 'under-peek' }, peek(x.m, 44), K.h('div', { class: 'slab' }, x.ask, x.how)), x.done],
    broken: (x) => [say(x.m, 304, 'panel'), K.h('div', { class: 'under-peek' }, peek(x.m, 44), K.h('div', { class: 'slab' }, x.note, x.retry))]
  };
})();
