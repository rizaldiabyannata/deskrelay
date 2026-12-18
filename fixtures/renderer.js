'use strict';

function paint(ctx, label, seed, state, measure) {
  ctx.fillStyle = label === 'A' ? '#083e56' : '#672048';
  ctx.fillRect(0, 0, 1280, 720);
  ctx.fillStyle = 'white';
  ctx.font = 'bold 260px monospace';
  ctx.fillText(label, 64, 304);
  ctx.font = 'bold 84px monospace';
  ctx.fillText(label === 'A' ? 'FISIK' : 'VIRTUAL', 64, 422);
  ctx.font = '48px monospace';
  ctx.fillText('Frame ' + state.number, 64, 525);
  for (const size of [10, 12, 14, 16]) {
    ctx.font = size + 'px monospace';
    ctx.fillText(size + ' px   Il1 O0  DeskRelay   seed ' + seed + '   ' + state.code, 64, 580 + (size - 10) * 16);
  }
  if (measure) {
    ctx.fillStyle = state.flash ? 'white' : 'black';
    ctx.fillRect(720, 100, 480, 480);
  }
}

function setup() {
  const a = document.querySelector('canvas').getContext('2d');
  const seed = document.querySelector('input[type=number]');
  const measure = document.querySelector('input[type=checkbox]');
  const status = document.querySelector('output');
  let second, animation;
  paint(a, 'A', 42, frame(42, 0), false);
  document.querySelector('button').onclick = () => {
    if (!seed.reportValidity()) return;
    if (!second || second.closed) second = window.open('', '_blank', 'popup,width=1280,height=720');
    if (!second) {
      status.textContent = 'Izinkan pop-up lokal untuk membuka pola B.';
      return;
    }
    cancelAnimationFrame(animation);
    const doc = second.document;
    doc.title = 'DeskRelay · Pola B';
    doc.head.append(document.querySelector('style').cloneNode(true));
    const canvas = a.canvas.cloneNode();
    canvas.setAttribute('aria-label', 'Pola B virtual');
    doc.body.replaceChildren(canvas);
    const b = canvas.getContext('2d');
    const value = seed.valueAsNumber;
    const start = performance.now();
    status.textContent = 'Pindahkan B ke output virtual. Biarkan kedua jendela terlihat.';
    function tick(now) {
      if (second.closed) {
        status.textContent = 'Pola B ditutup. Pengukuran berhenti.';
        return;
      }
      const state = frame(value, Math.max(0, now - start));
      paint(a, 'A', value, state, measure.checked);
      paint(b, 'B', value, state, measure.checked);
      animation = requestAnimationFrame(tick);
    }
    tick(start);
  };
}

if (typeof module !== 'undefined') module.exports = paint;
else setup();
