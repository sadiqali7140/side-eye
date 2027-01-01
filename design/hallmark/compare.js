/* Sends each control to all four versions. The strip shows version A's state,
   so using one version by hand does not move the others. */
(function () {
  const frames = [...document.querySelectorAll('iframe')];
  let state = { view: 'today', data: 'normal', line: window.DATA.LINES.flirty[0], joke: true, hush: false, bar: 'dark', desk: 'dusk', motion: 'system', week: 6, month: 0, pinned: true, sheet: false, sites: true };
  const send = (act, value) => frames.forEach((f) => f.contentWindow.postMessage({ act, value }, '*'));
  const sync = window.Controls(document.getElementById('controls'), () => state, send);
  const ready = new Set();
  const first = (f) => { ready.add(f); f.contentWindow.postMessage({ act: 'view', value: 'today' }, '*'); };
  /* a frame that finished before this script ran has already said hello to nobody, so ask it again */
  const late = () => frames.forEach((f) => { if (!ready.has(f)) first(f); });
  if (document.readyState === 'complete') late(); else addEventListener('load', late);
  addEventListener('message', (e) => {
    const f = frames.find((x) => x.contentWindow === e.source);
    if (!f || !e.data || !e.data.sideEye) return;
    if (!ready.has(f)) { first(f); return; }
    if (e.data.sideEye === 'a') { state = e.data.state; sync(); }
  });
  /* a phone shows one at a time, all four kept in the same state */
  const box = document.getElementById('switch'), cards = [...document.querySelectorAll('.one')];
  function show(i) {
    cards.forEach((c, n) => c.classList.toggle('is-shown', n === i));
    box.querySelectorAll('button').forEach((b, n) => b.setAttribute('aria-pressed', String(n === i)));
  }
  cards.forEach((c, i) => {
    const b = document.createElement('button');
    b.type = 'button'; b.className = 'chip'; b.textContent = c.querySelector('h2').textContent.replace(/^(.): /, '$1 ');
    b.addEventListener('click', () => show(i));
    box.append(b);
  });
  show(0);
  sync();
})();
