/* Cece's eye. One drawing, three numbers: gaze (0 straight at you, 1 away),
   lid (0 open, 1 shut) and the size. The tray, the card and the panel all use it,
   and the shipped app can render the same frames to icon bitmaps. */
(function () {
  const NS = 'http://www.w3.org/2000/svg';
  const POSE = { away: { gaze: 1, lid: 0.5 }, you: { gaze: 0, lid: 0 }, hush: { gaze: 0.5, lid: 1 }, dead: { gaze: 0, lid: 0, dead: true } };
  /* with room to draw it, she never opens the eye all the way */
  const HEAVY = { gaze: 0, lid: 0.24 };
  let uid = 0;

  function el(name, attrs, parent) {
    const n = document.createElementNS(NS, name);
    for (const k in attrs) n.setAttribute(k, attrs[k]);
    if (parent) parent.appendChild(n);
    return n;
  }

  /* 32-unit grid. Small sizes get a heavier line, a bigger iris and no moss,
     because at 16 px there is no room for a third ink. */
  function spec(size) {
    if (size <= 16) return { line: 2.6, r: 5.6, pupil: 3.2, wing: 1, detail: false };
    if (size <= 20) return { line: 2.3, r: 5.5, pupil: 3, wing: 1, detail: false };
    if (size <= 32) return { line: 2, r: 5.5, pupil: 2.8, wing: 1, detail: false };
    return { line: 1.35, r: 5.9, pupil: 2.7, wing: 1, detail: true };
  }

  const TOP = 5.5, BOTTOM = 26.5, L = 1.6, R = 27.2, MID = 16.5;
  const lens = 'M' + L + ' ' + MID + ' Q14.4 ' + (TOP - 9) + ' ' + R + ' ' + (MID - 1) + ' Q15 ' + (BOTTOM + 7) + ' ' + L + ' ' + MID + ' Z';

  function make(size, pose) {
    const id = 'eye' + (++uid), s = spec(size);
    const svg = el('svg', { viewBox: '0 0 32 32', width: size, height: size, class: 'eye', 'aria-hidden': 'true', focusable: 'false' });
    const defs = el('defs', {}, svg);
    el('path', { d: lens }, el('clipPath', { id: id + 'l' }, defs));
    const lidClip = el('rect', { x: 0, y: 0, width: 32, height: 0 }, el('clipPath', { id: id + 'd' }, defs));
    const open = el('g', {}, svg);
    const inside = el('g', { 'clip-path': 'url(#' + id + 'l)' }, open);
    el('rect', { x: 0, y: 0, width: 32, height: 32, class: 'eye-white' }, inside);
    const iris = el('circle', { r: s.r, class: 'eye-iris' }, inside);
    const pupil = el('circle', { r: s.pupil, class: 'eye-pupil' }, inside);
    const lid = el('rect', { x: 0, y: 0, width: 32, class: 'eye-lid' }, inside);
    const moss = s.detail ? el('circle', { r: s.r, class: 'eye-moss', 'clip-path': 'url(#' + id + 'd)' }, inside) : null;
    const edge = el('rect', { x: 0, width: 32, height: s.line, class: 'eye-line' }, inside);
    el('path', { d: lens, class: 'eye-outline', 'stroke-width': s.line, fill: 'none', 'stroke-linejoin': 'round' }, open);
    const wing = el('path', { class: 'eye-line' }, svg);
    const shut = el('path', { class: 'eye-line' }, svg);

    const cross = el('path', { class: 'eye-outline', fill: 'none', 'stroke-width': s.line * 1.5 }, inside);
    svg._to = (name) => (name === 'you' && s.detail ? HEAVY : POSE[name]);
    svg._draw = function (p) {
      svg._pose = p;
      const x = 14.6 + p.gaze * (s.detail ? 7.2 : 6), y = 16 + p.gaze * 0.6;
      const top = 6, bottom = 24.5, ly = top + (bottom - top) * p.lid;
      [iris, pupil, moss].forEach((c) => c && (c.setAttribute('cx', x), c.setAttribute('cy', y)));
      lid.setAttribute('height', ly); lidClip.setAttribute('height', ly);
      edge.setAttribute('y', ly - s.line / 2);
      const closed = p.lid > 0.92;
      [iris, pupil].forEach((c) => (c.style.display = p.dead ? 'none' : ''));
      cross.style.display = p.dead ? '' : 'none';
      cross.setAttribute('d', 'M10.4 11.8 L18.8 20.2 M18.8 11.8 L10.4 20.2');
      edge.style.display = p.lid < 0.03 ? 'none' : '';
      open.style.display = closed ? 'none' : '';
      shut.style.display = closed ? '' : 'none';
      /* shut: one stroke of liner, thin at the inner corner, flicked at the outer */
      const k = s.detail ? 2.2 : s.line * 1.45;
      shut.setAttribute('d', 'M' + L + ' 14.6 Q14 ' + (25.5 + k) + ' 26.6 16.8 Q30.4 13.8 31.8 7.6 Q28 12.4 24.4 14.4 Q14.4 ' + (25 - k) + ' ' + (L + k * 0.6) + ' ' + (14.4 - k * 0.45) + ' Z');
      wing.style.display = closed ? 'none' : '';
      /* the wing: a flick of liner at the outer corner */
      const w = s.line;
      wing.setAttribute('d', 'M20.4 ' + (9.9 - w / 2) + ' Q26.4 12.6 31.8 6.4 Q30.8 12.6 27.4 ' + (15.7 + w / 2) + ' L25.4 14.4 Z');
    };
    svg._draw(Object.assign({}, svg._to(pose)));
    svg.dataset.pose = pose;
    return svg;
  }

  /* away, a beat, then a snap: 480 ms. Reduced motion jumps. */
  const ease = (t) => 1 - Math.pow(1 - t, 4);
  function look(svg, pose, ms) {
    const to = svg._to(pose), from = Object.assign({}, svg._pose);
    svg.dataset.pose = pose;
    cancelAnimationFrame(svg._raf);
    if (matchMedia('(prefers-reduced-motion: reduce)').matches || !ms) { svg._draw(Object.assign({}, to)); return; }
    const t0 = performance.now(), rise = pose === 'you';
    (function frame(now) {
      const t = Math.min(1, Math.max(0, (now - t0) / ms));
      /* looking at you: the lid goes first, then the iris crosses */
      const lid = ease(Math.min(1, t / 0.55)), gaze = ease(rise ? Math.max(0, (t - 0.35) / 0.65) : Math.min(1, t / 0.7));
      svg._draw({ gaze: from.gaze + (to.gaze - from.gaze) * gaze, lid: from.lid + (to.lid - from.lid) * lid });
      if (t < 1) svg._raf = requestAnimationFrame(frame);
    })(t0);
  }
  window.Eye = { make, look };
})();
