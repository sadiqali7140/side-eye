(function () {
  'use strict';
  const D = window.DATA, Eye = window.Eye;
  const $ = (id) => document.getElementById(id);
  const DAYS = ['Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday', 'Sunday'];
  const LEVELS = {
    behaved: ['Behaved', 'Dry, and safe for work.'],
    flirty: ['Flirty', 'Teasing, never explicit.'],
    feral: ['Feral', 'Dark and crude. No topic is off limits.']
  };
  const STEPS = {
    idle: { label: 'Stop when idle for', values: ['1 min', '2 min', '5 min', '10 min', '15 min'], at: 2 },
    video: { label: 'In video and calls, after', values: ['15 min', '30 min', '1 hour', '2 hours', '3 hours'], at: 2 },
    start: { label: 'A new day starts at', values: ['12 AM', '1 AM', '2 AM', '3 AM', '4 AM', '5 AM', '6 AM'], at: 4 }
  };

  const S = {
    view: 'none', data: 'normal', line: D.LINES.flirty[0], joke: true, unread: false,
    level: 'flirty', hush: false, bar: 'dark', desk: 'dusk', motion: 'system',
    week: 6, month: 0, day: null, pinned: true, overflow: false, sheet: false,
    sites: true, startup: false, answered: null, running: true, tried: false
  };

  /* ---------- small helpers ---------- */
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
  const time = (m) => (m >= 60 ? Math.floor(m / 60) + 'h ' + String(m % 60).padStart(2, '0') + 'm' : m + 'm');
  const sum = (a) => a.reduce((x, y) => x + (y || 0), 0);
  const still = () => S.motion === 'reduced' || matchMedia('(prefers-reduced-motion: reduce)').matches;
  const isPanel = (v) => ['today', 'week', 'month', 'settings'].includes(v);

  /* ---------- Cece's field: the one block every surface opens with ---------- */
  const ruler = document.createElement('canvas').getContext('2d');
  /* Biggest size at which the joke keeps to its line count and its longest word fits. */
  function fit(text, width, most, less) {
    const words = text.toUpperCase().split(' ');
    for (const [name, px, lines] of [['poster', 44, 2], ['3xl', 33, 2], ['2xl', 27.6, 3], ['xl', 23, 4], ['lg', 19.2, 9]]) {
      if (px > most) continue;
      ruler.font = '900 ' + px + 'px Anybody';
      let count = 1, run = '', ok = true;
      for (const w of words) {
        if (ruler.measureText(w).width > width) ok = false;
        const next = run ? run + ' ' + w : w;
        if (ruler.measureText(next).width > width) { count++; run = w; } else run = next;
      }
      if (ok && count <= lines - (px < 30 ? less || 0 : 0)) return name;
    }
    return 'md';
  }

  function field(o) {
    const [setup, punch] = (o.line || '').split('|');
    const width = o.width - 40;
    const eye = Eye.make(o.eye || 96, o.pose === 'you' && o.glance ? 'away' : o.pose);
    if (o.glance) requestAnimationFrame(() => requestAnimationFrame(() => Eye.look(eye, 'you', still() ? 0 : 520)));
    const words = o.line
      ? h('p', { class: 'line' },
        setup && h('span', { class: 'line-fact' }, setup + ' '),
        h('span', { class: 'line-joke is-' + fit(punch, width, o.most || 44, o.less) }, punch))
      : h('p', { class: 'line' },
        h('span', { class: 'line-joke is-' + fit(o.figure, width, 44) }, o.figure),
        h('span', { class: 'line-under' }, o.under));
    return h('section', { class: 'field' + (o.tone ? ' field--' + o.tone : '') + (o.eye < 90 ? ' field--tight' : ''), 'aria-label': o.line ? 'Cece says' : o.under },
      h('div', { class: 'field-head' }, h('span', { class: 'name' }, 'Cece'), eye), words);
  }

  /* what she is doing right now, for a surface with this line and this total */
  function mood(line, figure, under, extra) {
    if (S.data === 'broken') return Object.assign({ line: D.SPECIAL.broken, pose: 'dead', tone: 'ink' }, extra);
    if (S.hush) return Object.assign({ figure, under, pose: 'hush', tone: 'hush' }, extra);
    if (line) return Object.assign({ line, pose: 'you' }, extra);
    return Object.assign({ figure, under, pose: 'away' }, extra);
  }
  const todayData = () => (S.data === 'long' ? D.LONG : S.sites ? D.TODAY : D.TODAY_APPS_ONLY);
  /* with websites off she never names one, at any level */
  const linesFor = (level) => D.LINES[level].filter((l) => S.sites || !D.aboutSite(l));
  function setSites(on) {
    S.sites = on;
    if (!linesFor(S.level).includes(S.line) && D.aboutSite(S.line)) S.line = linesFor(S.level)[0];
  }

  function todayMood(extra) {
    if (S.data === 'nothing') return mood(D.SPECIAL.nothing, 'Nothing yet', 'Recording starts with the next app you use', extra);
    return mood(S.joke ? S.line : null, time(todayData().total), 'Today so far', extra);
  }

  /* ---------- hover card ---------- */
  function card(glance) {
    const m = todayMood({ width: 300, eye: 112, glance });
    const kids = [field(m)];
    if (S.data === 'broken') kids.push(h('p', { class: 'note card-body' }, 'Click the eye to see what to do.'));
    else if (S.data === 'nothing') kids.push(h('p', { class: 'note card-body' }, S.hush ? 'No apps to show yet.' : 'An app shows up here after two seconds of use.'));
    else {
      const t = todayData();
      kids.push(h('div', { class: 'card-body' },
        m.line && h('p', { class: 'total' }, h('b', {}, time(t.total)), h('span', {}, 'Today')),
        h('ul', { class: 'plain-rows', 'aria-label': 'Top three apps' }, t.apps.slice(0, 3).map(plainRow))));
    }
    return h('div', { class: 'card', id: 'card', role: 'tooltip' }, kids);
  }
  const plainRow = (a) => h('li', {}, h('span', { class: 'app', title: a[0] }, a[0]), h('span', { class: 'time' }, time(a[1])));

  /* ---------- panel ---------- */
  function panel(glance) {
    const first = S.data === 'first';
    const names = ['today', 'week', 'month', 'settings'];
    const tabs = !first && h('div', { class: 'tabs', role: 'tablist', 'aria-label': 'Side-eye' }, names.map((n) =>
      h('button', {
        type: 'button', role: 'tab', id: 'tab-' + n, class: 'tab', 'aria-controls': 'view', 'aria-selected': String(S.view === n), tabindex: S.view === n ? '0' : '-1',
        onclick: () => open(n, 'tab'),
        onkeydown: (e) => {
          const i = names.indexOf(n), j = { ArrowRight: i + 1, ArrowLeft: i - 1, Home: 0, End: 3 }[e.key];
          if (j == null) return;
          e.preventDefault(); open(names[(j + 4) % 4], 'tab');
        }
      }, n[0].toUpperCase() + n.slice(1))));
    const body = first ? firstRun(glance) : S.view === 'settings' ? settings() : S.data === 'broken' ? broken(glance)
      : S.view === 'today' ? today(glance) : S.view === 'week' ? week(glance) : month(glance);
    return h('div', { class: 'panel', id: 'panel', role: 'dialog', 'aria-label': first ? 'Welcome to Side-eye' : 'Side-eye' }, tabs,
      h('div', { class: 'view', id: 'view', role: first ? null : 'tabpanel', 'aria-labelledby': first ? null : 'tab-' + S.view, tabindex: '-1' }, body));
  }

  const diff = (now, was) => {
    const d = now - was;
    return d === 0 ? 'same' : time(Math.abs(d)) + (d > 0 ? ' more' : ' less');
  };

  function today(glance) {
    const full = S.data === 'long';
    const m = todayMood({ width: 340, eye: full ? 72 : 84, glance, most: 33, less: 1 });
    if (S.data === 'nothing') return [field(m), h('div', { class: 'body' },
      h('p', { class: 'note' }, 'An app shows up here after two seconds of use.' + (S.sites ? ' Private browsing counts as the browser only.' : '')))];
    const t = todayData(), top = Math.max(...t.apps.map((a) => Math.max(a[1], a[2])));
    return [field(m), h('div', { class: 'body' },
      m.line ? h('p', { class: 'total' }, h('b', {}, time(t.total)), h('span', {}, diff(t.total, t.before) + ' than last Monday'))
        : h('p', { class: 'compare' }, diff(t.total, t.before) + ' than last Monday'),
      h('ul', { class: 'bars' + (full ? ' bars--full' : '') }, t.apps.map((a, i) => h('li', { style: { '--i': i } },
        h('div', { class: 'bar-text' }, h('span', { class: 'app', title: a[0] }, a[0]), h('span', { class: 'delta' }, a[2] ? diff(a[1], a[2]) : 'none last Monday'), h('span', { class: 'time' }, time(a[1]))),
        pair(a[1] / top, a[2] / top))),
      h('li', { class: 'bars-rest' }, h('div', { class: 'bar-text' }, h('span', { class: 'app' }, 'Everything else'), h('span', { class: 'time' }, time(t.rest))))),
      h('ul', { class: 'key', 'aria-label': 'Bar colors' },
        h('li', {}, h('i', { class: 'ink-1' }), 'Today'), h('li', {}, h('i', { class: 'ink-2' }), 'Last Monday'), h('li', {}, h('i', { class: 'ink-mix' }), 'Both')))];
  }
  /* her copy (orange) under your day (teal); where they cross the ink goes moss */
  function pair(now, was) {
    const pc = (x) => (x * 100).toFixed(2) + '%';
    return h('div', { class: 'pair', 'aria-hidden': 'true' },
      h('i', { class: 'ink-2', style: { '--w': pc(was) } }), h('i', { class: 'ink-1 pass', style: { '--w': pc(now) } }), h('i', { class: 'ink-mix pass', style: { '--w': pc(Math.min(now, was)) } }));
  }

  /* total and range on the left, arrows on the right; a day being read borrows the same two lines */
  function pager(kind, item, i, count, total) {
    const go = (d) => () => { S[kind] = i + d; S.day = null; render('page'); const b = document.querySelector('[data-go="' + d + '"]'); (b && !b.disabled ? b : document.querySelector('[data-go]:not(:disabled)')).focus(); };
    const arrow = (d) => h('button', { type: 'button', class: 'square', 'data-go': d, disabled: i + d < 0 || i + d >= count, 'aria-label': (d < 0 ? 'Previous ' : 'Next ') + kind, onclick: go(d) }, chevron(d));
    return h('div', { class: 'pager' }, h('div', { class: 'pager-text', 'aria-live': 'polite' }, total != null && h('b', { class: 'big' }, time(total)), h('h2', { class: 'range' }, item.label)), arrow(-1), arrow(1));
  }
  function chevron(d) {
    const t = document.createElement('template');
    t.innerHTML = '<svg width="12" height="12" viewBox="0 0 12 12" aria-hidden="true"><path d="' + (d < 0 ? 'M8 1.5 L3.5 6 L8 10.5' : 'M4 1.5 L8.5 6 L4 10.5') + '" fill="none" stroke="currentColor" stroke-width="2"/></svg>';
    return t.content.firstChild;
  }

  const facts = (o, busiest) => h('dl', { class: 'facts' },
    h('div', {}, h('dt', {}, 'Busiest day'), h('dd', {}, busiest)),
    h('div', {}, h('dt', {}, 'Most visited'), h('dd', {}, o.visited[0] + ', ' + o.visited[1])),
    h('div', {}, h('dt', {}, 'Longest stretch'), h('dd', {}, o.stretch[0] + ', ' + time(o.stretch[1]))));

  function week(glance) {
    const wk = S.data === 'nothing' ? { label: '18 to 24 January', days: [0, null, null, null, null, null, null], empty: true, fresh: true } : D.WEEKS[S.week];
    const total = sum(wk.days), max = Math.max(60, ...wk.days.map((d) => d || 0)), busy = wk.days.filter((d) => d).length ? wk.days.indexOf(max) : -1, marked = wk.days.filter((d) => d).length > 1 ? busy : -1;
    const under = wk.running ? 'This week so far' : 'All week';
    const m = wk.empty ? mood(wk.fresh ? D.SPECIAL.nothing : D.SPECIAL.emptyWeek, '0h 00m', wk.fresh ? 'This week so far' : 'Nothing recorded', { width: 340, eye: 72, glance, most: 27.6 })
      : mood(S.joke ? wk.line : null, time(total), under, { width: 340, eye: 72, glance, most: 27.6 });
    return [field(m), h('div', { class: 'body' },
      pager('week', wk, S.data === 'nothing' ? 0 : S.week, S.data === 'nothing' ? 1 : D.WEEKS.length, m.line && !wk.empty ? total : null),
      h('ol', { class: 'week', 'aria-label': 'Time per day' }, wk.days.map((d, i) => h('li', { class: i === marked ? 'is-busy' : '', 'aria-label': DAYS[i] + ', ' + (d == null ? 'not recorded' : time(d)) + (i === marked ? ', busiest day' : '') },
        h('span', { class: 'col' }, h('span', { class: 'col-value', style: { '--y': d ? (d / max * 100).toFixed(1) + '%' : '0%' } }, d == null ? '' : d ? time(d) : '0'), h('i', { class: 'col-bar pass-up', style: { '--h': d ? (d / max * 100).toFixed(1) + '%' : '0%' } })),
        h('span', { class: 'col-day' }, DAYS[i].slice(0, 3))))),
      wk.empty ? h('p', { class: 'note' }, wk.fresh ? 'Days fill in as you use the PC.' : 'No apps, no visits. The PC was off or nobody touched it.')
        : [h('ul', { class: 'plain-rows', 'aria-label': 'Top three apps' }, (!S.sites && wk.appsOnly || wk.apps).map(plainRow)), facts(wk, DAYS[busy])])];
  }

  function month(glance) {
    const none = S.data === 'nothing';
    const mo = none ? Object.assign({}, D.MONTHS[1], { days: Array(18).fill(0), empty: true }) : D.MONTHS[S.month];
    const total = sum(mo.days), max = Math.max(60, ...mo.days), busy = mo.days.indexOf(max);
    const dayName = (i) => DAYS[(mo.first + i) % 7];
    const m = none ? mood(D.SPECIAL.nothing, '0h 00m', 'This month so far', { width: 340, eye: 72, glance, most: 23 })
      : mood(S.joke ? mo.line : null, time(total), mo.running ? 'This month so far' : 'All month', { width: 340, eye: 72, glance, most: 23 });
    const shown = m.line && !none, head = pager('month', mo, none ? 0 : S.month, none ? 1 : D.MONTHS.length, shown ? total : null);
    const read = (i) => (dayName(i) + ' ' + (i + 1) + ', ' + (mo.days[i] == null ? 'not yet' : mo.days[i] ? time(mo.days[i]) : 'nothing'));
    const show = (i) => {
      const big = head.querySelector('.big'), range = head.querySelector('.range'), name = i == null ? mo.label : dayName(i) + ' ' + (i + 1) + ' ' + mo.name;
      if (big) big.textContent = time(i == null ? total : mo.days[i] || 0);
      range.textContent = i == null ? mo.label : big && mo.days[i] != null ? name : read(i);
    };
    const cells = [];
    for (let b = 0; b < mo.first; b++) cells.push(h('span', { class: 'gap', 'aria-hidden': 'true' }));
    for (let i = 0; i < mo.count; i++) {
      const v = mo.days[i];
      cells.push(h('button', {
        type: 'button', class: 'day' + (i === busy ? ' is-busy' : '') + (v == null ? ' is-later' : ''), tabindex: i === 0 ? '0' : '-1', 'data-day': i,
        'aria-label': read(i) + (i === busy ? ', busiest day' : ''),
        onpointerenter: () => show(i), onpointerleave: () => show(null),
        onfocus: () => show(i), onblur: () => show(null),
        onkeydown: (e) => {
          const step = { ArrowRight: 1, ArrowLeft: -1, ArrowDown: 7, ArrowUp: -7 }[e.key];
          if (!step) return;
          e.preventDefault();
          const to = document.querySelector('[data-day="' + (i + step) + '"]');
          if (to) { e.currentTarget.tabIndex = -1; to.tabIndex = 0; to.focus(); }
        }
      }, h('span', {}, String(i + 1)), h('i', { class: 'pass-up', style: { '--h': v ? Math.max(4, v / max * 100).toFixed(1) + '%' : '0%' } })));
    }
    return [field(m), h('div', { class: 'body' }, head,
      h('div', { class: 'cal-head', 'aria-hidden': 'true' }, DAYS.map((d) => h('span', {}, d.slice(0, 3)))),
      h('div', { class: 'cal', role: 'group', 'aria-label': 'Days of ' + mo.label }, cells),
      none ? h('p', { class: 'note' }, 'Days fill in as you use the PC.')
        : [h('ul', { class: 'plain-rows', 'aria-label': 'Top three apps' }, mo.apps.map(plainRow)), facts(mo, dayName(busy).slice(0, 3) + ' ' + (busy + 1))])];
  }

  function broken(glance) {
    return [field(mood(null, '', '', { width: 340, eye: 96, most: 33 })), h('div', { class: 'body' },
      h('p', { class: 'note', role: 'status' }, S.tried ? 'Still can’t read them. Restart the PC, then try again.' : 'The file with your times is locked or damaged. Close any backup or cleanup app, then try again.'),
      h('button', { type: 'button', class: 'btn btn--primary', id: 'retry', onclick: () => { S.tried = true; render('page'); $('retry').focus(); } }, 'Try again'))];
  }

  /* ---------- settings ---------- */
  function settings() {
    /* her current line, so a new level shows itself at once; never a joke she would not make right now */
    const size = { width: 340, eye: 60, most: 19.2 };
    const m = S.hush && S.data !== 'broken' ? Object.assign({ figure: 'Hush', under: 'No jokes. Names and times stay.', pose: 'hush', tone: 'hush' }, size) : todayMood(size);
    return [field(m), h('div', { class: 'body body--settings' },
      h('fieldset', { class: 'levels' }, h('legend', {}, h('span', {}, 'Joke level'), h('span', { class: 'level-note' }, LEVELS[S.level][1])), h('div', { class: 'seg' }, Object.keys(LEVELS).map((k) => [
        h('input', { type: 'radio', name: 'level', id: 'level-' + k, value: k, checked: S.level === k, onchange: () => { S.level = k; S.line = linesFor(k)[0]; S.joke = true; render('page'); $('level-' + k).focus(); } }),
        h('label', { for: 'level-' + k }, LEVELS[k][0])]))),
      toggle('hush', 'Hush', S.hush, (v) => { S.hush = v; }),
      toggle('sites', 'Track websites', S.sites, setSites, !S.sites && 'Browsers count as one app. Online video stops at the idle limit.'),
      Object.keys(STEPS).map(stepper),
      toggle('startup', 'Start with Windows', S.startup, (v) => { S.startup = v; }),
      h('footer', { class: 'credits' }, h('p', {}, 'Side-eye 1.0, made by Sadiq Ali'), h('p', {}, 'Set in Anybody and Archivo. Nothing leaves this PC.')))];
  }
  function toggle(id, label, on, set, help) {
    return h('div', { class: 'row' + (help ? ' row--help' : '') }, h('span', { id: id + '-l' }, label),
      h('button', { type: 'button', role: 'switch', class: 'switch', id: 'set-' + id, 'aria-checked': String(on), 'aria-labelledby': id + '-l', 'aria-describedby': help ? id + '-h' : null, onclick: () => { set(!on); render('page'); $('set-' + id).focus(); } },
        h('span', { class: 'switch-word' }, on ? 'On' : 'Off'), h('i', {})),
      help && h('p', { class: 'row-help', id: id + '-h' }, help));
  }
  function stepper(k) {
    const s = STEPS[k];
    const move = (d) => () => { s.at += d; render('page'); const b = $(k + d); (b.disabled ? $(k + -d) : b).focus(); };
    const b = (d, word, sign) => h('button', { type: 'button', class: 'square', id: k + d, disabled: s.at + d < 0 || s.at + d >= s.values.length, 'aria-label': s.label + ', ' + word, onclick: move(d) }, sign);
    return h('div', { class: 'row', role: 'group', 'aria-label': s.label }, h('span', {}, s.label),
      h('span', { class: 'stepper' }, b(-1, 'less', '−'), h('output', { 'aria-live': 'polite' }, s.values[s.at]), b(1, 'more', '+')));
  }

  /* ---------- first launch ---------- */
  function firstRun(glance) {
    const pick = (v) => h('button', { type: 'button', class: 'btn', 'aria-pressed': String(S.answered === v), id: 'start-' + v, onclick: () => { S.answered = v; S.startup = v === 'yes'; render('page'); $('start-' + v).focus(); } }, v === 'yes' ? 'Yes, start me' : 'No');
    return [field({ line: D.SPECIAL.first, pose: 'you', width: 340, eye: 96, glance, most: 33 }), h('div', { class: 'body' },
      h('div', { class: 'ask' }, h('h2', { class: 'ask-head' }, 'Start with Windows?'), h('div', { class: 'pairbtn' }, pick('yes'), pick('no'))),
      h('div', { class: 'ask' }, h('h2', { class: 'ask-head' }, 'Keep me by the clock'),
        h('div', { class: 'howto', role: 'img', 'aria-label': 'The eye is dragged from the box above the arrow onto the taskbar, next to the clock' },
          h('span', { class: 'howto-box' }, Eye.make(24, 'away')), h('span', { class: 'howto-path' }), h('span', { class: 'howto-land' }, Eye.make(24, 'you')),
          h('span', { class: 'howto-bar' }, chevronUp(), h('span', { class: 'howto-clock' }, '5:48 PM'))),
        h('p', { class: 'note' }, 'Windows may hide me under the arrow. Open it and drag me down next to the clock.')),
      h('button', { type: 'button', class: 'btn btn--primary btn--wide', onclick: () => { S.data = 'nothing'; close(true); syncControls(); } }, 'Got it'))];
  }
  const chevronUp = () => { const c = $('arrow').firstElementChild.cloneNode(true); return h('span', { class: 'howto-arrow' }, c); };

  /* ---------- right-click menu ---------- */
  function menu() {
    const keys = (e) => {
      const items = [...document.querySelectorAll('.menu button')], i = items.indexOf(document.activeElement);
      const j = { ArrowDown: i + 1, ArrowUp: i - 1, Home: 0, End: items.length - 1 }[e.key];
      if (e.key === 'Tab') { e.preventDefault(); close(true); return; }
      if (j == null) return;
      e.preventDefault(); items[(j + items.length) % items.length].focus();
    };
    const glare = (v) => () => { const t = trayEye(); if (t && !S.hush && S.data !== 'broken') Eye.look(t, v, still() ? 0 : 300); };
    return h('div', { class: 'menu', id: 'menu', role: 'menu', 'aria-label': 'Side-eye', onkeydown: keys },
      h('button', { type: 'button', role: 'menuitemcheckbox', 'aria-checked': String(S.hush), tabindex: '-1', onclick: () => { S.hush = !S.hush; close(true); } }, 'Hush', h('span', { class: 'menu-state' }, S.hush ? 'On' : 'Off')),
      h('button', { type: 'button', role: 'menuitem', tabindex: '-1', onclick: () => open('settings') }, 'Settings'),
      h('button', { type: 'button', role: 'menuitem', tabindex: '-1', onpointerenter: glare('you'), onpointerleave: glare('away'), onfocus: glare('you'), onblur: glare('away'), onclick: () => { S.running = false; close(); say('Side-eye has quit.'); } }, 'Quit'));
  }

  /* ---------- the tray ---------- */
  const trayEye = () => document.querySelector('.tray-eye .eye');
  let hoverT;
  function trayPose() {
    if (S.data === 'broken') return 'dead';
    if (S.hush) return 'hush';
    return S.unread || (S.view !== 'none' && S.view !== 'menu' && hasLine()) ? 'you' : 'away';
  }
  const hasLine = () => S.data !== 'normal' && S.data !== 'long' ? true : S.joke;

  /* one button for the whole session: rebuilding it would drop focus and hover */
  let trayBtn;
  function makeTray() {
    return h('button', {
      type: 'button', class: 'tray-btn tray-eye', 'aria-haspopup': 'dialog',
      onpointerenter: () => { clearTimeout(hoverT); if (S.view === 'none') hoverT = setTimeout(() => S.view === 'none' && open('card'), 120); },
      onpointerleave: () => { clearTimeout(hoverT); if (S.view === 'card') hoverT = setTimeout(() => S.view === 'card' && close(), 160); },
      onfocus: () => { if (S.view === 'none' && !hold && trayBtn.matches(':focus-visible')) open('card'); },
      onblur: () => { if (S.view === 'card' && !trayBtn.matches(':hover')) close(); },
      onclick: () => { clearTimeout(hoverT); if (dragged) { dragged = false; return; } isPanel(S.view) ? close(true) : open('today'); },
      oncontextmenu: (e) => { e.preventDefault(); clearTimeout(hoverT); open('menu'); },
      onkeydown: (e) => { if (e.key === 'ContextMenu' || (e.shiftKey && e.key === 'F10')) { e.preventDefault(); open('menu'); } },
      onpointerdown: drag
    }, Eye.make(16, trayPose()));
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
    const svg = trayBtn.firstChild, to = trayPose();
    if (svg.dataset.pose !== to) Eye.look(svg, to, still() || to === 'dead' || svg.dataset.pose === 'dead' ? 0 : 520);
  }
  let hold = false, dragged = false;

  /* dragging the eye out from under the arrow, the way Windows does it */
  function drag(e) {
    if (S.pinned || e.button !== 0) return;
    const x0 = e.clientX, y0 = e.clientY, btn = e.currentTarget;
    const move = (m) => {
      if (Math.hypot(m.clientX - x0, m.clientY - y0) > 4) { dragged = true; clearTimeout(hoverT); if (S.view === 'card') { S.view = 'none'; $('flyouts').replaceChildren(); } }
      btn.style.transform = 'translate(' + (m.clientX - x0) + 'px,' + (m.clientY - y0) + 'px)';
    };
    const up = (m) => {
      removeEventListener('pointermove', move); removeEventListener('pointerup', up);
      btn.style.transform = '';
      const bar = $('taskbar').getBoundingClientRect();
      if (dragged && m.clientY >= bar.top) { S.pinned = true; S.overflow = false; render(); syncControls(); say('The eye is on the taskbar.'); }
      setTimeout(() => (dragged = false), 0);
    };
    addEventListener('pointermove', move); addEventListener('pointerup', up);
  }

  /* ---------- open, close, render ---------- */
  function open(view, how) {
    clearTimeout(hoverT);
    if (!S.running) S.running = true;
    const was = S.view;
    S.view = view;
    if (view !== 'menu') S.unread = false;
    if (S.overflow && S.pinned) S.overflow = false;
    render(how === 'tab' ? 'page' : was === view ? 'page' : 'open');
    if (how === 'tab') $('tab-' + view).focus();
    else if (isPanel(view)) { const f = document.querySelector('.panel [aria-selected="true"], .panel .btn'); if (f) f.focus({ preventScroll: true }); }
    else if (view === 'menu') document.querySelector('.menu button').focus({ preventScroll: true });
    syncControls();
  }
  function close(refocus) {
    S.view = 'none';
    render();
    if (refocus) { const b = document.querySelector('.tray-eye') || $('arrow'); hold = true; b.focus({ preventScroll: true }); hold = false; }
    syncControls();
  }
  function render(how) {
    const box = $('flyouts');
    $('desk').dataset.desk = S.desk;
    document.documentElement.classList.toggle('is-still', S.motion === 'reduced');
    renderTray();
    const glance = how === 'open' && !still();
    const scroll = $('view') && how === 'page' ? $('view').scrollTop : 0;
    const node = S.view === 'card' ? card(glance) : S.view === 'menu' ? menu() : isPanel(S.view) ? panel(glance) : null;
    if (node && how === 'open') node.classList.add('is-arriving');
    box.replaceChildren(...(node ? [node] : []));
    if (node && S.view === 'settings') $('view').scrollTop = scroll;
    if (node && (S.view === 'card' || S.view === 'menu')) {
      const b = document.querySelector('.tray-eye'), d = $('desk').getBoundingClientRect();
      if (b) { const r = b.getBoundingClientRect(), mid = r.left + r.width / 2 - d.left; node.style.setProperty('--right', Math.max(12, Math.min(d.width - node.offsetWidth - 12, d.width - mid - node.offsetWidth / 2)) + 'px'); }
    }
    renderSheet();
    writeHash();
  }
  const say = (t) => ($('say').textContent = t);

  addEventListener('keydown', (e) => {
    if (e.key !== 'Escape') return;
    if (S.view !== 'none') { e.preventDefault(); close(S.view !== 'card'); } else if (S.overflow) { S.overflow = false; render(); }
  });
  document.addEventListener('pointerdown', (e) => {
    if (S.view === 'none' || S.view === 'card') return;
    if (!e.target.closest('.panel, .menu, .tray-eye, .strip')) close();
  });
  $('arrow').addEventListener('click', () => { S.overflow = !S.overflow; S.view = 'none'; render(); syncControls(); });

  /* ---------- the eye at real sizes ---------- */
  function renderSheet() {
    const box = $('sheet');
    box.hidden = !S.sheet;
    if (!S.sheet || box.childElementCount) return;
    const poses = [['away', 'Looking away'], ['you', 'Looking at you'], ['hush', 'Hush'], ['dead', 'Broken']];
    ['dark', 'light'].forEach((bar) => box.append(h('table', { class: 'sizes', 'data-bar': bar },
      h('caption', {}, bar === 'dark' ? 'Dark taskbar' : 'Light taskbar'),
      h('thead', {}, h('tr', {}, h('td'), [16, 20, 24, 32].map((s) => h('th', { scope: 'col' }, s + ' px')))),
      h('tbody', {}, poses.map(([p, name]) => h('tr', {}, h('th', { scope: 'row' }, name), [16, 20, 24, 32].map((s) => h('td', {}, Eye.make(s, p)))))))));
  }

  /* ---------- control strip ---------- */
  const strip = [];
  function group(name, options, get, set) {
    const set1 = h('fieldset', { class: 'ctl' }, h('legend', {}, name), h('div', { class: 'ctl-row' }, options.map(([v, label]) => {
      const b = h('button', { type: 'button', class: 'chip', onclick: () => { set(v); syncControls(); } }, label);
      strip.push(() => b.setAttribute('aria-pressed', String(get() === v)));
      return b;
    })));
    $('controls').append(set1);
  }
  const reopen = () => render(S.view === 'none' ? undefined : 'open');
  group('Surface', [['none', 'Desktop'], ['card', 'Hover card'], ['today', 'Today'], ['week', 'Week'], ['month', 'Month'], ['settings', 'Settings'], ['menu', 'Menu']],
    () => S.view, (v) => { if (S.data === 'first') S.data = 'normal'; if (!S.pinned && !S.overflow && (v === 'card' || v === 'menu')) S.overflow = true; v === 'none' ? close() : open(v); });
  group('State', [['normal', 'Normal'], ['first', 'First launch'], ['nothing', 'Nothing yet'], ['emptyweek', 'Empty week'], ['long', 'Long app names'], ['broken', 'Broken']],
    () => (S.data === 'normal' && S.view === 'week' && S.week === 3 ? 'emptyweek' : S.data), (v) => {
      S.tried = false; S.running = true;
      S.data = v === 'emptyweek' ? 'normal' : v;
      if (v === 'emptyweek') { S.week = 3; open('week'); } else {
        if (S.week === 3) S.week = 6;
        if (v === 'first') { S.pinned = false; S.overflow = false; S.answered = null; open('today'); } else { S.pinned = true; open(S.view === 'none' || S.view === 'menu' ? 'today' : S.view); }
      }
    });

  const ctl = h('fieldset', { class: 'ctl' }, h('legend', {}, 'Cece'));
  const pick = h('select', { id: 'pick', 'aria-label': 'Her line', class: 'pick', onchange: () => {
    const v = pick.value; S.joke = v !== 'none'; if (S.joke) S.line = v;
    for (const k in D.LINES) if (D.LINES[k].includes(v)) S.level = k;
    if (v === D.SPECIAL.long) S.level = 'feral';
    S.data = S.data === 'long' ? 'long' : 'normal'; S.hush = false; open(S.view === 'none' || S.view === 'menu' ? 'card' : S.view === 'card' ? 'card' : 'today');
    pick.focus();
  } });
  pick.append(h('option', { value: 'none' }, 'No joke right now'), h('option', { value: D.SPECIAL.short }, 'Three words: I saw that.'), h('option', { value: D.SPECIAL.long }, 'About 90 characters: Figma, 11 hours…'));
  for (const k in D.LINES) pick.append(h('optgroup', { label: LEVELS[k][0] }, D.LINES[k].map((l) => h('option', { value: l }, l.replace('|', ' ')))));
  const arrive = h('button', { type: 'button', class: 'chip', onclick: () => {
    const pool = linesFor(S.level), next = pool[(pool.indexOf(S.line) + 1) % pool.length];
    Object.assign(S, { line: next, joke: true, hush: false, data: 'normal', running: true, view: 'none', unread: false });
    if (!S.pinned) S.pinned = true;
    render(); syncControls();
    setTimeout(() => { S.unread = true; render(); say('Cece has something to say.'); }, 350);
  } }, 'New remark arrives');
  const hush = h('button', { type: 'button', class: 'chip', onclick: () => { S.hush = !S.hush; reopen(); syncControls(); } }, 'Hush');
  strip.push(() => hush.setAttribute('aria-pressed', String(S.hush)), () => { pick.querySelectorAll('option').forEach((o) => (o.disabled = !S.sites && D.aboutSite(o.value))); pick.value = S.joke ? S.line : 'none'; });
  ctl.append(pick, h('div', { class: 'ctl-row' }, arrive, hush));
  $('controls').append(ctl);

  group('Track websites', [[true, 'On'], [false, 'Off']], () => S.sites, (v) => { setSites(v); render('page'); });
  group('Taskbar', [['dark', 'Dark'], ['light', 'Light']], () => S.bar, (v) => { S.bar = v; render('page'); });
  group('Wallpaper', [['dusk', 'Mid'], ['dark', 'Dark'], ['light', 'Light']], () => S.desk, (v) => { S.desk = v; render('page'); });
  group('Icon', [['tray', 'By the clock'], ['hidden', 'Under the arrow']], () => (S.pinned ? 'tray' : 'hidden'), (v) => { S.pinned = v === 'tray'; S.overflow = !S.pinned; S.view = 'none'; S.running = true; render(); });
  group('Eye sizes', [[true, 'Show'], [false, 'Hide']], () => S.sheet, (v) => { S.sheet = v; S.view = 'none'; render(); });
  group('Motion', [['system', 'System'], ['reduced', 'Reduced']], () => S.motion, (v) => { S.motion = v; render('page'); });
  function syncControls() { strip.forEach((f) => f()); }

  /* ---------- state in the address, so any screen can be linked ---------- */
  function writeHash() {
    const o = { view: S.view, data: S.data, level: S.level, bar: S.bar, desk: S.desk, week: S.week, month: S.month };
    if (S.hush) o.hush = 1; if (!S.sites) o.sites = 0; if (!S.joke) o.joke = 0; if (S.sheet) o.sheet = 1; if (S.motion === 'reduced') o.motion = 'reduced'; if (!S.pinned) o.pinned = 0;
    if (S.line === D.SPECIAL.long) o.line = 'long'; if (S.line === D.SPECIAL.short) o.line = 'short';
    try { history.replaceState(null, '', '#' + new URLSearchParams(o)); } catch (_) { /* some file viewers refuse */ }
  }
  function readHash() {
    const q = new URLSearchParams(location.hash.slice(1)), has = (k, list) => list.includes(q.get(k)) && (S[k] = q.get(k));
    has('view', ['none', 'card', 'today', 'week', 'month', 'settings', 'menu']);
    has('data', ['normal', 'first', 'nothing', 'long', 'broken']);
    has('bar', ['dark', 'light']); has('desk', ['dusk', 'dark', 'light']); has('motion', ['system', 'reduced']);
    S.sites = q.get('sites') !== '0';
    if (has('level', Object.keys(LEVELS))) S.line = linesFor(S.level)[0];
    if (q.get('week') in D.WEEKS) S.week = +q.get('week');
    if (q.get('month') in D.MONTHS) S.month = +q.get('month');
    S.hush = q.get('hush') === '1'; S.joke = q.get('joke') !== '0'; S.sheet = q.get('sheet') === '1'; S.pinned = q.get('pinned') !== '0';
    if (['long', 'short'].includes(q.get('line'))) S.line = D.SPECIAL[q.get('line')];
  }

  readHash();
  const go = () => { S.view === 'none' ? render() : open(S.view); syncControls(); };
  addEventListener('hashchange', () => { readHash(); go(); });
  /* the joke is measured in Anybody, so wait for it once */
  document.fonts.load('900 24px Anybody').then(go, go);
})();
