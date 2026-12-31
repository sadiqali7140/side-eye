/* Moves a face: six expressions, a blink, a glance and an eyebrow. Short bursts, still in between. */
window.Avatar = (function () {
  const NS = 'http://www.w3.org/2000/svg', LIVE = new Set();
  const REST = { gx: 0, gy: 0, lid: 0, bl: 0, br: 0, curve: 0, skew: 0, gape: 0 };
  const LOOKS = {
    bored: { gx: 0.9, gy: 0.1, lid: 0.5, bl: 0, br: 0, curve: -0.1 },
    smirk: { gx: 0.55, lid: 0.44, br: 0.9, curve: 0.35, skew: 1 },
    flat: { gx: 0, lid: 0.6, bl: -0.5, br: -0.5, curve: -0.6 },
    pleased: { gx: 0, lid: 0.34, bl: 0.3, br: 0.3, curve: 1 },
    asleep: { gx: 0, gy: 0.4, lid: 1, curve: 0.15 },
    alarmed: { gx: 0, lid: 0, bl: 1, br: 1, gape: 1 }
  };
  let n = 0, timer = 0, reduced = () => matchMedia('(prefers-reduced-motion: reduce)').matches;
  const el = (tag, a, parent) => { const e = document.createElementNS(NS, tag); for (const k in a) e.setAttribute(k, a[k]); if (parent) parent.appendChild(e); return e; };
  const pose = (look) => Object.assign({}, REST, LOOKS[look]);

  function tween(s, to, ms, then) {
    cancelAnimationFrame(s._raf); clearTimeout(s._t);
    const from = Object.assign({}, s._p), end = Object.assign({}, s._p, to);
    if (reduced() || !ms) { s._p = end; s._draw(end); if (then) then(); return; }
    const t0 = performance.now();
    (function frame(now) {
      const t = Math.min(1, Math.max(0, (now - t0) / ms)), k = 1 - Math.pow(1 - t, 3), p = {};
      for (const key in REST) p[key] = from[key] + (end[key] - from[key]) * k;
      s._p = p; s._draw(p);
      if (t < 1) s._raf = requestAnimationFrame(frame); else if (then) then();
    })(t0);
  }
  function make(face, size, look, live) {
    const s = el('svg', { viewBox: '0 0 100 100', width: size, height: size, class: 'avatar avatar--' + face, 'aria-hidden': 'true', focusable: 'false' });
    s._draw = window.FACES[face].build(el, s, 'av' + (++n) + '-'); s._look = look; s._p = pose(look); s._draw(s._p);
    if (live) wake(s);
    return s;
  }
  function set(s, look, ms) { s._look = look; tween(s, pose(look), ms == null ? 240 : ms); }
  const fixed = (s) => s._look === 'asleep' || s._look === 'alarmed';
  function blink(s) {
    if (fixed(s) || reduced()) return;
    const back = pose(s._look);
    tween(s, { lid: 1 }, 70, () => { s._t = setTimeout(() => tween(s, back, 130), 40); });
  }
  function react(s, how) {
    const r = pose(s._look);
    if (fixed(s)) { if (how === 'press' && s._look === 'asleep') tween(s, { br: 0.8 }, 60); else tween(s, r, 160); return; }
    if (how === 'hover') tween(s, { br: Math.min(1.2, r.br + 1), lid: r.lid * 0.75, gx: r.gx * 0.3 }, 130);
    else if (how === 'press') tween(s, { lid: 0.85, bl: -0.8, br: -0.8 }, 60);
    else if (how === 'click') { tween(s, Object.assign(pose('smirk'), { gx: 0 }), 140, () => { s._t = setTimeout(() => tween(s, r, 260), 700); }); }
    else tween(s, r, 180);
  }
  function wake(s) {
    LIVE.add(s); s.style.pointerEvents = 'auto';
    s.addEventListener('pointerenter', (e) => e.pointerType !== 'touch' && react(s, 'hover'));
    s.addEventListener('pointerleave', (e) => e.pointerType !== 'touch' && react(s, 'rest'));
    s.addEventListener('pointerdown', () => react(s, 'press'));
    s.addEventListener('pointercancel', () => react(s, 'rest'));
    s.addEventListener('pointerup', () => react(s, 'click'));
    if (!timer) plan();
  }
  function plan() {
    timer = setTimeout(() => {
      timer = 0; LIVE.forEach((s) => s.isConnected || LIVE.delete(s));
      if (!LIVE.size) return;
      if (!document.hidden) LIVE.forEach((s) => { if (!s.matches(':hover')) setTimeout(() => s.isConnected && !s.matches(':hover') && blink(s), LIVE.size > 1 ? Math.random() * 1500 : 0); });
      plan();
    }, 5000 + Math.random() * 5000);
  }
  /* one glance toward a nearby pointer, in eight directions */
  function glance(e) {
    LIVE.forEach((s) => {
      if (!s.isConnected || fixed(s) || reduced() || s.matches(':hover')) return;
      const b = s.getBoundingClientRect(), dx = e.clientX - b.left - b.width / 2, dy = e.clientY - b.top - b.height / 2, d = Math.hypot(dx, dy);
      const near = d < 90 + b.width / 2, a = Math.round(Math.atan2(dy, dx) / (Math.PI / 4)), key = near ? a : 'rest';
      if (s._near === key || (s._near == null && !near)) return;
      s._near = key; const r = pose(s._look);
      tween(s, near ? Object.assign(r, { gx: Math.cos(a * Math.PI / 4) * 0.9, gy: Math.sin(a * Math.PI / 4) * 0.8 }) : r, 180);
    });
  }
  let back;
  document.addEventListener('pointermove', (e) => e.pointerType !== 'touch' && glance(e));
  document.addEventListener('pointerdown', (e) => { if (e.pointerType !== 'touch') return; clearTimeout(back); glance(e); back = setTimeout(() => glance({ clientX: -9999, clientY: -9999 }), 900); });
  return { make, set, react, blink, LOOKS, setReduced(f) { reduced = f; } };
})();
