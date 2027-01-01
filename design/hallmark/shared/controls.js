/* The control strip, used by each version and by the comparison page.
   get() returns the current state, send(action, value) asks for a change. */
window.Controls = function (root, get, send) {
  const D = window.DATA, sync = [];
  /* on a phone the strip folds away so the design comes first */
  const drawer = root.closest('details'), small = matchMedia('(max-width: 52rem)');
  if (drawer) { const fold = () => { drawer.open = !small.matches; }; fold(); small.addEventListener('change', fold); }
  const el = (tag, cls, text) => { const n = document.createElement(tag); if (cls) n.className = cls; if (text) n.textContent = text; return n; };
  const chip = (label, on, run) => {
    const b = el('button', 'chip', label); b.type = 'button'; b.addEventListener('click', run);
    if (on) sync.push(() => b.setAttribute('aria-pressed', String(on(get()))));
    return b;
  };
  function group(name, ...nodes) { const f = el('fieldset', 'ctl'); f.append(el('legend', '', name)); f.append(...nodes); root.append(f); }
  const row = (...n) => { const r = el('div', 'ctl-row'); r.append(...n); return r; };
  const set = (name, action, options, read) => group(name, row(...options.map(([v, label]) => chip(label, (s) => read(s) === v, () => send(action, v)))));

  set('Surface', 'view', [['none', 'Desktop'], ['card', 'Hover card'], ['today', 'Today'], ['week', 'Week'], ['month', 'Month'], ['settings', 'Settings'], ['menu', 'Menu']], (s) => s.view);
  set('State', 'state', [['normal', 'Normal'], ['first', 'First launch'], ['nothing', 'Nothing yet'], ['emptyweek', 'Empty week'], ['long', 'Long app names'], ['broken', 'Broken']],
    (s) => (s.data === 'normal' && s.view === 'week' && s.week === 3 ? 'emptyweek' : s.data));
  const pick = el('select', 'pick'); pick.id = 'pick'; pick.setAttribute('aria-label', 'Her line');
  const opt = (v, t) => { const o = el('option', '', t); o.value = v; return o; };
  pick.append(opt('none', 'No joke right now'), opt(D.SPECIAL.short, 'Three words: I saw that.'), opt(D.SPECIAL.long, 'About 90 characters: Figma, 11 hours…'));
  for (const k in D.LINES) { const g = el('optgroup'); g.label = k[0].toUpperCase() + k.slice(1); D.LINES[k].forEach((l) => g.append(opt(l, l.replace('|', ' ')))); pick.append(g); }
  pick.addEventListener('change', () => send('line', pick.value));
  sync.push((s) => { pick.querySelectorAll('option').forEach((o) => (o.disabled = !s.sites && D.aboutSite(o.value))); pick.value = s.joke ? s.line : 'none'; });
  /* only side-eye/ sets "every": with a new joke at each opening, nothing arrives in between */
  const arrive = chip('New remark arrives', null, () => send('arrive'));
  sync.push((s) => { arrive.disabled = s.every === 'open'; arrive.title = arrive.disabled ? 'New joke is set to every time you open it' : ''; });
  group('Cece', pick, row(arrive, chip('Hush', (s) => s.hush, () => send('hush', !get().hush))));
  set('Track websites', 'sites', [[true, 'On'], [false, 'Off']], (s) => s.sites);
  set('Taskbar', 'bar', [['dark', 'Dark'], ['light', 'Light']], (s) => s.bar);
  set('Wallpaper', 'desk', [['dusk', 'Mid'], ['dark', 'Dark'], ['light', 'Light']], (s) => s.desk);
  set('Icon', 'icon', [['tray', 'By the clock'], ['hidden', 'Under the arrow']], (s) => (s.pinned ? 'tray' : 'hidden'));
  set('Eye sizes', 'sheet', [[true, 'Show'], [false, 'Hide']], (s) => s.sheet);
  set('Motion', 'motion', [['system', 'System'], ['reduced', 'Reduced']], (s) => s.motion);
  return () => sync.forEach((f) => f(get()));
};
