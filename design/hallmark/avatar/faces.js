/* Six Ceces. Each is a drawing on a 100 unit square that takes a pose:
   gx, gy   where she looks, -1 to 1
   lid      0 open, 1 shut
   bl, br   left and right eyebrow, -1 down to 1 up
   curve    mouth, -1 down to 1 up
   skew     one corner of the mouth, 0 to 1
   gape     mouth open, 0 to 1
   Colors are classes, so a version's own tokens dress her. */
window.FACES = (function () {
  /* a flat eye: white disc, dot, lid with a straight edge. Shared by the faces that own the taskbar eye. */
  function eye(el, svg, id, o) {
    el('path', { d: o.shape }, el('clipPath', { id }, svg));
    const g = el('g', { 'clip-path': 'url(#' + id + ')' }, svg);
    el('rect', { x: o.x - 20, y: o.y - 20, width: 40, height: 40, class: 'av-white' }, g);
    const dot = el('circle', { r: o.dot, class: 'av-dot' }, g), lid = el('rect', { x: o.x - 20, y: o.y - 20, width: 40, class: 'av-lid' }, g);
    const under = o.under && el('path', { d: o.under, class: 'av-skin' }, g);
    const edge = el('path', { class: 'av-line', 'stroke-width': o.line, 'stroke-linecap': o.cap || 'butt', 'stroke-linejoin': 'round' }, svg);
    return (p) => {
      const y = o.top + (o.bottom - o.top) * p.lid;
      dot.setAttribute('cx', o.x + p.gx * o.rx); dot.setAttribute('cy', o.y + 1 + p.gy * o.ry);
      dot.setAttribute('r', o.dot * (1 - (o.steady ? 0 : 0.3) * p.gape));
      if (under) { under.setAttribute('transform', 'translate(0 ' + (7 * (1 - Math.max(0, p.curve - 0.4) / 0.6)).toFixed(2) + ')'); edge.setAttribute('stroke-width', o.line - 1.4 * p.gape); }
      lid.setAttribute('height', o.under && p.lid > 0.95 ? 40 : Math.max(0, y - o.y + 20));
      edge.setAttribute('d', o.edge(y, p));
    };
  }
  /* a mouth line whose corners move on their own */
  const mouth = (x, y, w, p, k) => 'M' + (x - w) + ' ' + (y - p.curve * k * 0.6) + ' Q' + x + ' ' + (y + p.curve * k + p.gape * 2) + ' ' + (x + w) + ' ' + (y - p.curve * k * 0.6 - p.skew * k * 1.2);
  const bar = (x, y, w, up, tilt) => 'M' + (x - w) + ' ' + (y - up * 4 + tilt) + ' L' + (x + w) + ' ' + (y - up * 4 - tilt);

  return {
    profile: {
      name: 'Profile', style: 'Geometric', link: 'Her own eye',
      build(el, svg, id) {
        el('path', { d: 'M54 78 H78 V100 H46 Z', class: 'av-skin' }, svg);
        el('path', { d: 'M40 100 Q46 90 60 90 H80 Q90 92 94 100 Z', class: 'av-cloth' }, svg);
        el('path', { d: 'M36 26 V46 L25 60 H34 L31 66 L34 70 L32 74 L35 78 Q36 88 48 88 H70 V26 Z', class: 'av-skin' }, svg);
        el('path', { d: 'M31 36 V32 A26 26 0 0 1 57 6 H62 A30 30 0 0 1 92 36 V82 H66 V52 H60 V36 Z', class: 'av-hair' }, svg);
        const lip = el('path', { class: 'av-lip' }, svg), hole = el('ellipse', { class: 'av-dot' }, svg);
        const e = eye(el, svg, id, { x: 46, y: 51, shape: 'M37 51 A9 8.5 0 0 0 55 51 A9 8.5 0 0 0 37 51 Z', dot: 4, rx: 5, ry: 3, top: 43, bottom: 57, line: 3, edge: (y) => 'M36 ' + y + ' H58' });
        const brow = el('path', { class: 'av-line', 'stroke-width': 3 }, svg);
        return (p) => {
          e(p); brow.setAttribute('d', bar(46, 40.5, 8, Math.max(p.bl, p.br) * 0.6, p.bl < 0 ? -1.5 : 0));
          const c = 71 - (p.curve + p.skew * 0.8) * 3.4;
          lip.setAttribute('d', 'M30.5 70 L35 66.5 L45 ' + c + ' L35 75 Z'); lip.style.display = p.gape > 0.4 ? 'none' : '';
          hole.setAttribute('cx', 37); hole.setAttribute('cy', 72); hole.setAttribute('rx', 5 * p.gape); hole.setAttribute('ry', 6 * p.gape);
        };
      }
    },
    bob: {
      name: 'Bob', style: 'Geometric', link: 'Separate logo',
      build(el, svg) {
        el('path', { d: 'M16 86 V48 A34 34 0 0 1 84 48 V86 Z', class: 'av-hair' }, svg);
        el('rect', { x: 41, y: 74, width: 18, height: 26, class: 'av-skin' }, svg);
        el('path', { d: 'M20 100 A30 14 0 0 1 80 100 Z', class: 'av-cloth' }, svg);
        el('path', { d: 'M31 36 H69 V64 A19 21 0 0 1 31 64 Z', class: 'av-skin' }, svg);
        el('rect', { x: 28, y: 26, width: 44, height: 15, class: 'av-hair' }, svg);
        const eyes = [41, 59].map((x) => ({ x, e: el('path', { class: 'av-dot' }, svg), l: el('path', { class: 'av-line', 'stroke-width': 3 }, svg), b: el('path', { class: 'av-brow', 'stroke-width': 2.6 }, svg) }));
        el('path', { d: 'M50 54 V63 H54', class: 'av-line', 'stroke-width': 2, 'stroke-linejoin': 'miter' }, svg);
        const lip = el('path', { class: 'av-lip' }, svg), hole = el('ellipse', { cx: 50, cy: 73, class: 'av-dot' }, svg);
        return (p) => {
          eyes.forEach((o, i) => {
            const h = 7.5 * (1 - p.lid), x = o.x + p.gx * 3;
            o.e.setAttribute('d', 'M' + (x - 4.4) + ' 50 H' + (x + 4.4) + ' A4.4 ' + Math.max(0.1, h) + ' 0 0 1 ' + (x - 4.4) + ' 50 Z');
            o.l.setAttribute('d', 'M' + (o.x - 7) + ' 50 H' + (o.x + 7));
            o.b.setAttribute('d', bar(o.x, 44.5, 6, i ? p.br : p.bl, 0));
          });
          const y = 73 - p.curve * 1.6;
          lip.setAttribute('d', 'M43 ' + y + ' L48 70.5 H52 L57 ' + (y - p.skew * 3) + ' L52 77 H48 Z'); lip.style.display = p.gape > 0.4 ? 'none' : '';
          hole.setAttribute('rx', 4.5 * p.gape); hole.setAttribute('ry', 6 * p.gape);
        };
      }
    },
    bun: {
      name: 'Bun', style: 'Loose ink line', link: 'Her own eye',
      build(el, svg, id) {
        const ink = (d, w) => el('path', { d, class: 'av-line', 'stroke-width': w || 3, 'stroke-linecap': 'round', 'stroke-linejoin': 'round' }, svg);
        el('path', { d: 'M33 40 C33 68 40 88 53 88 C66 88 74 68 73 38 C60 28 44 28 33 40 Z', class: 'av-skin' }, svg);
        el('path', { d: 'M46 84 L45 100 H66 L64 80 Z', class: 'av-skin' }, svg);
        ink('M31 44 C31 68 39 85 51 87 C63 86 71 70 71 46'); ink('M43 84 C43 92 40 96 32 99 M61 82 C62 91 68 95 78 98');
        ink('M29 50 C22 26 44 14 58 20 C74 22 79 36 73 52', 3.4); ink('M56 21 C50 34 40 41 30 43 M57 21 C60 32 67 38 73 40', 3.2);
        ink('M50 17 C40 10 50 0 60 4 C72 3 76 14 66 18 C58 21 50 15 55 10 C60 6 68 10 64 14', 3.2); ink('M29 50 C28 57 25 62 26 68 M74 50 C77 57 75 62 78 66', 2.4);
        const eyes = [41, 61].map((x, i) => eye(el, svg, id + i, { x, y: 53, shape: 'M' + (x - 8) + ' 53 A8 7 0 0 0 ' + (x + 8) + ' 53 A8 7 0 0 0 ' + (x - 8) + ' 53 Z', dot: 3.6, rx: 4, ry: 2, top: 46, bottom: 58, line: 3.4, cap: 'round', edge: (y) => 'M' + (x - 8) + ' ' + (y + 1) + ' Q' + x + ' ' + (y - 2) + ' ' + (x + 8) + ' ' + y + (i ? ' L' + (x + 12) + ' ' + (y - 3) : '') }));
        const b = [ink('', 2.8), ink('', 2.8)], m = ink('', 2.8); ink('M52 57 C50 62 48 65 52 66', 2.2);
        const hole = el('ellipse', { cx: 51, cy: 76, class: 'av-dot' }, svg);
        return (p) => {
          eyes.forEach((e) => e(p));
          b.forEach((n, i) => { const x = i ? 61 : 41, u = (i ? p.br : p.bl) * 5; n.setAttribute('d', 'M' + (x - 7) + ' ' + (43 - u * (i ? 1 : 0.6)) + ' Q' + x + ' ' + (40 - u) + ' ' + (x + 7) + ' ' + (43 - u * (i ? 0.6 : 1))); });
          m.setAttribute('d', mouth(51, 75, 7, p, 4)); m.style.display = p.gape > 0.4 ? 'none' : ''; hole.setAttribute('rx', 4 * p.gape); hole.setAttribute('ry', 5.5 * p.gape);
        };
      }
    },
    crop: {
      name: 'Crop', style: 'Loose ink line', link: 'Separate logo',
      build(el, svg) {
        const ink = (d, w) => el('path', { d, class: 'av-line', 'stroke-width': w || 3, 'stroke-linecap': 'round', 'stroke-linejoin': 'round' }, svg);
        el('path', { d: 'M34 34 L33 58 C35 74 44 84 54 82 L56 100 H76 L73 66 C77 58 77 44 72 34 Z', class: 'av-skin' }, svg);
        ink('M34 40 C31 50 31 58 34 64 C37 75 46 83 56 81'); ink('M56 81 C56 90 52 96 40 99 M73 68 C74 84 80 94 92 98');
        el('path', { d: 'M30 44 C24 22 42 8 58 11 C76 9 88 26 80 50 L76 58 L71 52 C72 44 70 38 66 34 C60 40 50 36 46 38 C40 38 36 40 34 46 Z', class: 'av-hair' }, svg);
        ink('M30 42 C22 26 38 8 56 11 C76 8 90 28 79 54 M40 16 C46 12 50 20 46 26 M60 12 C70 18 72 26 70 32', 3);
        ink('M74 56 C80 54 80 66 73 67', 2.8); el('circle', { cx: 77, cy: 74, r: 5, class: 'av-ring', 'stroke-width': 2.6 }, svg);
        const e = [40, 57].map((x) => ({ x, l: ink('', 3.4), d: el('circle', { r: 3, class: 'av-dot' }, svg), b: ink('', 2.6) })), m = ink('', 2.8); ink('M47 52 C44 58 42 62 47 63', 2.2);
        const hole = el('ellipse', { cx: 48, cy: 72, class: 'av-dot' }, svg);
        return (p) => {
          e.forEach((o, i) => {
            const y = 51 + p.lid * 3; o.l.setAttribute('d', 'M' + (o.x - 6) + ' ' + (y + 0.5) + ' Q' + o.x + ' ' + (y - 3 + p.lid * 4) + ' ' + (o.x + 7) + ' ' + (y - 0.5));
            o.d.setAttribute('cx', o.x + p.gx * 3.6); o.d.setAttribute('cy', y + 2); o.d.setAttribute('r', 3.2 * Math.min(1, (1 - p.lid) * 2));
            const u = (i ? p.br : p.bl) * 5; o.b.setAttribute('d', 'M' + (o.x - 6) + ' ' + (44.5 - u * 0.6) + ' Q' + o.x + ' ' + (42 - u) + ' ' + (o.x + 7) + ' ' + (44 - u));
          });
          m.setAttribute('d', mouth(48, 71, 6.5, p, 4)); m.style.display = p.gape > 0.4 ? 'none' : ''; hole.setAttribute('rx', 3.6 * p.gape); hole.setAttribute('ry', 5 * p.gape);
        };
      }
    },
    fringe: {
      name: 'Fringe', style: 'Cut paper', link: 'Her own eye',
      build(el, svg, id) {
        el('path', { d: 'M14 74 L18 34 L34 12 L62 6 L84 22 L90 50 L86 78 L74 88 L26 84 Z', class: 'av-hair' }, svg);
        el('path', { d: 'M42 70 L62 70 L64 92 L52 98 L40 92 Z', class: 'av-skin' }, svg);
        el('path', { d: 'M16 100 L30 90 L40 88 L52 97 L65 88 L78 91 L88 100 Z', class: 'av-cloth' }, svg);
        el('path', { d: 'M30 28 L75 23 L79 54 L67 75 L53 83 L42 78 L31 60 Z', class: 'av-skin' }, svg);
        const e = eye(el, svg, id, {
          x: 62, y: 52, shape: 'M50.5 52 L55 45 L66 43.5 L74.5 49 L70 58 L60 60.5 Z', dot: 4.4, rx: 5, ry: 2.4, top: 43, bottom: 58, line: 3.6, steady: true,
          under: 'M48 62 V56.4 L62 54.4 H78 V62 Z',
          edge: (y, p) => (p.lid > 0.95 ? 'M49.5 51.5 L60 60.5 L70 58 L75.5 49' : 'M49 ' + (y + 1) + ' L76 ' + (y - 2))
        });
        const wing = el('path', { d: 'M69 1.4 L79.5 -6.5 L76.5 2 L74 3 Z', class: 'av-hair' }, svg);
        const brow = el('path', { class: 'av-brow' }, svg);
        el('path', { d: 'M54 55 L50 66 L55 67 Z', class: 'av-shade' }, svg);
        const lip = el('path', { class: 'av-lip' }, svg), hole = el('ellipse', { cx: 55, cy: 72.5, class: 'av-dot' }, svg);
        el('path', { d: 'M59 28 L48 35 L41 56 L30 74 L37 77.5 L48.5 60 L55 41 L65.5 33 Z', class: 'av-hair2' }, svg);
        el('path', { d: 'M26 24 L56 10 L79 19 L60 29 L49 36 L42 56 L31 74 L22 58 Z', class: 'av-hair' }, svg);
        el('path', { d: 'M82 61 L86 68 L82 76 L78 68 Z', class: 'av-gem' }, svg);
        return (p) => {
          e(p); const u = p.br * 4.6, t = Math.min(0, p.br) * -4, y = 72.4 - p.curve * 4.6, shut = p.lid > 0.95;
          wing.setAttribute('transform', 'translate(0 ' + (shut ? 52 : 41 + 15 * p.lid) + ')');
          brow.setAttribute('d', 'M53 ' + (40.6 - u * 0.4 + t) + ' L66 ' + (35.6 - u) + ' L77 ' + (38.6 - u * 0.7) + ' L66 ' + (39.4 - u) + ' Z');
          lip.setAttribute('d', 'M43.5 ' + (y + 0.6) + ' L51 70 L55 70.8 L66 ' + (y - 0.6 - p.skew * 3.6) + ' L57.5 77 L50 77 Z'); lip.style.display = p.gape > 0.4 ? 'none' : '';
          hole.setAttribute('rx', 4 * p.gape); hole.setAttribute('ry', 5 * p.gape);
        };
      }
    },
    specs: {
      name: 'Specs', style: 'Cut paper', link: 'Separate logo',
      build(el, svg) {
        el('path', { d: 'M22 100 L20 50 L30 18 L52 8 L72 16 L82 48 L80 100 Z', class: 'av-hair' }, svg);
        el('path', { d: 'M34 100 L38 78 L64 78 L68 100 Z', class: 'av-cloth' }, svg);
        el('path', { d: 'M52 20 L68 34 L69 60 L62 76 L51 84 L40 76 L33 58 L34 34 Z', class: 'av-skin' }, svg);
        el('path', { d: 'M52 12 L28 30 L26 66 L35 60 L37 40 L53 20 L66 40 L68 60 L77 64 L75 30 Z', class: 'av-hair' }, svg);
        const e = [42, 60].map((x, i) => {
          const lens = i ? 'M52 47 L70 44 L68 56 L62 59 L54 57 Z' : 'M50 47 L32 44 L34 56 L40 59 L48 57 Z';
          el('path', { d: lens, class: 'av-white' }, svg);
          return { x, d: el('circle', { r: 3, class: 'av-dot' }, svg), l: el('path', { class: 'av-lid' }, svg), f: el('path', { d: lens, class: 'av-line', 'stroke-width': 3, 'stroke-linejoin': 'miter' }, svg), b: el('path', { class: 'av-brow', 'stroke-width': 2.4 }, svg) };
        });
        const lip = el('path', { class: 'av-lip' }, svg), hole = el('ellipse', { cx: 51, cy: 73, class: 'av-dot' }, svg);
        return (p) => {
          e.forEach((o, i) => {
            const y = 45.5 + p.lid * 11, s = i ? 1 : -1; o.d.setAttribute('cx', o.x + p.gx * 4); o.d.setAttribute('cy', 52.5);
            o.l.setAttribute('d', 'M' + (51 + s) + ' 47 L' + (51 + s * 19) + ' 44 L' + (51 + s * 17.6) + ' ' + y + ' L' + (51 + s * 2) + ' ' + y + ' Z');
            o.b.setAttribute('d', bar(o.x, 41, 6.5, i ? p.br : p.bl, i ? 0.8 : -0.8));
          });
          const y = 73 - p.curve * 1.6; lip.setAttribute('d', 'M44 ' + y + ' L49 70.6 L53 70.6 L58 ' + (y - p.skew * 3) + ' L53 76.4 L49 76.4 Z'); lip.style.display = p.gape > 0.4 ? 'none' : '';
          hole.setAttribute('rx', 4 * p.gape); hole.setAttribute('ry', 5.4 * p.gape);
        };
      }
    }
  };
})();

