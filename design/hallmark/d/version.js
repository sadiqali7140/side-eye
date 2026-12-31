/* D, Texts. Your day is what you sent. She replies in two messages: the fact, then the turn. */
(function () {
  const K = {};
  /* a typed face: two flat-topped eyes and a flat mouth, unimpressed at rest */
  function build(svg, size, el, tray) {
    svg.setAttribute('viewBox', '0 0 32 32');
    el('circle', { cx: 16, cy: 16, r: 15.5, class: 'eye-face' }, svg);
    const small = size <= 24, w = small ? 7 : 6.4, tall = small ? 8.5 : 8, line = small ? 2.8 : 2.2;
    const eyes = [9.6, 22.4].map((x) => ({ x, lid: el('path', { class: 'eye-pill' }, svg), cross: el('path', { d: 'M' + (x - 2.8) + ' 9.5 l5.6 5.6 m0 -5.6 l-5.6 5.6', class: 'eye-cross', 'stroke-width': small ? 3 : 2.4 }, svg) }));
    const mouth = el('path', { class: 'eye-cross', 'stroke-width': line }, svg);
    return (p) => {
      const h = Math.max(line, tall * (1 - p.lid)), dx = p.gx * 3.6, dy = p.gy * 3, top = 10 + tall - h + dy - (p.lid > 0.9 ? 2.5 : 0), c = Math.min(h, w / 2);
      eyes.forEach((e) => {
        const l = e.x + dx - w / 2, r = l + w, b = top + h;
        e.lid.setAttribute('d', 'M' + l + ' ' + top + ' H' + r + ' V' + (b - c) + ' A' + w / 2 + ' ' + c + ' 0 0 1 ' + l + ' ' + (b - c) + ' Z');
        e.lid.style.display = p.dead ? 'none' : ''; e.cross.style.display = p.dead ? '' : 'none';
      });
      mouth.setAttribute('d', 'M' + (12.4 + dx * 0.8) + ' ' + (23.4 + dy * 0.6) + ' h7.2');
      svg.classList.toggle('is-shut', svg.dataset.pose === 'hush');
    };
  }
  /* two messages, not one: the pause between them is the timing of the joke */
  function chat(m, w, scale, size) {
    const line = K.line(m, w - (m.line ? 32 : 12), scale);
    if (m.line) line.querySelectorAll('span').forEach((s) => s.classList.add('msg'));
    return K.h('section', { class: 'chat', 'aria-label': m.line ? 'Cece says' : m.under }, K.h('span', { class: 'name' }, 'Cece'), K.eye(size, m), line);
  }
  const fill = (f) => K.h('i', { class: 'fill pull', style: { '--f': f.toFixed(3) } });
  const sent = (x, apps, top, delta) => apps.map((a, i) => x.app(i, { class: 'sent' }, fill(a[1] / top), K.h('span', { class: 'app' }, a[0]), delta && K.h('span', { class: 'delta' }, K.short(a[1], a[2])), K.h('span', { class: 'time' }, K.time(a[1]))));
  const mine = (label, ...kids) => K.h('section', { class: 'mine', 'aria-label': label }, kids);
  const foot = (x, big) => K.h('div', { class: 'foot' }, x.read.node, big && K.h('b', {}, big));
  const trio = (x) => K.h('div', { class: 'trio', role: 'group', 'aria-label': 'Top three apps' }, x.apps.map((a, i) => x.app(i, { class: 'mini' }, K.h('span', { class: 'app' }, a[0]), K.h('span', { class: 'time' }, K.time(a[1])))));

  window.VERSION = {
    id: 'd', kit: K, tabsLast: true, noun: 'her face', credit: 'Set in Solway and Hanken Grotesk.',
    eye: { build, poses: { away: { gx: 1, gy: 0.3, lid: 0.55 }, you: { gx: 0, gy: 0, lid: 0.22 }, hush: { gx: 0, gy: 0, lid: 1 }, dead: { gx: 0, gy: 0, lid: 0, dead: true } } },
    joke: { font: '700 *px Solway', big: [[34, 1], [27, 2], [23, 3], [19, 9]], panel: [[34, 1], [26, 2], [22, 3], [19, 9]], tight: [[24, 1], [20, 2], [18, 9]], set: [[22, 1], [18, 9]], figure: [[42, 1], [34, 1], [28, 2]] },
    card: (x) => [chat(x.m, 218, 'big', 44), x.plain ? K.h('p', { class: 'note' }, x.plain) : mine('Your day', K.h('div', { class: 'group' }, sent(x, x.apps, x.top)), foot(x, x.m.line && x.total))],
    today: (x) => [chat(x.m, 258, 'panel', 44), x.empty ? K.h('p', { class: 'note' }, x.note) : mine('Your day', K.h('div', { class: 'group' + (x.full ? ' group--full' : '') }, sent(x, x.t.apps, x.top, true), K.h('p', { class: 'sent sent--rest' }, fill(x.t.rest / x.top), K.h('span', { class: 'app' }, 'Everything else'), K.h('span', { class: 'time' }, K.time(x.t.rest)))), foot(x, x.m.line && K.time(x.t.total)))],
    week: (x) => [chat(x.m, 258, 'tight', 40), mine('Your week', x.pager, K.h('div', { class: 'group group--days', role: 'group', 'aria-label': 'Time per day' }, x.o.days.map((d, i) => x.day(i, { class: 'sent' + (i === x.mark ? ' is-busy' : '') }, fill(d ? d / x.max : 0), K.h('span', { class: 'app' }, x.short[i]), K.h('span', { class: 'time' }, d == null ? '' : d ? K.time(d) : '0')))), foot(x, x.sum), x.facts && [trio(x), x.facts])],
    month: (x) => [chat(x.m, 258, 'tight', 40), mine('Your month', x.pager, K.h('div', { class: 'group group--cal' }, K.h('div', { class: 'cal-head', 'aria-hidden': 'true' }, x.short.map((d) => K.h('span', {}, d))), K.h('div', { class: 'cal', role: 'group', 'aria-label': 'Days of ' + x.o.label + ', a bigger dot is a longer day' }, Array.from({ length: x.first }, () => K.h('span')), Array.from({ length: x.count }, (_, i) => { const v = x.o.days[i]; return x.day(i, { class: 'day' + (i === x.mark ? ' is-busy' : '') + (v == null ? ' is-later' : '') }, K.h('i', { style: { '--s': (v ? Math.max(0.6, Math.sqrt(v / x.max)) : 0).toFixed(3) } }), K.h('span', {}, String(i + 1))); }))), foot(x, x.sum), x.facts && [trio(x), x.facts])],
    settings: (x) => [chat(x.m, 258, 'set', 40), K.h('div', { class: 'group group--set' }, x.level, x.rows), x.credits],
    first: (x) => [chat(x.m, 258, 'panel', 44), K.h('div', { class: 'group group--ask' }, x.ask, x.how), x.done],
    broken: (x) => [chat(x.m, 258, 'panel', 44), K.h('p', { class: 'note' }, x.note), x.retry]
  };
})();
