/* Sends each control to all four versions. The strip shows version A's state,
   so using one version by hand does not move the others. */
(function () {
  const frames = [...document.querySelectorAll('iframe')];
  let state = { view: 'today', data: 'normal', line: window.DATA.LINES.flirty[0], joke: true, hush: false, bar: 'dark', desk: 'dusk', motion: 'system', week: 6, month: 0, pinned: true, sheet: false, sites: true };
  const send = (act, value) => frames.forEach((f) => f.contentWindow.postMessage({ act, value }, '*'));
  const sync = window.Controls(document.getElementById('controls'), () => state, send);
  const ready = new Set();
  addEventListener('message', (e) => {
    const f = frames.find((x) => x.contentWindow === e.source);
    if (!f || !e.data || !e.data.sideEye) return;
    if (!ready.has(f)) { ready.add(f); f.contentWindow.postMessage({ act: 'view', value: 'today' }, '*'); return; }
    if (e.data.sideEye === 'a') { state = e.data.state; sync(); }
  });
  sync();
})();
