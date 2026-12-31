(function () {
  const F = window.FACES, A = window.Avatar, $ = (id) => document.getElementById(id), PICK = 'fringe';
  const MOODS = { bored: 'Bored side-eye', smirk: 'Smirk', flat: 'Unimpressed', pleased: 'Pleased', asleep: 'Asleep', alarmed: 'Alarmed' };
  const SCORES = { fringe: [5, 5, 3, 4], crop: [4, 4, 5, 3], profile: [4, 4, 3, 5], bun: [3, 3, 5, 3], specs: [4, 4, 4, 4], bob: [3, 4, 4, 5] };
  const WHY = window.WHY;
  const el = (tag, cls, ...kids) => { const n = document.createElement(tag); if (cls) n.className = cls; n.append(...kids.filter((k) => k != null)); return n; };
  function chips(box, list, on, run) {
    const all = list.map(([v, t]) => { const b = el('button', 'chip', t); b.type = 'button'; b.addEventListener('click', () => { mark(v); run(v); }); box.append(b); return [v, b]; });
    const mark = (v) => all.forEach(([k, b]) => b.setAttribute('aria-pressed', String(k === v)));
    mark(on); return mark;
  }

  chips($('skins'), [['a', 'A'], ['b', 'B'], ['c', 'C'], ['d', 'D']], 'a', (v) => { document.body.dataset.theme = 'skin-' + v; });
  const big = A.make(PICK, 360, 'bored', true); $('big').append(big);
  chips($('moods'), Object.entries(MOODS), 'bored', (m) => A.set(big, m, 280));
  $('hint').textContent = matchMedia('(hover: none)').matches ? 'Tap her. She also glances when you tap nearby.' : 'Point at her, press, or click. She also glances when you come near.';

  /* her own eye, as the taskbar would show it */
  const spec = window.TRAY_EYES(PICK), NS = 'http://www.w3.org/2000/svg';
  function trayEye(size, pose) {
    const mk = (tag, a, p) => { const e = document.createElementNS(NS, tag); for (const k in a) e.setAttribute(k, a[k]); if (p) p.append(e); return e; };
    const s = mk('svg', { width: size, height: size, 'aria-hidden': 'true' }); s.dataset.pose = pose; spec.build(s, size, mk)(Object.assign({ gx: 0, gy: 0, lid: 0 }, spec.poses[pose])); return s;
  }
  ['dark', 'light'].forEach((bar) => { const r = el('div', 'tray-row', bar === 'dark' ? 'Taskbar' : 'Light', ...['away', 'you', 'hush', 'dead'].flatMap((p) => [trayEye(16, p), trayEye(24, p)])); r.dataset.bar = bar; $('trays').append(r); });

  for (const k in F) {
    $(k in SCORES ? 'six' : 'more').append(el('figure', '', el('div', 'pair', A.make(k, 160, 'bored', true), A.make(k, 40, 'bored')), el('h3', '', F[k].name), el('p', '', F[k].style), el('p', '', F[k].link === 'Her own eye' ? 'Taskbar shows her own eye' : 'Taskbar eye stays a separate logo')));
    $('grid').append(el('div', 'mood-row', el('h3', '', F[k].name), el('div', 'mood-strip', ...Object.entries(MOODS).map(([m, t]) => el('div', 'mood', el('span', '', A.make(k, 96, m), A.make(k, 40, m)), t)))));
  }
  Object.keys(SCORES).sort((a, b) => sum(b) - sum(a)).forEach((k) => {
    const h = el('th', '', F[k].name); h.scope = 'row';
    $('scores').append(el('tr', '', h, ...SCORES[k].map((n) => el('td', '', String(n))), el('td', '', String(sum(k)))));
    $('losers').append(el('div', 'loser', A.make(k, 40, 'bored'), el('div', '', el('h3', '', F[k].name), el('p', '', WHY[k]))));
  });
  function sum(k) { return SCORES[k].reduce((a, b) => a + b, SCORES[k][0]); }

  /* the four versions, moved together */
  const frames = [...document.querySelectorAll('iframe')], ready = new Set(), cards = [...document.querySelectorAll('.one')];
  const post = (f, act, value) => f.contentWindow.postMessage({ act, value }, '*');
  let now = ['view', 'card'];
  const first = (f) => { ready.add(f); post(f, 'desk', 'dark'); post(f, ...now); };
  addEventListener('message', (e) => { const f = frames.find((x) => x.contentWindow === e.source); if (f && e.data && e.data.sideEye && !ready.has(f)) first(f); });
  const late = () => frames.forEach((f) => ready.has(f) || first(f));
  if (document.readyState === 'complete') late(); else addEventListener('load', late);
  const go = { card: ['view', 'card'], today: ['view', 'today'], first: ['state', 'first'], week: ['view', 'week'], broken: ['state', 'broken'] };
  let hush = false;
  chips($('views'), [['card', 'Hover card'], ['today', 'Panel'], ['week', 'Week'], ['first', 'First launch'], ['quiet', 'No joke'], ['hush', 'Hush'], ['broken', 'Broken']], 'card', (v) => {
    frames.forEach((f) => {
      post(f, 'state', 'normal'); post(f, 'hush', v === 'hush');
      post(f, 'line', v === 'quiet' ? 'none' : 'Three hours straight in Figma.|Nobody’s ever looked at me like that.');
      if (v === 'hush') post(f, 'hush', true);
      now = go[v] || ['view', 'card']; post(f, ...now);
      if (v === 'broken') post(f, 'view', 'card');
    });
  });
  const show = (i) => cards.forEach((c, n) => c.classList.toggle('is-shown', n === i));
  chips($('which'), [[0, 'A Poster'], [1, 'B Peek'], [2, 'C Moon'], [3, 'D Texts']], 0, show); show(0);
})();
