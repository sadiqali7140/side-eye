/* Everything the four versions have in common: state, the tray, the menu, opening
   and closing, settings, and the parts that react. A version decides how each
   surface is laid out (window.VERSION) and how it looks (its style.css). */
(function () {
  'use strict';
  const D = window.DATA, V = window.VERSION, Eye = window.Eye;
  const $ = (id) => document.getElementById(id);
  const DAYS = ['Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday', 'Sunday'];
  const VIEWS = ['today', 'week', 'month', 'settings'];
  const LEVELS = {
    behaved: ['Behaved', 'Dry, and safe for work.'],
    flirty: ['Flirty', 'Teasing, never explicit.'],
    feral: ['Feral', 'Dark and crude. No topic is off limits.']
  };
  const STEPS = {
    idle: { label: 'Idle limit', values: ['1 min', '2 min', '5 min', '10 min', '15 min'], at: 2 },
    video: { label: 'Video and call limit', values: ['15 min', '30 min', '1 hour', '2 hours', '3 hours'], at: 2 },
    start: { label: 'A new day starts at', values: ['12 AM', '1 AM', '2 AM', '3 AM', '4 AM', '5 AM', '6 AM'], at: 4 }
  };
  const S = {
    view: 'none', data: 'normal', line: D.LINES.flirty[0], joke: true, unread: false, level: 'flirty', hush: false,
    bar: 'dark', desk: 'dusk', motion: 'system', week: 6, month: 0, pinned: true, overflow: false, sheet: false,
    sites: true, startup: false, answered: null, running: true, tried: false, pick: {}
  };
  const EMBED = window.name === 'side-eye' || new URLSearchParams(location.search).has('embed');
  /* the last thing that touched the page: a finger has no hover, so it gets tap, tap again and hold */
  let touch = matchMedia('(hover: none)').matches;
  const mouse = (f) => (e) => { if (e.pointerType !== 'touch') f(e); };
  document.documentElement.classList.toggle('is-embed', EMBED);

  /* ---------- helpers ---------- */
  function h(tag, attrs, ...kids) {
    const n = document.createElement(tag);
    for (const k in attrs || {}) {
      const v = attrs[k];
      if (v == null || v === false) continue;
      if (k.startsWith('on')) n.addEventListener(k.slice(2), v);
      else if (k === 'class') n.className = v;
      else if (k === 'style') Object.entries(v).forEach(([a, b]) => n.style.setProperty(a, b));
      else n.setAttribute(k, v === true ? '' : v);
    }
    kids.flat(Infinity).forEach((c) => c != null && c !== false && n.append(c));
    return n;
  }
  function icon(path, stroke) {
    const t = document.createElement('template');
    t.innerHTML = '<svg width="12" height="12" viewBox="0 0 12 12" aria-hidden="true"><path d="' + path + '" fill="none" stroke="currentColor" stroke-width="' + (stroke || 2) + '"/></svg>';
    return t.content.firstChild;
  }
  const time = (m) => (m >= 60 ? Math.floor(m / 60) + 'h ' + String(m % 60).padStart(2, '0') + 'm' : m + 'm');
  const sum = (a) => a.reduce((x, y) => x + (y || 0), 0);
  const still = () => S.motion === 'reduced' || matchMedia('(prefers-reduced-motion: reduce)').matches;
  Eye.setReduced(still);
  const isPanel = (v) => VIEWS.includes(v);
  const diff = (now, was) => (now === was ? 'same as' : time(Math.abs(now - was)) + (now > was ? ' more than' : ' less than'));
  const short = (now, was) => (was ? diff(now, was).replace(/ than| as/, '') : 'none last Monday');

  /* ---------- her line ---------- */
  const ruler = document.createElement('canvas').getContext('2d');
  /* the biggest step at which the joke keeps to its line count and its longest word fits */
  function fit(text, width, steps) {
    const words = (V.joke.caps ? text.toUpperCase() : text).split(' ');
    for (const [px, lines] of steps) {
      ruler.font = V.joke.font.replace('*', px);
      let count = 1, run = '', ok = true;
      for (const w of words) {
        if (ruler.measureText(w).width > width) ok = false;
        const next = run ? run + ' ' + w : w;
        if (ruler.measureText(next).width > width) { count++; run = w; } else run = next;
      }
      if (ok && count <= lines) return px;
    }
    return steps[steps.length - 1][0];
  }
  /* fact, then turn. When she has nothing to say the figure takes the turn's place. */
  function line(m, width, scale) {
    const [fact, turn] = (m.line || '').split('|'), steps = V.joke[scale || 'big'];
    if (!m.line) return h('p', { class: 'line line--quiet' }, h('span', { class: 'turn', style: { '--turn': fit(m.figure, width, V.joke.figure) + 'px' } }, m.figure), h('span', { class: 'under' }, m.under));
    return h('p', { class: 'line' + (fact ? '' : ' line--bare') }, fact && h('span', { class: 'fact' }, fact + ' '), h('span', { class: 'turn', style: { '--turn': fit(turn, width, steps) + 'px' } }, turn));
  }
  function eye(size, m) {
    const svg = Eye.make(size, m.glance && m.pose === 'you' ? 'away' : m.pose, { live: true });
    if (m.glance && m.pose === 'you') setTimeout(() => Eye.look(svg, 'you'), 60);
    return svg;
  }

  /* what she is doing right now, for a surface with this line and this total */
  function mood(text, figure, under) {
    if (S.data === 'broken') return { line: D.SPECIAL.broken, pose: 'dead', tone: 'broken' };
    if (S.hush) return { figure, under, pose: 'hush', tone: 'hush' };
    if (text) return { line: text, pose: 'you', tone: 'speaks' };
    return { figure, under, pose: 'away', tone: 'quiet' };
  }
  const todayData = () => (S.data === 'long' ? D.LONG : S.sites ? D.TODAY : D.TODAY_APPS_ONLY);
  const todayMood = () => (S.data === 'nothing' ? mood(S.greet || D.SPECIAL.nothing, 'Nothing yet', 'Recording starts with the next app you use') : mood(S.joke ? S.line : null, time(todayData().total), 'Today so far'));
  const linesFor = (level) => D.LINES[level].filter((l) => S.sites || !D.aboutSite(l));
  function setSites(on) {
    S.sites = on;
    if (D.aboutSite(S.line)) S.line = on ? S.line : linesFor(S.level)[0];
  }

  /* ---------- things you can point at ----------
     One reading line per view. Hover or focus shows a detail there, click keeps it,
     a second click lets go. Arrow keys move through the group. */
  function reader(idle) {
    const words = h('span', {}, idle), node = h('p', { class: 'reading' }, words);
    let hover = null, focus = null, held = null;
    const paint = () => { const t = hover || focus || held; words.textContent = t || idle; node.classList.toggle('is-on', !!t); if (node._more) node._more(t); };
    return {
      node, hover: (t) => { hover = t; paint(); }, focus: (t) => { focus = t; paint(); }, hold: (t) => { held = t; paint(); }
    };
  }
  function group(key, count, cols, read, say, brief) {
    const held = S.pick[key], refs = [];
    if (held != null && held < count && say(held)) read.hold(brief(held));
    return (i, attrs, ...kids) => {
      const b = h('button', Object.assign({
        type: 'button', 'aria-pressed': String(held === i), 'aria-label': say(i), tabindex: i === (held != null && held < count ? held : 0) ? '0' : '-1',
        onpointerenter: mouse(() => read.hover(brief(i))), onpointerleave: mouse(() => read.hover(null)),
        onfocus: () => { if (b.matches(':focus-visible')) read.focus(brief(i)); }, onblur: () => read.focus(null),
        onclick: () => {
          const on = b.getAttribute('aria-pressed') !== 'true';
          refs.forEach((r) => r && r.setAttribute('aria-pressed', 'false'));
          b.setAttribute('aria-pressed', String(on));
          S.pick[key] = on ? i : null;
          read.hold(on ? brief(i) : null);
        },
        onkeydown: (e) => {
          const step = { ArrowRight: 1, ArrowLeft: -1, ArrowDown: cols, ArrowUp: -cols }[e.key], to = refs[i + step];
          if (!step) return;
          e.preventDefault();
          if (to) { b.tabIndex = -1; to.tabIndex = 0; to.focus(); }
        }
      }, attrs), kids);
      refs[i] = b;
      return b;
    };
  }
  /* the reading line leaves out the name, which the row already shows; the spoken label keeps it */
  const appBrief = (list, span) => (i) => { const a = list[i], d = D.detail(a[0], a[1], span); return d.visits + ' visits, longest ' + time(d.longest); };
  const appSay = (list, span) => (i) => list[i][0] + ': ' + time(list[i][1]) + ', ' + appBrief(list, span)(i);

  /* ---------- models the versions lay out ---------- */
  function todayModel(glance) {
    const t = todayData(), m = Object.assign(todayMood(), { glance });
    const read = reader(diff(t.total, t.before) + ' last Monday');
    return { m, empty: S.data === 'nothing', t, read, app: group('today', t.apps.length, 1, read, appSay(t.apps, null), appBrief(t.apps, null)), top: Math.max(...t.apps.map((a) => Math.max(a[1], a[2]))), full: t.apps.length > 5,
      note: 'An app shows up here after two seconds of use.' + (S.sites ? ' Private browsing counts as the browser only.' : '') };
  }
  function spanModel(kind, glance) {
    const fresh = S.data === 'nothing', wk = kind === 'week';
    const o = fresh ? (wk ? { label: '18 to 24 January', days: [0, null, null, null, null, null, null], empty: true } : Object.assign({}, D.MONTHS[1], { days: Array(18).fill(0), empty: true, line: null })) : wk ? D.WEEKS[S.week] : D.MONTHS[S.month];
    const at = fresh ? 0 : S[kind], of = fresh ? 1 : (wk ? D.WEEKS : D.MONTHS).length;
    const total = sum(o.days), some = o.days.filter((d) => d), max = Math.max(60, ...o.days.map((d) => d || 0)), busy = some.length ? o.days.indexOf(max) : -1, mean = some.length ? total / some.length : 0;
    const under = o.running || fresh ? 'This ' + kind + ' so far' : o.empty ? 'Nothing recorded' : 'All ' + kind;
    const m = Object.assign(mood(o.empty ? (fresh ? S.greet || D.SPECIAL.nothing : D.SPECIAL.emptyWeek) : S.joke ? o.line : null, o.empty ? '0h 00m' : time(total), under), { glance });
    const name = (i) => (wk ? DAYS[i] : DAYS[(o.first + i) % 7] + ' ' + (i + 1) + ' ' + o.name);
    const text = (name, i) => {
      const v = o.days[i];
      if (v == null) return name(i) + ': not yet';
      if (!v) return name(i) + ': nothing recorded';
      const off = Math.round(v - mean);
      return name(i) + ': ' + time(v) + (some.length < 2 ? '' : i === busy ? ', the busiest' : Math.abs(off) < 5 ? ', a usual day' : ', ' + time(Math.abs(off)) + (off > 0 ? ' over' : ' under') + ' average');
    };
    const say = (i) => text(name, i), brief = (i) => text((n) => (wk ? DAYS[n] : DAYS[(o.first + n) % 7].slice(0, 3) + ' ' + (n + 1)), i);
    const read = reader(o.empty ? (fresh ? 'Days fill in as you use the PC.' : 'The PC was off, or nobody touched it.') : 'Average day ' + time(Math.round(mean)));
    const apps = !S.sites && o.appsOnly || o.apps || [], span = o.running && some.length === 1 ? null : o;
    const count = wk ? 7 : o.count;
    return {
      m, o, kind, wk, total, sum: m.line && !o.empty ? time(total) : null, max, busy, mark: some.length > 1 ? busy : -1, read, count, first: wk ? 0 : o.first, name, apps, short: DAYS.map((d) => d.slice(0, 3)),
      day: group(kind + at, count, wk ? 1 : 7, read, say, brief), app: group(kind + at + 'apps', apps.length, 1, read, appSay(apps, span), appBrief(apps, span)),
      pager: pager(kind, o.label, at, of), facts: !o.empty && facts(o, wk ? DAYS[busy] : DAYS[(o.first + busy) % 7].slice(0, 3) + ' ' + (busy + 1))
    };
  }
  function pager(kind, label, i, count) {
    const go = (d) => () => { S[kind] = i + d; render('page'); const b = document.querySelector('[data-go="' + d + '"]:not(:disabled)') || document.querySelector('[data-go]:not(:disabled)'); if (b) b.focus(); };
    const arrow = (d) => h('button', { type: 'button', class: 'square', 'data-go': d, disabled: i + d < 0 || i + d >= count, 'aria-label': (d < 0 ? 'Previous ' : 'Next ') + kind, onclick: go(d) }, icon(d < 0 ? 'M8 1.5 L3.5 6 L8 10.5' : 'M4 1.5 L8.5 6 L4 10.5'));
    return h('div', { class: 'pager' }, h('h2', { class: 'range' }, label), arrow(-1), arrow(1));
  }
  const facts = (o, busiest) => h('dl', { class: 'facts' }, [['Busiest day', busiest], ['Most visited', o.visited[0] + ', ' + o.visited[1] + ' visits'], ['Longest stretch', o.stretch[0] + ', ' + time(o.stretch[1])]].map(([a, b]) => h('div', {}, h('dt', {}, a), h('dd', {}, b))));

  /* ---------- settings parts ---------- */
  /* let the control show its own result, then refresh what depends on it */
  function later(id) {
    setTimeout(() => {
      if (S.view !== 'settings') return;
      const had = document.activeElement && document.activeElement.id === id;
      render('page');
      if (had && $(id)) $(id).focus({ preventScroll: true });
    }, still() ? 0 : 150);
  }
  function toggle(id, label, get, set, help, refresh) {
    const word = h('span', { class: 'switch-word' }, get() ? 'On' : 'Off');
    const b = h('button', { type: 'button', role: 'switch', class: 'switch', id: 'set-' + id, 'aria-checked': String(get()), 'aria-labelledby': id + '-l', 'aria-describedby': help ? id + '-h' : null, onclick: () => {
      set(!get()); b.setAttribute('aria-checked', String(get())); word.textContent = get() ? 'On' : 'Off'; renderTray(); tell();
      if (refresh) later('set-' + id);
    } }, word, h('i', {}));
    return h('div', { class: 'row' + (help ? ' row--help' : '') }, h('span', { id: id + '-l' }, label), b, help && h('p', { class: 'row-help', id: id + '-h' }, help));
  }
  function stepper(k) {
    const s = STEPS[k], out = h('output', { 'aria-live': 'polite' }, s.values[s.at]), b = {};
    const sync = () => { out.textContent = s.values[s.at]; b[-1].disabled = s.at === 0; b[1].disabled = s.at === s.values.length - 1; };
    [[-1, 'less', 'M2 6 L10 6'], [1, 'more', 'M2 6 L10 6 M6 2 L6 10']].forEach(([d, word, path]) => {
      b[d] = h('button', { type: 'button', class: 'square', id: k + d, 'aria-label': s.label + ', ' + word, onclick: () => { s.at += d; sync(); if (b[d].disabled) b[-d].focus(); } }, icon(path));
    });
    sync();
    return h('div', { class: 'row', role: 'group', 'aria-label': s.label }, h('span', {}, s.label), h('span', { class: 'stepper' }, b[-1], out, b[1]));
  }
  function settingsModel() {
    const m = S.hush && S.data !== 'broken' ? { figure: 'Hush', under: 'No jokes. Names and times stay.', pose: 'hush', tone: 'hush' } : todayMood();
    const note = h('span', { class: 'level-note' }, LEVELS[S.level][1]);
    return {
      m,
      level: h('fieldset', { class: 'levels' }, h('legend', {}, h('span', {}, 'Joke level'), note), h('div', { class: 'seg' }, Object.keys(LEVELS).map((k) => [
        h('input', { type: 'radio', name: 'level', id: 'level-' + k, value: k, checked: S.level === k, onchange: () => { S.level = k; S.line = linesFor(k)[0]; S.joke = true; note.textContent = LEVELS[k][1]; tell(); later('level-' + k); } }),
        h('label', { for: 'level-' + k }, LEVELS[k][0])]))),
      rows: [
        toggle('hush', 'Hush', () => S.hush, (v) => (S.hush = v), null, true),
        toggle('sites', 'Track websites', () => S.sites, setSites, !S.sites && 'Browsers count as one app. Online video stops at the idle limit.', true),
        stepper('idle'), stepper('video'), stepper('start'),
        toggle('startup', 'Start with Windows', () => S.startup, (v) => (S.startup = v))
      ],
      credits: h('footer', { class: 'credits' }, h('p', {}, 'Side-eye 1.0 by Sadiq Ali. Nothing leaves this PC.'), h('p', {}, V.credit))
    };
  }

  /* ---------- first launch and broken ---------- */
  function firstModel(glance) {
    const answer = (v) => h('button', { type: 'button', class: 'btn', 'aria-pressed': String(S.answered === v), id: 'start-' + v, onclick: (e) => { S.answered = v; S.startup = v === 'yes'; e.currentTarget.parentNode.querySelectorAll('.btn').forEach((b) => b.setAttribute('aria-pressed', String(b.id === 'start-' + v))); } }, v === 'yes' ? 'Yes, start me' : 'No');
    return {
      m: { line: D.SPECIAL.first, pose: 'you', tone: 'speaks', glance },
      ask: h('div', { class: 'ask' }, h('h2', { class: 'ask-head' }, 'Start with Windows?'), h('div', { class: 'pairbtn' }, answer('yes'), answer('no'))),
      how: h('div', { class: 'ask' }, h('h2', { class: 'ask-head' }, 'Keep me by the clock'),
        h('div', { class: 'howto', role: 'img', 'aria-label': 'The eye is dragged from the box above the arrow onto the taskbar, next to the clock' },
          h('span', { class: 'howto-box' }, Eye.make(24, 'away', { tray: true })), h('span', { class: 'howto-path' }),
          h('span', { class: 'howto-bar', 'data-bar': 'dark' }, h('span', { class: 'howto-arrow' }, icon('M2 8 L6 4 L10 8', 1.5)), h('span', { class: 'howto-land' }, Eye.make(24, 'you', { tray: true })), h('span', { class: 'howto-clock' }, '5:48 PM'))),
        h('p', { class: 'note' }, 'Windows may hide me under the arrow. Open it and drag me down next to the clock.')),
      done: h('button', { type: 'button', class: 'btn btn--primary btn--wide', onclick: () => { S.data = 'nothing'; close(true); } }, 'Got it')
    };
  }
  const brokenModel = () => ({
    m: mood(null, '', ''),
    note: h('p', { class: 'note', role: 'status' }, S.tried ? 'Still can’t read them. Restart the PC, then try again.' : 'The file with your times is locked or damaged. Close any backup or cleanup app, then try again.'),
    retry: h('button', { type: 'button', class: 'btn btn--primary', id: 'retry', onclick: () => { S.tried = true; render('page'); $('retry').focus(); } }, 'Try again')
  });

  /* ---------- surfaces ---------- */
  function card(glance) {
    const t = todayData(), m = Object.assign(todayMood(), { glance }), plain = S.data === 'broken' ? (touch ? 'Tap ' : 'Click ') + (V.noun || 'the eye') + ' to see what to do.' : S.data === 'nothing' ? (S.hush ? 'No apps to show yet.' : 'An app shows up here after two seconds of use.') : null;
    const top3 = t.apps.slice(0, 3), read = reader(m.line ? 'Today' : 'Where most of it went'), pick = S.pick; S.pick = {};
    const make = group('card', 3, 1, read, appSay(top3, null), appBrief(top3, null)); S.pick = pick;
    /* a row on the card opens Today with that app held */
    const app = (i, attrs, ...kids) => { const b = make(i, attrs, ...kids).cloneNode(true); b.tabIndex = -1; b.removeAttribute('aria-pressed'); b.addEventListener('pointerenter', mouse(() => read.hover(appBrief(top3, null)(i)))); b.addEventListener('pointerleave', mouse(() => read.hover(null))); b.addEventListener('click', () => { S.pick.today = i; open('today'); }); return b; };
    return h('div', { class: 'card is-' + m.tone, id: 'card', role: 'group', 'aria-label': 'Side-eye, today', onpointerenter: mouse(() => clearTimeout(hoverT)), onpointerleave: mouse(leave) }, V.card({ m, t, plain, app, read, apps: top3, total: time(t.total), top: top3[0][1] }));
  }
  function panel(glance) {
    const first = S.data === 'first', broken = S.data === 'broken' && S.view !== 'settings';
    const tabs = !first && h('div', { class: 'tabs', role: 'tablist', 'aria-label': 'Side-eye' }, VIEWS.map((n, i) =>
      h('button', {
        type: 'button', role: 'tab', id: 'tab-' + n, class: 'tab', 'aria-controls': 'view', 'aria-selected': String(S.view === n), tabindex: S.view === n ? '0' : '-1', onclick: () => open(n, 'tab'),
        onkeydown: (e) => { const j = { ArrowRight: i + 1, ArrowLeft: i - 1, Home: 0, End: 3 }[e.key]; if (j == null) return; e.preventDefault(); open(VIEWS[(j + 4) % 4], 'tab'); }
      }, n[0].toUpperCase() + n.slice(1))));
    const model = first ? firstModel(glance) : broken ? brokenModel() : S.view === 'settings' ? settingsModel() : S.view === 'today' ? todayModel(glance) : spanModel(S.view, glance);
    const body = first ? V.first(model) : broken ? V.broken(model) : V[S.view](model);
    const view = h('div', { class: 'view view--' + (first ? 'first' : broken ? 'broken' : S.view), id: 'view', role: first ? null : 'tabpanel', 'aria-labelledby': first ? null : 'tab-' + S.view, tabindex: '-1' }, body);
    return h('div', { class: 'panel is-' + model.m.tone, id: 'panel', role: 'dialog', 'aria-label': first ? 'Welcome to Side-eye' : 'Side-eye' }, V.tabsLast ? [view, tabs] : [tabs, view]);
  }
  function menu() {
    const keys = (e) => {
      const items = [...document.querySelectorAll('.menu button')], i = items.indexOf(document.activeElement), j = { ArrowDown: i + 1, ArrowUp: i - 1, Home: 0, End: items.length - 1 }[e.key];
      if (e.key === 'Tab') { e.preventDefault(); close(true); return; }
      if (j == null) return;
      e.preventDefault(); items[(j + items.length) % items.length].focus();
    };
    const item = (label, run, attrs, extra) => h('button', Object.assign({ type: 'button', role: 'menuitem', tabindex: '-1', onclick: run }, attrs), label, extra);
    return h('div', { class: 'menu', id: 'menu', role: 'menu', 'aria-label': 'Side-eye', onkeydown: keys },
      item('Hush', (e) => { S.hush = !S.hush; const b = e.currentTarget; b.setAttribute('aria-checked', String(S.hush)); b.querySelector('.menu-state').textContent = S.hush ? 'On' : 'Off'; renderTray(); tell(); setTimeout(() => S.view === 'menu' && close(true), still() ? 0 : 160); }, { role: 'menuitemcheckbox', 'aria-checked': String(S.hush) }, h('span', { class: 'menu-state' }, S.hush ? 'On' : 'Off')),
      item('Settings', () => open('settings')),
      item('Quit', () => { S.running = false; close(); say('Side-eye has quit.'); }));
  }

  /* ---------- the tray ---------- */
  let hoverT, holdT, trayBtn, hold = false, dragged = false, held = false;
  const trayPose = () => (S.data === 'broken' ? 'dead' : S.hush ? 'hush' : S.unread || (S.view !== 'none' && S.view !== 'menu' && (S.joke || !['normal', 'long'].includes(S.data))) ? 'you' : 'away');
  const leave = () => { clearTimeout(hoverT); if (S.view === 'card') hoverT = setTimeout(() => S.view === 'card' && close(), 220); };
  function makeTray() {
    const svg = Eye.make(16, trayPose(), { tray: true });
    return h('button', {
      type: 'button', class: 'tray-btn tray-eye', 'aria-haspopup': 'dialog',
      onpointerenter: mouse(() => { clearTimeout(hoverT); if (S.view === 'none') { Eye.react(svg, 'hover'); hoverT = setTimeout(() => S.view === 'none' && open('card'), 120); } }),
      onpointerleave: (e) => { Eye.react(svg, 'rest'); clearTimeout(holdT); if (e.pointerType !== 'touch') leave(); },
      onfocus: () => { if (S.view === 'none' && !hold && trayBtn.matches(':focus-visible')) open('card'); },
      onblur: () => { if (!touch && S.view === 'card' && !trayBtn.matches(':hover') && !document.querySelector('.card:hover')) close(); },
      onclick: () => { clearTimeout(hoverT); if (dragged || held) { dragged = held = false; return; } isPanel(S.view) ? close(true) : open(touch && S.view !== 'card' ? 'card' : 'today'); Eye.blink(svg); },
      oncontextmenu: (e) => { e.preventDefault(); clearTimeout(hoverT); if (S.view !== 'menu' && !dragged) open('menu'); },
      onkeydown: (e) => { if (e.key === 'ContextMenu' || (e.shiftKey && e.key === 'F10')) { e.preventDefault(); open('menu'); } },
      onpointerdown: (e) => {
        Eye.react(svg, 'press'); drag(e);
        held = false;
        if (e.pointerType === 'touch') holdT = setTimeout(() => { if (!dragged) { held = true; open('menu'); } }, 480);
      },
      onpointerup: () => clearTimeout(holdT), onpointercancel: () => clearTimeout(holdT)
    }, svg);
  }
  function renderTray() {
    $('taskbar').dataset.bar = S.bar;
    $('arrow').setAttribute('aria-expanded', String(S.overflow));
    trayBtn = trayBtn || makeTray();
    let home = null, pocket = document.querySelector('.overflow');
    if (S.running && S.pinned) home = $('tray');
    else if (S.running && S.overflow) {
      if (!pocket) $('desk').append(pocket = h('div', { class: 'overflow', role: 'group', 'aria-label': 'Hidden icons' }));
      home = pocket; pocket.dataset.bar = S.bar;
    }
    if (home && trayBtn.parentNode !== home) home.append(trayBtn);
    if (!home) trayBtn.remove();
    if (pocket && home !== pocket) pocket.remove();
    trayBtn.setAttribute('aria-label', 'Side-eye' + (S.unread ? ', Cece has something to say' : ''));
    Eye.look(trayBtn.firstChild, trayPose());
  }
  /* dragging the eye out from under the arrow, the way Windows does it */
  function drag(e) {
    if (S.pinned || e.button !== 0) return;
    const x0 = e.clientX, y0 = e.clientY, btn = trayBtn;
    const move = (m) => {
      if (Math.hypot(m.clientX - x0, m.clientY - y0) > (m.pointerType === 'touch' ? 10 : 4)) { dragged = true; clearTimeout(hoverT); clearTimeout(holdT); if (S.view === 'card') { S.view = 'none'; $('flyouts').replaceChildren(); } }
      btn.style.transform = 'translate(' + (m.clientX - x0) + 'px,' + (m.clientY - y0) + 'px)';
    };
    const up = (m) => {
      removeEventListener('pointermove', move); removeEventListener('pointerup', up); removeEventListener('pointercancel', up);
      btn.style.transform = '';
      if (dragged && m.clientY >= $('taskbar').getBoundingClientRect().top) { S.pinned = true; S.overflow = false; render(); say('The eye is on the taskbar.'); }
      setTimeout(() => (dragged = false), 0);
    };
    addEventListener('pointermove', move); addEventListener('pointerup', up); addEventListener('pointercancel', up);
  }

  /* ---------- open, close, render ---------- */
  let quiet = false;
  function open(view, how) {
    clearTimeout(hoverT);
    S.running = true;
    const was = S.view;
    S.view = view;
    if (view !== 'menu') S.unread = false;
    if (S.overflow && S.pinned) S.overflow = false;
    render(how === 'tab' || was === view ? 'page' : 'open');
    if (quiet) return;
    if (how === 'tab') $('tab-' + view).focus();
    else if (isPanel(view)) { const f = document.querySelector('.panel [aria-selected="true"], .panel .btn'); if (f) f.focus({ preventScroll: true }); }
    else if (view === 'menu') document.querySelector('.menu button').focus({ preventScroll: true });
  }
  function close(refocus) {
    S.view = 'none';
    render();
    if (refocus && !quiet) { hold = true; (trayBtn.isConnected ? trayBtn : $('arrow')).focus({ preventScroll: true }); hold = false; }
  }
  /* cut a long name to what fits; the full name stays in the button's label and the reading line */
  function shorten(n) {
    let t = n.textContent;
    while (n.scrollWidth > n.clientWidth && t.length > 1) { t = t.slice(0, -1).trimEnd(); n.textContent = t + '…'; }
  }
  function render(how) {
    if (V.shown) V.shown(S.view !== 'none' && S.view !== 'menu');
    $('desk').dataset.desk = S.desk;
    document.documentElement.classList.toggle('is-still', S.motion === 'reduced');
    renderTray();
    const glance = how === 'open' && !still();
    const scroll = $('view') && how === 'page' ? $('view').scrollTop : 0;
    const node = S.view === 'card' ? card(glance) : S.view === 'menu' ? menu() : isPanel(S.view) ? panel(glance) : null;
    if (node && how === 'open') node.classList.add('is-arriving');
    $('flyouts').replaceChildren(...(node ? [node] : []));
    if (node) node.querySelectorAll('.app').forEach(shorten);
    if (node && S.view === 'settings') $('view').scrollTop = scroll;
    if (node && !isPanel(S.view) && trayBtn.isConnected) {
      const d = $('desk').getBoundingClientRect(), r = trayBtn.getBoundingClientRect(), mid = r.left + r.width / 2 - d.left;
      node.style.setProperty('--right', Math.max(12, Math.min(d.width - node.offsetWidth - 12, d.width - mid - node.offsetWidth / 2)) + 'px');
    }
    renderSheet();
    tell();
  }
  const say = (t) => ($('say').textContent = t);
  addEventListener('keydown', (e) => {
    if (e.key !== 'Escape') return;
    if (V.escape && V.escape()) { e.preventDefault(); return; }
    if (S.view !== 'none') { e.preventDefault(); close(S.view !== 'card'); } else if (S.overflow) { S.overflow = false; render(); }
  });
  addEventListener('pointerdown', (e) => { touch = e.pointerType === 'touch'; }, true);
  document.addEventListener('pointerdown', (e) => {
    if (S.view === 'none' || (S.view === 'card' && e.pointerType !== 'touch')) return;
    if (!e.target.closest('.card, .panel, .menu, .tray-eye, .strip')) close();
  });
  $('arrow').addEventListener('click', () => { S.overflow = !S.overflow; S.view = 'none'; render(); });

  function renderSheet() {
    const box = $('sheet');
    box.hidden = !S.sheet;
    if (!S.sheet || box.childElementCount) return;
    const sizes = [16, 20, 24, 32];
    ['dark', 'light'].forEach((bar) => box.append(h('table', { class: 'sizes', 'data-bar': bar }, h('caption', {}, bar === 'dark' ? 'Dark taskbar' : 'Light taskbar'),
      h('thead', {}, h('tr', {}, h('td'), sizes.map((s) => h('th', { scope: 'col' }, s + ' px')))),
      h('tbody', {}, [['away', 'Looking away'], ['you', 'Looking at you'], ['hush', 'Hush'], ['dead', 'Broken']].map(([p, name]) => h('tr', {}, h('th', { scope: 'row' }, name), sizes.map((s) => h('td', {}, Eye.make(s, p, { tray: true })))))))));
  }

  /* ---------- the control strip talks to act() ---------- */
  function act(what, v) {
    if (what === 'view') {
      if (S.data === 'first' && v !== 'today') { S.data = 'normal'; S.pinned = true; }
      if (!S.pinned && (v === 'card' || v === 'menu')) S.overflow = true;
      v === 'none' ? close() : open(v);
    } else if (what === 'state') {
      S.tried = false; S.greet = null; S.running = true; S.pick = {}; S.pinned = v !== 'first'; S.overflow = false; S.answered = null;
      S.data = v === 'emptyweek' ? 'normal' : v;
      if (v === 'emptyweek') { S.week = 3; open('week'); return; }
      if (S.week === 3) S.week = 6;
      open(v === 'first' || S.view === 'none' || S.view === 'menu' ? 'today' : S.view);
    } else if (what === 'line') {
      S.joke = v !== 'none'; if (S.joke) S.line = v;
      for (const k in D.LINES) if (D.LINES[k].includes(v)) S.level = k;
      if (v === D.SPECIAL.long) S.level = 'feral';
      S.hush = false; if (S.data !== 'long') S.data = 'normal';
      const q = quiet; quiet = true; open(['none', 'menu', 'card'].includes(S.view) ? 'card' : S.view === 'settings' ? 'settings' : 'today'); quiet = q;
    } else if (what === 'arrive') {
      const pool = linesFor(S.level), next = pool[(pool.indexOf(S.line) + 1) % pool.length];
      Object.assign(S, { line: next, joke: true, hush: false, data: 'normal', running: true, view: 'none', unread: false, pinned: true });
      render();
      setTimeout(() => { S.unread = true; render(); say('Cece has something to say.'); }, 500);
    } else {
      if (what === 'hush') S.hush = v;
      if (what === 'sites') setSites(v);
      if (what === 'bar') S.bar = v;
      if (what === 'desk') S.desk = v;
      if (what === 'motion') S.motion = v;
      if (what === 'icon') Object.assign(S, { pinned: v === 'tray', overflow: v !== 'tray', view: 'none', running: true });
      if (what === 'sheet') Object.assign(S, { sheet: v, view: v ? 'none' : S.view });
      render('page');
    }
  }
  const sync = !EMBED && window.Controls ? window.Controls($('controls'), () => S, act) : () => {};
  const PUBLIC = ['view', 'data', 'line', 'joke', 'level', 'hush', 'bar', 'desk', 'motion', 'week', 'month', 'pinned', 'sheet', 'sites'];
  function tell() {
    sync();
    const o = {}; PUBLIC.forEach((k) => (o[k] = S[k]));
    if (EMBED) { parent.postMessage({ sideEye: V.id, state: o }, '*'); return; }
    if (location.protocol !== 'file:' && !/^(localhost|127\.0\.0\.1)$/.test(location.hostname)) return;
    const q = new URLSearchParams({ view: S.view, data: S.data, level: S.level, bar: S.bar, desk: S.desk, week: S.week, month: S.month });
    if (S.hush) q.set('hush', 1); if (!S.joke) q.set('joke', 0); if (!S.sites) q.set('sites', 0); if (S.sheet) q.set('sheet', 1); if (S.motion === 'reduced') q.set('motion', 'reduced'); if (!S.pinned) q.set('pinned', 0);
    if (S.line === D.SPECIAL.long) q.set('line', 'long'); if (S.line === D.SPECIAL.short) q.set('line', 'short');
    try { history.replaceState(null, '', '#' + q); } catch (_) { /* some file viewers refuse */ }
  }
  addEventListener('message', (e) => {
    if (e.source !== parent || !e.data || !e.data.act) return;
    quiet = true; act(e.data.act, e.data.value); quiet = false;
  });
  function readHash() {
    const q = new URLSearchParams(location.hash.slice(1)), has = (k, list) => list.includes(q.get(k)) && (S[k] = q.get(k));
    has('view', ['none', 'card', 'menu'].concat(VIEWS)); has('data', ['normal', 'first', 'nothing', 'long', 'broken']);
    has('bar', ['dark', 'light']); has('desk', ['dusk', 'dark', 'light']); has('motion', ['system', 'reduced']);
    S.sites = q.get('sites') !== '0';
    if (has('level', Object.keys(LEVELS))) S.line = linesFor(S.level)[0];
    if (q.get('week') in D.WEEKS) S.week = +q.get('week');
    if (q.get('month') in D.MONTHS) S.month = +q.get('month');
    S.hush = q.get('hush') === '1'; S.joke = q.get('joke') !== '0'; S.sheet = q.get('sheet') === '1'; S.pinned = q.get('pinned') !== '0';
    if (['long', 'short'].includes(q.get('line'))) S.line = D.SPECIAL[q.get('line')];
  }
  Object.assign(V.kit, { h, icon, time, line, eye, short, diff, S, D, linesFor, open, tell, say });
  readHash();
  /* on a phone an empty desktop looks broken, so start on the card */
  if (!EMBED && !location.hash && innerWidth <= 832) S.view = 'card';
  const go = () => (S.view === 'none' ? render() : open(S.view));
  addEventListener('hashchange', () => { readHash(); go(); });
  /* her line is measured in its own face, so wait for it once */
  document.fonts.load(V.joke.font.replace('*', 24)).then(go, go);
})();
