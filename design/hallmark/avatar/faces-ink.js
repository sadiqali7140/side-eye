/* Round two of the faces: four more women in Bun's ink line, two ideas that are not faces, and one anime wildcard.
   Same poses and color classes as faces.js. */
(function () {
  const F = window.FACES;
  const round = { 'stroke-linecap': 'round', 'stroke-linejoin': 'round' };
  const SKIN = 'M33 40 C33 68 40 88 52 88 C65 88 72 68 71 40 C60 28 44 28 33 40 Z', HEAD = 'M31.5 44 C31 68 39 86 51.5 88 C64 87 72 69 72 45';

  /* the parts every ink face shares: lined jaw, heavy lids with a wing, brows, a loose nose and a painted mouth */
  function inkFace(o) {
    return function (el, svg, id) {
      const ink = (d, w, cls) => el('path', Object.assign({ d, class: cls || 'av-line', 'stroke-width': w || 3 }, round), svg);
      const fill = (d, cls) => el('path', { d, class: cls }, svg), dot = (x, y, r, cls, w) => el('circle', Object.assign({ cx: x, cy: y, r, class: cls }, w ? { 'stroke-width': w } : {}), svg);
      if (o.back) o.back({ ink, fill, dot });
      fill('M44 82 L43 100 H65 L63 80 Z', 'av-skin'); ink('M42 84 C42 92 38 96 29 99 M63 82 C64 91 70 95 80 98');
      fill(SKIN, 'av-skin'); ink(HEAD, 3.2);
      const eyes = [40, 62].map((x, i) => {
        const cid = id + 'e' + i; el('path', { d: 'M' + (x - 8) + ' 54 A8 7 0 0 0 ' + (x + 8) + ' 54 A8 7 0 0 0 ' + (x - 8) + ' 54 Z' }, el('clipPath', { id: cid }, svg));
        const g = el('g', { 'clip-path': 'url(#' + cid + ')' }, svg); el('rect', { x: x - 10, y: 40, width: 20, height: 28, class: 'av-white' }, g);
        const d = el('circle', { r: 3.9, class: 'av-dot' }, g), lid = el('rect', { x: x - 10, y: 34, width: 20, class: 'av-lid' }, g), line = ink('', 3.4);
        return (p) => {
          const y = 47 + 12 * p.lid, s = i ? 1 : -1, shut = p.lid > 0.95;
          d.setAttribute('cx', x + p.gx * 4); d.setAttribute('cy', 55 + p.gy * 2); lid.setAttribute('height', Math.max(0, y - 34));
          /* the wing points outward on both eyes, and a closed lid curves down */
          line.setAttribute('d', shut ? 'M' + (x - 5.5 * s) + ' 55.5 Q' + (x + s) + ' 61.5 ' + (x + 7.5 * s) + ' 55.5 L' + (x + 11 * s) + ' 52.5' : 'M' + (x - 6.6 * s) + ' ' + (y + 0.6) + ' Q' + x + ' ' + (y - 2.2) + ' ' + (x + 7.5 * s) + ' ' + (y + 0.4) + ' L' + (x + 11 * s) + ' ' + (y - 2.8));
          g.style.display = shut ? 'none' : '';
        };
      });
      const nose = ink('M52 58 C50 63 48 66 52 67', 2.2), lip = fill('', 'av-lip'), mouth = ink('', 2.2), hole = el('ellipse', { cx: 51, cy: 77, class: 'av-dot' }, svg);
      if (o.front) o.front({ ink, fill, dot });
      const brows = [ink('', 3), ink('', 3)];
      if (o.mark) o.mark({ ink, fill, dot });
      return (p) => {
        eyes.forEach((e) => e(p));
        brows.forEach((n, i) => { const x = i ? 62.5 : 39.5, v = i ? p.br : p.bl, u = v * 4.6, inner = v < 0 ? 2 : 0, s = i ? 1 : -1; n.setAttribute('d', 'M' + (x - 5.8 * s) + ' ' + (41.6 - u * 0.6 + inner) + ' Q' + x + ' ' + (38 - u) + ' ' + (x + 7 * s) + ' ' + (41.8 - u * 0.8)); });
        const k = p.curve * 3.4, l = 76 - k * 0.8, r = l - p.skew * 4.4, mid = 76 + k * 0.6;
        lip.setAttribute('d', 'M44 ' + l + ' Q48 ' + (mid - 3) + ' 51 ' + (mid - 1.6) + ' Q54 ' + (mid - 3) + ' 58.5 ' + r + ' Q52 ' + (mid + 5.4) + ' 44 ' + l + ' Z');
        mouth.setAttribute('d', 'M43.5 ' + l + ' Q51 ' + (mid + 1.4) + ' 59 ' + (r - 0.4));
        lip.style.display = mouth.style.display = p.gape > 0.4 ? 'none' : ''; hole.setAttribute('rx', 4 * p.gape); hole.setAttribute('ry', 5.4 * p.gape);
      };
    };
  }

  const add = (k, name, style, link, build) => { F[k] = { name, style, link, build }; };
  const choker = (t) => { t.ink('M42.6 91.5 Q53 97 64.4 90.5', 4.4); t.dot(53.5, 96, 2.6, 'av-gem'); };

  add('knot', 'Knot', 'Ink line', 'Her own eye', inkFace({
    back: (t) => { t.fill('M43 15 C38 3 56 -3 66 4 C76 10 69 22 57 21 C49 22 45 20 43 15 Z', 'av-hair'); },
    front: (t) => {
      t.fill('M29 53 C20 27 40 14 55 19 C73 15 84 34 74.5 55 C75 45 71 38 64 34.5 C59 32 57 28 56 24 C52 33 42 39 33 42.5 C31 46 30 49 29 53 Z', 'av-hair');
      t.ink('M50 14 C50 6 62 4 64 10 C65 16 56 17 56 12', 2.2, 'av-scratch'); t.ink('M52 25 C47 31 40 35 34 37 M61 25 C66 28 71 33 73 39', 1.8, 'av-scratch');
      t.ink('M30 50 C28 58 24 62 27 71 M74 52 C78 58 74 64 79 70', 2.4);
    }, mark: (t) => { choker(t); t.dot(30.5, 70, 3.4, 'av-ring', 2.2); t.dot(73, 70, 3.4, 'av-ring', 2.2); }
  }));
  add('waves', 'Waves', 'Ink line', 'Her own eye', inkFace({
    back: (t) => { t.fill('M26 42 C15 60 27 72 17 100 H88 C77 78 90 62 78 40 C73 14 32 12 26 42 Z', 'av-hair'); t.ink('M24 60 C20 70 28 78 23 92 M31 72 C27 82 33 88 30 99 M81 58 C86 68 77 76 82 90 M74 74 C79 84 72 88 76 99', 1.9, 'av-scratch'); },
    front: (t) => { t.fill('M57 21 C45 23 34 33 32.5 60 C24 48 25 28 40 18 C50 12 67 13 74 24 C81 35 79 48 73 61 C73 45 68 30 57 21 Z', 'av-hair'); t.ink('M47 19 C37 25 31 34 30 45 M65 20 C72 27 76 36 76 45', 1.9, 'av-scratch'); },
    mark: choker
  }));
  add('shag', 'Shag', 'Ink line', 'Her own eye', inkFace({
    back: (t) => { t.fill('M25 40 C17 56 25 66 15 82 L27 77 L23 94 L36 82 L42 90 L62 90 L68 82 L82 93 L77 76 L90 80 C79 64 87 54 78 38 C70 12 32 12 25 40 Z', 'av-hair'); },
    front: (t) => { t.fill('M29 56 C20 26 38 11 54 12 C73 11 86 28 75.5 57 L71 45 L67.5 50 L62.5 38 L58 46.5 L52 36.5 L47 46 L42.5 38 L37 49 L33.5 44 Z', 'av-hair'); t.ink('M52 16 C47 22 44 28 43 33 M56 16 C61 22 62 27 62 33 M41 20 C36 26 34 32 34 38 M68 21 C72 27 73 33 72 39', 1.8, 'av-scratch'); },
    mark: (t) => { t.ink('M48.6 68 A3 3 0 1 0 54 68', 1.9, 'av-ring'); t.dot(33, 71, 1.7, 'av-gem'); t.dot(70.4, 71, 1.7, 'av-gem'); }
  }));
  add('curls', 'Curls', 'Ink line', 'Her own eye', inkFace({
    back: (t) => { [[30, 34, 13], [39, 21, 13], [54, 15, 13.5], [69, 21, 13], [78, 34, 13], [82, 50, 11.5], [22, 49, 11.5], [22, 65, 9.5], [82, 66, 9.5], [28, 77, 7.5], [77, 78, 7.5]].forEach((c) => t.dot(c[0], c[1], c[2], 'av-hair')); },
    front: (t) => {
      [[36, 36, 7], [44, 31.5, 7.4], [54, 29.5, 8], [64, 32, 7.4], [70.5, 38, 6.4]].forEach((c) => t.dot(c[0], c[1], c[2], 'av-hair'));
      t.ink('M25 31 C27 24 35 26 33 32 M44 15 C48 9 56 12 52 18 M66 16 C71 13 77 19 72 23 M80 45 C86 45 87 53 81 54 M19 47 C15 50 18 57 23 54 M50 28 C53 24 59 27 56 31', 1.9, 'av-scratch');
    }, mark: (t) => { t.dot(29.5, 75, 5.4, 'av-ring', 2.5); t.dot(74.5, 75, 5.4, 'av-ring', 2.5); t.dot(62.5, 70, 1.3, 'av-dot'); }
  }));

  /* not a face: the bun on its own. One line that knots, loosens or bristles with her mood, and a loose end that does the talking. */
  add('tangle', 'Tangle', 'Abstract', 'Separate logo', function (el, svg) {
    const knot = el('path', Object.assign({ class: 'av-line', 'stroke-width': 3.6 }, round), svg), gem = el('circle', { r: 4, class: 'av-gem' }, svg);
    return (p) => {
      const calm = Math.max(0, (p.lid - 0.6) / 0.4), spike = p.gape, cx = 47 + p.gx * 3, cy = 56 + calm * 6, pts = [];
      for (let k = 0; k <= 260; k++) {
        const t = k / 260 * Math.PI * 2 * 7, grow = 6 + 25 * (k / 260), wob = (1 - calm) * (5 + 5 * spike) * Math.sin(t * (1.62 + spike * 1.7) + p.gx);
        pts.push([cx + Math.cos(t) * (grow + wob) * (1 + 0.1 * calm), cy + Math.sin(t) * (grow + wob * 0.8) * (0.92 - 0.26 * calm)]);
      }
      const last = pts[pts.length - 1], ex = 83 + p.skew * 2, ey = 34 - p.br * 13 - p.curve * 9 + calm * 34 + Math.max(0, -p.br) * 8;
      knot.setAttribute('d', 'M' + pts.map((q) => q[0].toFixed(1) + ' ' + q[1].toFixed(1)).join(' L') + ' C' + (last[0] + 6) + ' ' + (last[1] - 14) + ' ' + (ex - 12) + ' ' + (ey + 14) + ' ' + ex + ' ' + ey);
      gem.setAttribute('cx', ex); gem.setAttribute('cy', ey);
    };
  });
  /* not a face: five flat blocks. Hair, eye, lid, mouth, earring. */
  add('blocks', 'Blocks', 'Abstract', 'Separate logo', function (el, svg, id) {
    el('path', { d: 'M6 100 V52 A44 44 0 0 1 50 8 V100 Z', class: 'av-hair' }, svg); el('path', { d: 'M50 8 A38 38 0 0 1 88 46 H50 Z', class: 'av-hair2' }, svg);
    el('path', { d: 'M54 50 H90 A18 18 0 0 1 54 50 Z' }, el('clipPath', { id: id + 'b' }, svg));
    const g = el('g', { 'clip-path': 'url(#' + id + 'b)' }, svg); el('rect', { x: 50, y: 40, width: 44, height: 40, class: 'av-white' }, g);
    const dot = el('circle', { r: 7, class: 'av-dot' }, g), lid = el('rect', { x: 50, y: 40, width: 44, class: 'av-lid' }, g), bar = el('path', { class: 'av-line', 'stroke-width': 4 }, svg), lip = el('path', { class: 'av-lip' }, svg);
    el('path', { d: 'M28 66 L35 77 L28 88 L21 77 Z', class: 'av-gem' }, svg);
    return (p) => {
      const y = 50 + 18 * Math.max(0, p.lid - 0.3) / 0.7; dot.setAttribute('cx', 72 + p.gx * 9); dot.setAttribute('cy', 55 + p.gy * 3); lid.setAttribute('height', y - 40);
      bar.setAttribute('d', 'M52 ' + (50 - p.br * 3) + ' L93 ' + (50 - p.br * 9 + Math.max(0, -p.br) * 2));
      const s = p.curve, t = p.gape, w = 11 - t * 3; lip.setAttribute('d', t > 0.4 ? 'M' + (72 - 7 * t) + ' 84 A' + 7 * t + ' ' + 7 * t + ' 0 1 1 ' + (72 + 7 * t) + ' 84 A' + 7 * t + ' ' + 7 * t + ' 0 1 1 ' + (72 - 7 * t) + ' 84 Z' : 'M' + (72 - w) + ' ' + (80 - s * 2) + ' L' + (72 + w) + ' ' + (80 - s * 2 - p.skew * 6) + ' Q72 ' + (88 + s * 5) + ' ' + (72 - w) + ' ' + (80 - s * 2) + ' Z');
    };
  });
  /* not a face either: only the marks she would leave. Liner, lipstick, a beauty spot. */
  add('marks', 'Marks', 'Abstract', 'Her own eye', function (el, svg) {
    const ink = (w, cls) => el('path', Object.assign({ class: cls || 'av-line', 'stroke-width': w }, round), svg);
    el('path', { d: 'M8 100 C2 40 26 2 62 4 C40 16 30 40 34 62 C36 82 30 92 24 100 Z', class: 'av-hair' }, svg);
    const lid = el('path', { class: 'av-hair' }, svg), dot = el('circle', { r: 5.4, class: 'av-hair' }, svg), brow = ink(4.2), lip = el('path', { class: 'av-lip' }, svg);
    el('circle', { cx: 78, cy: 66, r: 2, class: 'av-hair' }, svg);
    return (p) => {
      const y = 44 + 5 * p.lid, shut = p.lid > 0.95;
      lid.setAttribute('d', shut ? 'M42 47 Q62 62 80 48 L90 42 L83 53 Q62 68 42 47 Z' : 'M42 ' + (y + 3) + ' Q60 ' + (y - 8 + 6 * p.lid) + ' 80 ' + (y - 1) + ' L92 ' + (y - 9) + ' L84 ' + (y + 4) + ' Q62 ' + (y - 1 + 4 * p.lid) + ' 42 ' + (y + 3) + ' Z');
      dot.setAttribute('cx', 62 + p.gx * 11); dot.setAttribute('cy', y + 5.5 + (1 - p.lid) * 3); dot.style.display = shut ? 'none' : '';
      brow.setAttribute('d', 'M46 ' + (32 - p.br * 3) + ' Q62 ' + (24 - p.br * 8) + ' 82 ' + (30 - p.br * 9));
      const g = p.gape, k = p.curve * 4, r = p.skew * 6;
      lip.setAttribute('d', 'M48 ' + (77 - k) + ' Q56 ' + (70 - g * 5) + ' 62 ' + (74 - g * 6) + ' Q68 ' + (69 - g * 5) + ' 77 ' + (76 - k - r) + ' Q63 ' + (90 + g * 6) + ' 48 ' + (77 - k) + ' Z');
    };
  });

  /* the wildcard: grown-up anime, sharp chin, tall eyes kept half shut */
  add('anime', 'Anime', 'Wildcard', 'Separate logo', function (el, svg, id) {
    const p1 = (d, cls, w) => el('path', Object.assign({ d, class: cls }, w ? Object.assign({ 'stroke-width': w }, round) : {}), svg);
    p1('M22 44 C12 64 20 82 12 100 H90 C82 82 90 62 79 42 C74 10 28 8 22 44 Z', 'av-hair');
    p1('M44 78 L43 100 H61 L60 78 Z', 'av-skin'); p1('M44 84 L52 92 L60 83 L60 79 H44 Z', 'av-shade');
    p1('M30 42 L31 60 C34 72 44 82 52 88 C60 82 70 72 72 60 L74 42 C64 26 40 26 30 42 Z', 'av-skin');
    const eyes = [41, 63].map((x, i) => {
      const s = i ? 1 : -1, cid = id + 'a' + i; el('path', { d: 'M' + (x - 8 * s) + ' 53 L' + (x - 4 * s) + ' 47 L' + (x + 6 * s) + ' 46 L' + (x + 9 * s) + ' 52 L' + (x + 5 * s) + ' 63 L' + (x - 4 * s) + ' 63.5 Z' }, el('clipPath', { id: cid }, svg));
      const g = el('g', { 'clip-path': 'url(#' + cid + ')' }, svg); el('rect', { x: x - 11, y: 40, width: 22, height: 28, class: 'av-white' }, g);
      const iris = el('ellipse', { rx: 5.2, ry: 7.6, class: 'av-cloth' }, g), pup = el('ellipse', { rx: 2.5, ry: 4.4, class: 'av-dot' }, g), hi = el('circle', { r: 1.5, class: 'av-white' }, g), lid = el('rect', { x: x - 11, y: 36, width: 22, class: 'av-skin' }, g);
      const lash = p1('', 'av-line', 3.8), crease = p1('', 'av-line', 1.4), low = p1('M' + (x - 2 * s) + ' 64 L' + (x + 5 * s) + ' 63.4', 'av-line', 1.5);
      return (p) => {
        const y = 45 + 15 * p.lid * 0.86, shut = p.lid > 0.95, X = x + p.gx * 3.2;
        iris.setAttribute('cx', X); iris.setAttribute('cy', 56); pup.setAttribute('cx', X); pup.setAttribute('cy', 56); hi.setAttribute('cx', X - 2); hi.setAttribute('cy', Math.max(53, y + 3)); lid.setAttribute('height', Math.max(0, y - 36));
        g.style.display = low.style.display = shut ? 'none' : '';
        lash.setAttribute('d', shut ? 'M' + (x - 5.5 * s) + ' 57 Q' + (x + s) + ' 62.5 ' + (x + 9 * s) + ' 56 L' + (x + 11 * s) + ' 53' : 'M' + (x - 7 * s) + ' ' + (y + 1.4) + ' L' + (x - 2 * s) + ' ' + (y - 0.8) + ' L' + (x + 7 * s) + ' ' + y + ' L' + (x + 11 * s) + ' ' + (y + 4.5) + ' M' + (x + 8 * s) + ' ' + y + ' L' + (x + 12 * s) + ' ' + (y - 2.6));
        crease.setAttribute('d', shut ? '' : 'M' + (x - 5 * s) + ' ' + (y - 4) + ' L' + (x + 6 * s) + ' ' + (y - 4.4));
      };
    });
    p1('M52 67 L51 70', 'av-line', 1.8);
    const lip = p1('', 'av-line', 2.2), low = p1('', 'av-lip'), hole = el('ellipse', { cx: 52, cy: 77, class: 'av-lip' }, svg);
    p1('M27 60 C17 26 38 8 54 11 C74 8 88 28 77 62 L73 48 L69 53 L66 36 L59 47 L55 31 L46 47 L43 36 L35 53 L33 45 Z', 'av-hair'); p1('M55 31 L46 47 L44.6 40 L49 26 Z', 'av-hair2');
    p1('M27 56 L24 82 L31 72 L32.4 58 Z M77 58 L81 84 L73.4 73 L72 60 Z', 'av-hair'); p1('M42.6 92 Q52 96.5 61.6 91.6', 'av-line', 3.8);
    const brows = [p1('', 'av-line', 2), p1('', 'av-line', 2)];
    return (p) => {
      eyes.forEach((e) => e(p));
      brows.forEach((b, i) => { const s = i ? 1 : -1, x = i ? 63 : 41, v = i ? p.br : p.bl; b.setAttribute('d', 'M' + (x - 6 * s) + ' ' + (37.6 - v * 3 - (v < 0 ? v * 1.4 : 0)) + ' L' + (x + 7 * s) + ' ' + (37 - v * 3.6)); });
      const k = p.curve * 2.4, y = 77; lip.setAttribute('d', 'M46.5 ' + (y - k) + ' Q52 ' + (y + k * 0.7) + ' 58 ' + (y - k - p.skew * 3)); low.setAttribute('d', 'M50 ' + (y + 2.2) + ' H54.6 L52.4 ' + (y + 3.6) + ' Z');
      lip.style.display = low.style.display = p.gape > 0.4 ? 'none' : ''; hole.setAttribute('rx', 3.4 * p.gape); hole.setAttribute('ry', 4.6 * p.gape);
    };
  });
})();