/* The taskbar eye for the three faces that lend their own. 32 unit square, same poses as the versions use. */
window.TRAY_EYES = (function () {
  const kinds = {
    profile: { shape: 'M2 16 A14 12 0 0 0 30 16 A14 12 0 0 0 2 16 Z', edge: (y) => 'M1 ' + y + ' H31', top: 4 },
    bun: { shape: 'M3 17 A12.5 11 0 0 0 28 17 A12.5 11 0 0 0 3 17 Z', edge: (y) => 'M3 ' + (y + 1.5) + ' Q15 ' + (y - 3) + ' 27 ' + y + ' L31.5 ' + (y - 5), top: 7 },
    fringe: { shape: 'M1.5 18 L8 9.5 L20 7 L30.5 14.5 L25 23.5 L12 26 Z', edge: (y) => 'M0.5 ' + (y + 1.6) + ' L31.5 ' + (y - 1.6), top: 7 }
  };
  return function (kind) {
    const k = kinds[kind] || kinds.bun;
    return {
      poses: { away: { gx: 1, gy: 0.3, lid: 0.45 }, you: { gx: 0, gy: 0.1, lid: 0.2 }, hush: { gx: 0, gy: 0.4, lid: 1 }, dead: { gx: 0, gy: 0, lid: 0, dead: true } },
      build(svg, size, el) {
        const id = 'ty' + Math.random().toString(36).slice(2), w = size <= 16 ? 3.4 : size <= 24 ? 3 : 2.4;
        svg.setAttribute('viewBox', '0 0 32 32');
        el('path', { d: k.shape }, el('clipPath', { id }, svg));
        const g = el('g', { 'clip-path': 'url(#' + id + ')' }, svg);
        el('rect', { width: 32, height: 32, class: 'ty-white' }, g);
        const dot = el('circle', { r: size <= 24 ? 4.8 : 4.4, class: 'ty-dot' }, g), lid = el('rect', { width: 32, class: 'ty-lid' }, g);
                const rim = el('path', { d: k.shape, class: 'ty-rim', 'stroke-width': w * 0.8 }, svg), edge = el('path', { class: 'ty-edge', 'stroke-width': w }, svg);
        const ring = el('circle', { cx: 26, cy: 6.5, r: 7, class: 'ty-gap' }, svg), alert = el('circle', { cx: 26, cy: 6.5, r: 5.4, class: 'ty-alert' }, svg);
        return (p) => {
          const y = k.top + 15 * p.lid, shut = svg.dataset.pose === 'hush' && p.lid > 0.97;
          dot.setAttribute('cx', 16 + p.gx * 6.6); dot.setAttribute('cy', 17 + p.gy * 4);
          lid.setAttribute('height', shut ? 32 : y); edge.setAttribute('d', k.edge(shut ? 20 : y));
          ring.style.display = alert.style.display = p.dead ? '' : 'none'; lid.style.display = p.dead ? 'none' : '';
        };
      }
    };
  };
})();
