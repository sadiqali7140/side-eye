/* The motion every eye shares. A version supplies the drawing and its poses;
   this file moves it in short bursts and leaves it still in between.
   Pose numbers: gx and gy are where she looks (-1 to 1), lid is 0 open to 1 shut. */
(function () {
  const NS = 'http://www.w3.org/2000/svg';
  const BIG = new Set();
  let blinkT = 0, reduced = () => matchMedia('(prefers-reduced-motion: reduce)').matches;

  function el(name, attrs, parent) {
    const n = document.createElementNS(NS, name);
    for (const k in attrs) n.setAttribute(k, attrs[k]);
    if (parent) parent.appendChild(n);
    return n;
  }
  const out = (t) => 1 - Math.pow(1 - t, 3);

  function tween(svg, to, ms, then) {
    cancelAnimationFrame(svg._raf);
    clearTimeout(svg._then);
    if (reduced() || !ms) { svg._p = Object.assign({}, svg._p, to); svg._draw(svg._p); if (then) then(); return; }
    const from = Object.assign({}, svg._p), t0 = performance.now();
    (function frame(now) {
      const t = Math.min(1, Math.max(0, (now - t0) / ms)), k = out(t), p = Object.assign({}, svg._p);
      for (const key of ['gx', 'gy', 'lid']) if (to[key] != null) p[key] = from[key] + (to[key] - from[key]) * k;
      svg._p = p; svg._draw(p);
      if (t < 1) svg._raf = requestAnimationFrame(frame); else if (then) then();
    })(t0);
  }

  function make(size, pose, o) {
    const spec = window.VERSION.eye, w = spec.wide && !(o && o.tray) ? size * spec.wide : size;
    const svg = el('svg', { width: w, height: size, class: 'eye', 'aria-hidden': 'true', focusable: 'false' });
    svg._draw = spec.build(svg, size, el, !!(o && o.tray));
    svg._p = Object.assign({ gx: 0, gy: 0, lid: 0 }, spec.poses[pose]);
    svg.dataset.pose = pose;
    svg._draw(svg._p);
    if (o && o.live) wake(svg);
    return svg;
  }
  const rest = (svg) => window.VERSION.eye.poses[svg.dataset.pose];

  /* turn to a new pose; a blink hides the turn, the way people do it. At most 460 ms. */
  function look(svg, pose) {
    const to = window.VERSION.eye.poses[pose], was = svg.dataset.pose;
    if (was === pose && svg._p.lid === to.lid && svg._p.gx === to.gx) return;
    svg.dataset.pose = pose;
    const dead = !!to.dead;
    if (dead || svg._p.dead || pose === 'hush') { svg._p.dead = dead; tween(svg, to, dead ? 0 : 220); return; }
    svg._p.dead = false;
    if (was === 'hush') { tween(svg, to, 260); return; }
    tween(svg, { lid: 1 }, 110, () => { svg._p.gx = to.gx; svg._p.gy = to.gy; svg._then = setTimeout(() => tween(svg, to, 240), reduced() ? 0 : 60); });
  }
  const moody = (svg) => svg.dataset.pose === 'hush' || svg.dataset.pose === 'dead';
  /* half a second of attention, for hover, press and click */
  function react(svg, how) {
    if (!svg || moody(svg)) return;
    const r = rest(svg);
    if (how === 'hover') tween(svg, { lid: r.lid * 0.35 }, 120);
    else if (how === 'press') tween(svg, { lid: 0.8 }, 60);
    else if (how === 'click') blink(svg);
    else tween(svg, r, 160);
  }
  function blink(svg) {
    if (reduced() || moody(svg)) { tween(svg, rest(svg), 0); return; }
    const back = Object.assign({}, svg._p, { lid: rest(svg).lid });
    tween(svg, { lid: 1 }, 70, () => { svg._then = setTimeout(() => tween(svg, back, 120), 40); });
  }

  /* big eyes only: one timer, one blink, then nothing until the next */
  function wake(svg) {
    BIG.add(svg);
    svg.style.pointerEvents = 'auto';
    svg.addEventListener('pointerenter', (e) => e.pointerType !== 'touch' && react(svg, 'hover'));
    svg.addEventListener('pointerleave', () => react(svg, 'rest'));
    svg.addEventListener('pointerdown', () => react(svg, 'press'));
    svg.addEventListener('pointerup', () => react(svg, 'click'));
    if (!blinkT) plan();
  }
  function plan() {
    blinkT = setTimeout(() => {
      blinkT = 0;
      BIG.forEach((e) => { if (!e.isConnected) BIG.delete(e); });
      if (!BIG.size) return;
      if (!reduced() && !document.hidden) BIG.forEach((e) => { if (!e.matches(':hover')) blink(e); });
      plan();
    }, 4500 + Math.random() * 5000);
  }
  /* a glance when the pointer comes near, in eight directions, so it never tracks you smoothly */
  function glance(e) {
    BIG.forEach((svg) => {
      if (!svg.isConnected || moody(svg) || reduced() || svg.matches(':hover')) return;
      const b = svg.getBoundingClientRect(), dx = e.clientX - b.left - b.width / 2, dy = e.clientY - b.top - b.height / 2, d = Math.hypot(dx, dy);
      const near = d < 190 && d > 1, a = Math.round(Math.atan2(dy, dx) / (Math.PI / 4)), key = near ? a : 'rest';
      if (svg._near === key || (svg._near == null && !near)) return;
      svg._near = key;
      const r = rest(svg);
      tween(svg, near ? { gx: Math.cos(a * Math.PI / 4) * 0.8, gy: Math.sin(a * Math.PI / 4) * 0.8, lid: Math.min(r.lid, 0.3) } : r, 180);
    });
  }
  document.addEventListener('pointermove', glance);
  /* a tap near her earns one look, then she goes back */
  let backT;
  document.addEventListener('pointerdown', (e) => {
    if (e.pointerType !== 'touch') return;
    clearTimeout(backT); glance(e);
    backT = setTimeout(() => glance({ clientX: -9999, clientY: -9999 }), 900);
  });
  window.Eye = { make, look, react, blink, setReduced(f) { reduced = f; } };
})();
