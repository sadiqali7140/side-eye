/* Side-eye, the chosen design. It began as a copy of version B and is polished from here; b/ stays as it was.
   B, Peek. The day is a wall of tiles sized by time, and Cece hides behind the biggest one. */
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
    const thin = 26, right = list.reduce((s, t) => s + t.v, 0), least = (t) => (rest && t.app && !t.app[2] ? 44 : thin), split = Math.min(0.56, Math.max(0.42, big.v / (big.v + right)));
    let spare = H, share = right;
    list.forEach((t) => (t.h = t.v / right * H));
    list.filter((t) => t.h < least(t)).forEach((t) => { t.h = least(t); t.fixed = true; spare -= t.h; share -= t.v; });
    list.filter((t) => !t.fixed).forEach((t) => (t.h = Math.max(thin, t.v / share * spare)));
    /* the change carries its own color, and says more or less in words as well */
    const change = (a) => K.h('span', { class: 'delta ' + (!a[2] ? 'is-new' : a[1] > a[2] ? 'is-more' : 'is-less') }, K.short(a[1], a[2]));
    const tile = (t, cls, extra) => {
      const kids = K.h('span', { class: 'tile-in' }, K.h('span', { class: 'app' }, t.i < 0 ? 'Everything else' : t.app[0]), K.h('span', { class: 'time' }, K.time(t.v)), rest && t.i >= 0 && change(t.app), extra);
      const style = { '--th': (t.h || H).toFixed(1) + 'px' };
      return t.i < 0 ? K.h('p', { class: 'tile tile--rest is-strip', style }, kids) : x.app(t.i, { class: 'tile ' + cls, style }, kids);
    };
    /* the biggest tile has room, so it uses it: how often, how long at once, how much of the day */
    const d = rest && K.D.detail(big.app[0], big.app[1], null), line = (v, t) => K.h('span', {}, K.h('b', {}, v), ' ' + t);
    const facts = d && K.h('span', { class: 'tile-facts' }, line(Math.round(big.v / x.t.total * 100) + '%', 'of today'), line(String(d.visits), 'visits'), line(K.time(d.longest), 'longest'));
    return K.h('div', { class: 'wall', style: { '--split': (split * 100).toFixed(1) + '%' } }, tile(big, 'tile--top', facts), K.h('div', { class: 'stack' }, list.map((t, n) => tile(t, 'rank-' + Math.min(3, n + 1) + (t.h < 40 || (!rest && t.h < 64) ? ' is-strip' : rest ? ' is-mid' : '')))));
  }
  /* total and comparison read together, beside her */
  const sum = (x, total) => K.h('div', { class: 'sumbox' + (total ? '' : ' is-quiet') + (x.full != null ? (x.t.total > x.t.before ? ' went-up' : ' went-down') : '') }, total && K.h('b', { class: 'sum' }, total), x.read.node);
  /* the average is a line across the week, so every day can be read against it */
  const mean = (x) => { const d = x.o.days.filter((v) => v); return d.length > 1 ? d.reduce((a, b) => a + b, 0) / d.length : 0; };
  const foot = (x) => K.h('div', { class: 'foot' }, x.sum && K.h('b', {}, x.sum), x.read.node);
  const trio = (x) => K.h('div', { class: 'trio', role: 'group', 'aria-label': 'Top three apps' }, x.apps.map((a, i) => x.app(i, { class: 'mini rank-' + (i + 1) }, K.h('span', { class: 'app' }, a[0]), K.h('span', { class: 'time' }, K.time(a[1])), K.h('i', { class: 'share', style: { '--share': (a[1] / x.total * 100).toFixed(1) + '%' } }))));

  /* ---------- New joke: on a timer, or a different line at every opening ---------- */
  const EVERY = [['open', 'Every time I open it'], [30, 'Every 30 minutes'], [60, 'Every hour'], [120, 'Every 2 hours'], [180, 'Every 3 hours']], SAME = 30000;
  let every = 2, up = false, shutAt = null, seen = null;
  function newJoke() {
    const out = K.h('output', { 'aria-live': 'polite' }), b = {};
    const sync = () => { out.textContent = EVERY[every][1]; b[-1].disabled = !every; b[1].disabled = every === EVERY.length - 1; };
    [[-1, 'more often', 'M2 6 L10 6'], [1, 'less often', 'M2 6 L10 6 M6 2 L6 10']].forEach(([d, word, path]) => {
      b[d] = K.h('button', { type: 'button', class: 'square', id: 'every' + d, 'aria-label': 'New joke, ' + word, onclick: () => {
        every += d; K.S.every = EVERY[every][0]; if (K.S.every === 'open') K.S.unread = false;
        sync(); if (b[d].disabled) b[-d].focus(); K.tell();
      } }, K.icon(path));
    });
    sync();
    return K.h('div', { class: 'row row--every', role: 'group', 'aria-label': 'New joke' }, K.h('span', {}, 'New joke'), K.h('span', { class: 'stepper' }, b[-1], out, b[1]));
  }
  /* Called before every draw. Card to panel never closes, so it is one opening, and so is coming back within 30 seconds.
     A line the prototype's own controls just chose is left alone. */
  function shown(now) {
    const S = K.S, key = () => S.joke + S.line;
    if (now && !up && every === 0 && shutAt != null && Date.now() - shutAt >= SAME && seen === key() && ['normal', 'long'].includes(S.data)) {
      const pool = K.linesFor(S.level); S.line = pool[(pool.indexOf(S.line) + 1) % pool.length]; S.joke = true;
    }
    if (up && !now) shutAt = Date.now();
    up = now; seen = key();
  }

  /* ---------- Erase history: the button opens a question over the lower half of Settings ---------- */
  let keep = null;
  function eraser(credits) {
    const bad = K.S.data === 'broken';
    const ask = K.h('button', { type: 'button', class: 'quiet', id: 'erase', 'aria-haspopup': 'dialog', disabled: bad, title: bad && 'Not while the file can’t be read', onclick: () => {
      const view = ask.closest('.view'), rest = [...view.children], face = K.eye(44, { pose: K.S.hush ? 'hush' : 'away' });
      /* she only looks at you when you reach for Erase */
      const look = (to) => () => K.S.hush || Avatar.set(face, to, 200), kept = K.h('button', { type: 'button', class: 'btn btn--primary', id: 'keep', onclick: () => keep() }, 'Keep');
      const gone = K.h('button', { type: 'button', class: 'btn', id: 'erase-yes', onpointerenter: look('flat'), onpointerleave: look('bored'), onfocus: look('flat'), onblur: look('bored'), onclick: () => {
        keep = null; Object.assign(K.S, { data: 'nothing', greet: 'Hi.|Have we met?', unread: false, pick: {} }); K.open('today', 'tab'); K.say('History erased.');
      } }, 'Erase');
      const sheet = K.h('div', { class: 'wipe', role: 'alertdialog', 'aria-labelledby': 'wipe-q', 'aria-describedby': 'wipe-d' }, K.h('span', { class: 'peek' }, face),
        K.h('div', { class: 'wipe-body' }, K.h('h2', { class: 'wipe-q', id: 'wipe-q' }, 'Forget everything?'), K.h('p', { id: 'wipe-d' }, 'I won’t remember you. This can’t be undone.'), K.h('div', { class: 'pairbtn' }, kept, gone)));
      rest.forEach((n) => { n.inert = true; });
      view.classList.add('is-asking'); view.append(sheet); kept.focus({ preventScroll: true });
      keep = () => { keep = null; if (!sheet.isConnected) return false; sheet.remove(); view.classList.remove('is-asking'); rest.forEach((n) => { n.inert = false; }); ask.focus({ preventScroll: true }); return true; };
    } }, 'Erase history');
    return K.h('div', { class: 'last' }, ask, credits);
  }

  window.VERSION = {
    shown, escape: () => !!keep && keep(),
    id: 'b', kit: K, credit: 'Set in Gabarito and Manrope.',
    eye: { build, wide: 1.6, poses: { away: { gx: 1, gy: 0.2, lid: 0.5 }, you: { gx: 0, gy: 0, lid: 0.22 }, hush: { gx: 0, gy: 0, lid: 1 }, dead: { gx: 0, gy: 0, lid: 0, dead: true } } },
    joke: { font: '800 *px Gabarito', big: [[40, 2], [34, 2], [30, 3], [26, 4], [22, 9]], panel: [[36, 1], [30, 2], [26, 3], [22, 9]], tight: [[28, 1], [24, 2], [21, 9]], set: [[24, 1], [19, 9]], figure: [[52, 1], [44, 1], [36, 2]] },
    card: (x) => [say(x.m, 262, 'big'), x.plain ? K.h('p', { class: 'note' }, x.plain) : [K.h('div', { class: 'seam' }, peek(x.m, 40), sum(x, x.m.line && x.total)), wall(Object.assign({}, x, { t: Object.assign({}, x.t, { apps: x.apps }) }), 268, 116)]],
    today: (x) => [say(x.m, 304, 'panel'), x.empty ? K.h('div', { class: 'under-peek' }, peek(x.m, 44), K.h('p', { class: 'slab note' }, x.note)) : [K.h('div', { class: 'seam' }, peek(x.m, 44), sum(x, x.m.line && K.time(x.t.total))), wall(x, 308, 222, true)]],
    week: (x) => [say(x.m, 304, 'tight'), x.pager, K.h('div', { class: 'week', role: 'group', 'aria-label': 'Time per day' }, mean(x) > 0 && K.h('i', { class: 'mean', style: { '--mean': (mean(x) / x.max).toFixed(3) } }),
      x.o.days.map((d, i) => x.day(i, { class: 'col load-' + (!d ? 0 : Math.min(3, 1 + Math.floor(d / x.max * 2.999))) + (i > 4 ? ' is-weekend' : '') + (i === (x.busy < 0 ? 0 : x.busy) ? ' is-busy' : ''), style: { '--h': (d ? Math.max(6, d / x.max * 100) : 6).toFixed(1) + '%' } }, K.h('span', { class: 'col-space' }, i === (x.busy < 0 ? 0 : x.busy) && peek(x.m, 24), K.h('i', { class: d ? '' : 'is-none' })), K.h('span', { class: 'col-day' }, x.short[i]), K.h("span", { class: "col-time" }, d == null ? "\u00a0" : d ? K.time(d) : "0"))),
    ), foot(x), x.facts && [trio(x), x.facts]],
    month: (x) => [say(x.m, 304, 'tight'), K.h('div', { class: 'seam seam--cal' }, peek(x.m, 34), x.pager), K.h('div', { class: 'slab cal-slab' }, K.h('div', { class: 'cal-head', 'aria-hidden': 'true' }, x.short.map((d) => K.h('span', {}, d))),
      K.h('div', { class: 'cal', role: 'group', 'aria-label': 'Days of ' + x.o.label }, Array.from({ length: x.first }, () => K.h('span')), Array.from({ length: x.count }, (_, i) => { const v = x.o.days[i]; return x.day(i, { class: 'day heat-' + (v == null ? 'later' : !v ? 0 : Math.min(4, 1 + Math.floor(v / x.max * 3.999))) }, String(i + 1)); }))), foot(x), x.facts && [trio(x), x.facts]],
    /* grouped by what a setting is about: her, the counting, this PC */
    settings: (x) => {
      const [hush, sites, idle, video, start, startup] = x.rows, small = (c) => { c.replaceChildren(K.h('p', {}, 'Side-eye 1.0 by Sadiq Ali'), K.h('p', {}, 'Nothing leaves this PC.')); c.title = 'Set in Gabarito and Manrope'; return c; }, dial = (row, name) => { row.firstChild.textContent = name; return row; }, group = (title, shown, ...kids) => K.h('section', { class: 'slab slab--set', 'aria-label': title }, shown && K.h('h2', { class: 'group-name' }, title), kids);
      const help = sites.querySelector('.row-help'); if (help) help.textContent = 'Browsers are one app. Video stops at the idle limit.';
      const top = say(x.m, 230, 'set'); top.append(peek(x.m, 34));
      return [top, group('Cece', false, x.level, newJoke(), hush), group('What counts as time', true, K.h('div', { class: 'dials' }, dial(idle, 'Idle limit'), dial(video, 'Video limit'), dial(start, 'New day at')), sites), group('On this PC', false, x.color, startup), eraser(small(x.credits))];
    },
    first: (x) => [say(x.m, 304, 'panel'), K.h('div', { class: 'under-peek' }, peek(x.m, 44), K.h('div', { class: 'slab' }, x.ask, x.how)), x.done],
    broken: (x) => [say(x.m, 304, 'panel'), K.h('div', { class: 'under-peek' }, peek(x.m, 44), K.h('div', { class: 'slab' }, x.note, x.retry))]
  };
})();
