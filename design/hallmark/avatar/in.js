/* Puts the chosen face where each version had its large eye, and her own eye in the taskbar.
   The versions themselves are not changed. */
(function () {
  const asked = new URLSearchParams(location.hash.slice(1)).get('face'), FACE = window.FACES[asked] ? asked : window.CECE || 'fringe', V = window.VERSION, Eye = window.Eye, Avatar = window.Avatar, S = () => V.kit.S;
  /* size of the old eye to size of the face, for each version */
  const SIZE = {
    a: (n) => (n >= 90 ? 116 : n >= 70 ? 96 : n >= 60 ? 68 : 58), b: (n) => (n >= 44 ? 92 : n >= 40 ? 84 : n >= 30 ? 68 : 42),
    c: (n) => (n >= 70 ? 104 : n >= 60 ? 92 : n >= 50 ? 64 : 50), d: (n) => (n >= 44 ? 56 : 48)
  }[V.id];
  /* Behaved is unimpressed, Flirty smirks, and Feral is the one she enjoys */
  function look(m) {
    if (m.pose === 'dead') return 'alarmed';
    if (m.pose === 'hush') return 'asleep';
    if (m.pose === 'away') return 'bored';
    if (S().data === 'first') return 'pleased';
    if (S().data === 'nothing') return 'flat';
    return { behaved: 'flat', flirty: 'smirk', feral: 'pleased' }[S().level];
  }
  function face(size, m) {
    const to = look(m), arrives = m.glance && m.pose === 'you', s = Avatar.make(FACE, SIZE(size), arrives ? 'bored' : to, true);
    if (arrives) setTimeout(() => Avatar.set(s, to, 320), 180);
    return s;
  }
  Object.defineProperty(V.kit, 'eye', { get: () => face, set() {} });
  /* B's card had no eye when there was no list to hide behind. A broken recorder is exactly when she should show up. */
  if (V.id === 'b') {
    const card = V.card;
    V.card = (x) => { const out = card(x); if (x.plain) out.splice(1, 0, V.kit.h('div', { class: 'whole' }, face(40, x.m))); return out; };
  }
  if (window.FACES[FACE].link === 'Her own eye') V.eye = window.TRAY_EYES(FACE);
  const set = Eye.setReduced;
  Eye.setReduced = (f) => { set(f); Avatar.setReduced(f); };
})();
