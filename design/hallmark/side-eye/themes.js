/* Four colors for version B. Runs before the shared core, so the first frame is already in the right color. */
(function () {
  const V = window.VERSION, NAMES = { night: 'Night', green: 'Green', orange: 'Orange', blue: 'Blue' }, ORDER = Object.keys(NAMES), KEY = 'side-eye-color';
  let now = 'night', sync = () => {};
  try { const s = localStorage.getItem(KEY); if (NAMES[s]) now = s; } catch (_) { /* a locked-down frame has no storage */ }
  const asked = new URLSearchParams(location.hash.slice(1)).get('color');
  if (NAMES[asked]) now = asked;
  const next = () => ORDER[(ORDER.indexOf(now) + 1) % ORDER.length];
  function set(name) {
    now = name; document.documentElement.dataset.theme = name;
    try { localStorage.setItem(KEY, name); } catch (_) { /* fine, it lasts until the page closes */ }
    document.querySelectorAll('.tint').forEach(label);
    document.querySelectorAll('.tints input').forEach((i) => { i.checked = i.value === name; });
    document.querySelectorAll('.tint-name').forEach((n) => { n.textContent = NAMES[name]; });
    sync();
  }
  const label = (b) => { b.setAttribute('aria-label', 'Color: ' + NAMES[now] + '. Change to ' + NAMES[next()]); b.title = NAMES[next()]; };
  const swatch = () => V.kit.h('span', { class: 'swatch' });

  /* beside her name on the card and in the panel */
  function button() { const b = V.kit.h('button', { type: 'button', class: 'tint', onclick: () => set(next()) }, swatch()); label(b); return b; }
  ['card', 'today', 'week', 'month', 'first', 'broken'].forEach((k) => {
    const draw = V[k];
    V[k] = (x) => { const out = draw(x); out[0].append(button()); return out; };
  });
  const draw = V.settings, h = (...a) => V.kit.h(...a);
  V.settings = (x) => {
    const row = h('div', { class: 'row', role: 'radiogroup', 'aria-label': 'Color' }, h('span', {}, 'Color'), h('span', { class: 'tint-name' }, NAMES[now]), h('span', { class: 'tints' }, ORDER.map((k) => [
      h('input', { type: 'radio', name: 'tint', id: 'tint-' + k, value: k, checked: k === now, onchange: () => set(k) }),
      h('label', { for: 'tint-' + k, 'data-theme': k, title: NAMES[k] }, swatch(), h('span', { class: 'visually-hidden' }, NAMES[k]))])));
    return draw(Object.assign({}, x, { rows: [row].concat(x.rows) }));
  };

  document.documentElement.dataset.theme = now;
  /* the mock desktop starts dark too; the core hands its state over before it draws */
  let state; Object.defineProperty(V.kit, 'S', { get: () => state, set(v) { v.desk = 'dark'; state = v; } });
  /* the same choice in the strip beside the prototype */
  addEventListener('DOMContentLoaded', () => {
    const box = document.getElementById('colors'); if (!box) return;
    const all = ORDER.map((k) => { const b = document.createElement('button'); b.type = 'button'; b.className = 'chip'; b.textContent = NAMES[k]; b.addEventListener('click', () => set(k)); box.append(b); return [k, b]; });
    sync = () => all.forEach(([k, b]) => b.setAttribute('aria-pressed', String(k === now)));
    sync();
  });
})();
