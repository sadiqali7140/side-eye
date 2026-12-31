/* A, Poster. Two inks on newsprint: orange is Cece, teal is you, moss is where they cross. */
(function () {
  const K = {};
  const pc = (x) => (x * 100).toFixed(2) + '%';
  const bar = (cls, axis, v) => K.h('i', { class: cls, style: { [axis]: pc(v) } });

  /* a flat disc, a dot and an orange lid with a straight ink edge */
  function build(svg, size, el, tray) {
    svg.setAttribute('viewBox', '0 0 32 32');
    const w = size <= 16 ? 3 : size <= 24 ? 2.6 : size <= 32 ? 2.2 : 1.7, r = 15 - w / 2, dot = size <= 24 ? 5 : 5.2;
    const id = 'a' + Math.random().toString(36).slice(2);
    el('circle', { cx: 16, cy: 16, r }, el('clipPath', { id }, svg));
    const g = el('g', { 'clip-path': 'url(#' + id + ')' }, svg);
    el('rect', { width: 32, height: 32, class: 'eye-white' }, g);
    const pupil = el('circle', { r: dot, class: 'eye-dot' }, g), lid = el('rect', { width: 32, class: 'eye-lid' }, g), edge = el('rect', { width: 32, height: w, class: 'eye-line' }, g);
    const cross = el('path', { d: 'M10.5 10.5 L21.5 21.5 M21.5 10.5 L10.5 21.5', class: 'eye-cross', 'stroke-width': w * 1.3 }, g);
    el('circle', { cx: 16, cy: 16, r, class: 'eye-ring', 'stroke-width': w }, svg);
    return (p) => {
      const y = 1 + 19.5 * p.lid, shut = p.lid > 0.97;
      pupil.setAttribute('cx', 16 + p.gx * 6.6); pupil.setAttribute('cy', 16.5 + p.gy * 5.5);
      lid.setAttribute('height', shut ? 32 : y); edge.setAttribute('y', y - w / 2);
      cross.style.display = p.dead ? '' : 'none'; pupil.style.display = p.dead ? 'none' : ''; lid.style.display = edge.style.display = p.dead ? 'none' : '';
      svg.classList.toggle('is-shut', p.lid > 0.97 && svg.dataset.pose === 'hush');
    };
  }

  const field = (m, w, scale, size) => K.h('section', { class: 'field field--' + m.tone, 'aria-label': m.line ? 'Cece says' : m.under },
    K.h('div', { class: 'field-head' }, K.h('span', { class: 'name' }, 'Cece'), K.eye(size, m)), K.line(m, w, scale));
  const total = (x, note) => K.h('div', { class: 'total' }, x && K.h('b', {}, x), note);
  const row = (app, i, a) => app(i, { class: 'list-row' }, K.h('span', { class: 'app' }, a[0]), K.h('span', { class: 'time' }, K.time(a[1])));
  const list = (x) => K.h('div', { class: 'list', role: 'group', 'aria-label': 'Top three apps' }, x.apps.map((a, i) => row(x.app, i, a)));
  const pair = (now, was) => K.h('span', { class: 'pair', 'aria-hidden': 'true' }, bar('ink-2', '--w', was), bar('ink-1 pull-x', '--w', now), bar('ink-mix pull-x', '--w', Math.min(now, was)));

  window.VERSION = {
    id: 'a', kit: K, credit: 'Set in Anybody and Archivo.',
    eye: { build, poses: { away: { gx: 1, gy: 0.55, lid: 0.66 }, you: { gx: 0, gy: 0.25, lid: 0.48 }, hush: { gx: 0, gy: 0.4, lid: 1 }, dead: { gx: 0, gy: 0, lid: 0, dead: true } } },
    joke: { font: '900 *px Anybody', caps: true, big: [[44, 2], [33, 2], [27.6, 3], [23, 4], [19.2, 9]], panel: [[33, 2], [27.6, 2], [23, 3], [19.2, 9]], tight: [[23, 3], [19.2, 9]], set: [[19.2, 9]], figure: [[44, 1], [33, 2], [27.6, 3]] },
    card: (x) => [field(x.m, 260, 'big', 92), x.plain ? K.h('p', { class: 'note body' }, x.plain) : K.h('div', { class: 'body' }, total(x.m.line && x.total, x.read.node), list(x))],
    today: (x) => [field(x.m, 300, 'panel', 76), K.h('div', { class: 'body' }, x.empty ? K.h('p', { class: 'note' }, x.note) : [
      total(x.m.line && K.time(x.t.total), x.read.node),
      K.h('div', { class: 'bars' + (x.full ? ' bars--full' : '') }, x.t.apps.map((a, i) => x.app(i, { class: 'bar-row' }, K.h('span', { class: 'bar-text' }, K.h('span', { class: 'app' }, a[0]), K.h('span', { class: 'delta' }, K.short(a[1], a[2])), K.h('span', { class: 'time' }, K.time(a[1]))), pair(a[1] / x.top, a[2] / x.top))),
        K.h('p', { class: 'bar-text bars-rest' }, K.h('span', { class: 'app' }, 'Everything else'), K.h('span', { class: 'time' }, K.time(x.t.rest)))),
      K.h('ul', { class: 'key', 'aria-label': 'Bar colors' }, [['ink-1', 'Today'], ['ink-2', 'Last Monday'], ['ink-mix', 'Both']].map(([c, t]) => K.h('li', {}, K.h('i', { class: c }), t)))])],
    week: (x) => [field(x.m, 300, 'tight', 56), K.h('div', { class: 'body' }, x.pager, total(x.sum, x.read.node),
      K.h('div', { class: 'week', role: 'group', 'aria-label': 'Time per day' }, x.o.days.map((d, i) => x.day(i, { class: 'col' + (i === x.mark ? ' is-busy' : '') },
        K.h('span', { class: 'col-box' }, K.h('span', { class: 'col-value', style: { '--y': pc(d ? d / x.max : 0) } }, d == null ? '' : d ? K.time(d) : '0'), bar('col-bar pull-y', '--h', d ? d / x.max : 0)), K.h('span', { class: 'col-day' }, x.short[i])))),
      x.facts && [list(x), x.facts])],
    month: (x) => [field(x.m, 300, 'tight', 56), K.h('div', { class: 'body' }, x.pager, total(x.sum, x.read.node),
      K.h('div', { class: 'cal-head', 'aria-hidden': 'true' }, x.short.map((d) => K.h('span', {}, d))),
      K.h('div', { class: 'cal', role: 'group', 'aria-label': 'Days of ' + x.o.label }, Array.from({ length: x.first }, () => K.h('span')), Array.from({ length: x.count }, (_, i) => { const v = x.o.days[i]; return x.day(i, { class: 'day' + (i === x.mark ? ' is-busy' : '') + (v == null ? ' is-later' : '') }, K.h('span', {}, String(i + 1)), bar('pull-y', '--h', v ? Math.max(0.05, v / x.max) : 0)); })),
      x.facts && [list(x), x.facts])],
    settings: (x) => [field(x.m, 300, 'set', 56), K.h('div', { class: 'body body--settings' }, x.level, x.rows, x.credits)],
    first: (x) => [field(x.m, 300, 'panel', 76), K.h('div', { class: 'body' }, x.ask, x.how, x.done)],
    broken: (x) => [field(x.m, 300, 'panel', 76), K.h('div', { class: 'body' }, x.note, x.retry)]
  };
})();
