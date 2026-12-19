const form = document.querySelector('form');
const code = form.querySelector('input');
const messages = {
  invalid: 'Kode tidak berlaku atau batas percobaan tercapai',
  denied: 'Permintaan ditolak atau kedaluwarsa',
  revoked: 'Akses dicabut',
  expired: 'Sesi berakhir. Minta undangan baru.',
  lost: 'Sumber hilang',
  failed: 'Media gagal',
};
const retry = document.querySelector('#retry');
retry.onclick = () => location.reload();
control.hidden = true;

const remember = form.querySelector('#remember');
const saved = form.querySelector('#saved');
const forget = form.querySelector('#forget');
const generate = () => crypto.subtle.generateKey(
  { name: 'ECDSA', namedCurve: 'P-256' }, false, ['sign', 'verify'],
);
const raw = async (key) => Array.from(new Uint8Array(await crypto.subtle.exportKey('raw', key)));
const sign = async (key, bytes) => Array.from(new Uint8Array(await crypto.subtle.sign(
  { name: 'ECDSA', hash: 'SHA-256' }, key, new Uint8Array(bytes),
)));

function deviceKey(action, key) {
  return new Promise((resolve, reject) => {
    const db = indexedDB.open('deskrelay', 1);
    db.onupgradeneeded = () => db.result.createObjectStore('keys');
    db.onerror = db.onblocked = () => reject();
    db.onsuccess = () => {
      const tx = db.result.transaction('keys', action === 'get' ? 'readonly' : 'readwrite');
      db.result.close();
      tx.onabort = () => reject();
      try {
        const store = tx.objectStore('keys');
        const request = action === 'put' ? store.put(key, 'device') : store[action]('device');
        tx.oncomplete = () => resolve(request.result);
      } catch { reject(); }
    };
  });
}
function unavailable() {
  remember.checked = false;
  remember.disabled = true;
  state.textContent = 'Penyimpanan tidak tersedia. Gunakan kode sekali pakai.';
}
const stored = !form.hasAttribute('data-desktop') ? Promise.resolve(null) : deviceKey('get').then((key) => {
  if (key) saved.hidden = forget.hidden = false;
  return key;
}).catch(unavailable);
forget.onclick = async () => {
  try {
    await deviceKey('delete');
    location.reload();
  } catch { state.textContent = 'Gagal menghapus perangkat di browser.'; }
};

form.onsubmit = async (event) => {
  event.preventDefault();
  form.hidden = true;
  state.textContent = 'Menghubungkan…';
  const returning = event.submitter === saved;
  let invitation = returning ? 'saved' : code.value;
  let device;
  code.value = '';
  let approved = false;
  let finished = false;
  let generation = 0;
  let timer;
  let signal;
  let disconnectedAt;
  let keys;
  let publicKey;

  function clear() {
    generation++;
    clearTimeout(timer);
    signal?.close();
    window.endMedia?.();
    window.stats = undefined;
    control.hidden = true;
    hud.hidden = true;
    panel.open = false;
    revealControls();
  }
  function finish(message) {
    if (finished) return;
    finished = true;
    clear();
    keys = null;
    state.textContent = message;
    retry.hidden = false;
  }
  function interrupt() {
    if (finished) return;
    if (!approved) return finish('Koneksi terputus. Minta undangan baru.');
    clear();
    disconnectedAt ??= Date.now();
    if (Date.now() - disconnectedAt >= 120000) return finish(messages.expired);
    state.textContent = 'Terputus · mencoba kembali…';
    timer = setTimeout(open, 700);
  }
  function open() {
    if (finished) return;
    if (!navigator.onLine) return interrupt();
    const id = ++generation;
    const ws = new WebSocket('wss://' + location.host + '/signal');
    signal = ws;
    const current = () => id === generation && !finished;
    const lost = () => {
      if (current()) interrupt();
    };
    timer = setTimeout(lost, 8000);
    ws.onclose = lost;
    ws.onmessage = async ({ data }) => {
      if (!current()) return;
      if (data === 'remembered') {
        if (!returning && device) deviceKey('put', device).catch(() => {
          alert('Browser gagal menyimpan perangkat. Gunakan kode pada sesi berikutnya.');
        });
        return;
      }
      if (data === 'invalid' && returning)
        return finish('HP belum dikenali atau sesi sibuk. Coba lagi dengan kode baru.');
      if (Object.hasOwn(messages, data)) return finish(messages[data]);
      if (data === 'busy' || data === 'disconnected') return interrupt();
      if (data === 'waiting') {
        clearTimeout(timer);
        state.textContent = 'Menunggu izin host';
        return;
      }
      if (data === 'connecting') {
        approved = true;
        clearTimeout(timer);
        state.textContent = 'Menghubungkan…';
        return;
      }
      try {
        const msg = JSON.parse(data);
        if (msg.challenge) {
          const proof = await sign(keys.privateKey, msg.challenge);
          const identity = device && invitation ? [
            await raw(device.publicKey),
            await sign(device.privateKey, [...msg.challenge, ...publicKey]),
          ] : null;
          if (current()) ws.send(JSON.stringify([invitation, publicKey, proof, identity]));
          invitation = '';
          return;
        }
        window.requestFrame = () => {
          if (current() && ws.readyState === WebSocket.OPEN)
            ws.send('keyframe');
        };
        const answer = await connect(msg.offer, 'Live', lost, () => {
          if (current()) {
            disconnectedAt = undefined;
            control.hidden = false;
          }
        });
        if (current()) ws.send(answer);
      } catch {
        if (current()) finish(messages.failed);
      }
    };
  }
  window.addEventListener('offline', interrupt);
  window.addEventListener('pagehide', () => finish('Sesi ditutup'), {
    once: true,
  });
  try {
    keys = await generate();
    publicKey = await raw(keys.publicKey);
    if (returning) device = await stored;
    else if (remember.checked) device = await stored || await generate();
    open();
  } catch {
    finish('Identitas browser tidak tersedia');
  }
};

const panel = document.querySelector('details');
const jsonField = panel.querySelector('textarea');
jsonField.onclick = () => jsonField.select();
const toggle = document.querySelector('#performance');
const hud = document.querySelector('#hud');
const [fps, rtt, buffer] = hud.querySelectorAll('b');
const restoring = hud.querySelector('span');
let performanceOn = false;
try { performanceOn = localStorage.getItem('viewerPerformance') === 'on'; }
catch { /* Penyimpanan opsional. */ }
toggle.setAttribute('aria-pressed', String(performanceOn));
let latest = {};
const recentFps = [];
function renderPerformance() {
  hud.hidden = !performanceOn || control.hidden || !player.srcObject;
  if (hud.hidden) return;
  restoring.hidden = player.style.visibility !== 'hidden';
  const ms = value => value == null ? '—' : Math.round(value) + ' ms';
  fps.textContent = recentFps.length
    ? String(Math.round(recentFps.reduce((a, b) => a + b, 0) / recentFps.length)) : '—';
  rtt.textContent = ms(latest.rttMs);
  buffer.textContent = ms(latest.bufferMs);
}
toggle.onclick = () => {
  performanceOn = !performanceOn;
  toggle.setAttribute('aria-pressed', String(performanceOn));
  try { localStorage.setItem('viewerPerformance', performanceOn ? 'on' : 'off'); }
  catch { /* Tetap berlaku di tab ini. */ }
  renderPerformance();
  revealControls();
};
window.showMetrics = (sample) => {
  latest = sample;
  // Ratakan lima sampel terakhir agar angka FPS mudah dibaca di HP.
  if (sample.decodeFps == null) recentFps.length = 0;
  else {
    recentFps.push(sample.decodeFps);
    if (recentFps.length > 5) recentFps.shift();
  }
  renderPerformance();
  const value = (key, unit) => sample[key] == null ? 'tidak tersedia' : sample[key] + unit;
  const resolution = sample.width && sample.height ? sample.width + ' × ' + sample.height : 'tidak tersedia';
  panel.querySelector('#metrics').innerText = [
    'Resolusi · ' + resolution,
    'Decode · ' + value('decodeFps', ' fps'),
    'RTT · ' + value('rttMs', ' ms'),
    'Estimasi buffer jitter · ' + value('bufferMs', ' ms'),
    'Latensi kamera · tidak tersedia',
  ].join('\n');
  if (document.activeElement !== jsonField) jsonField.value = JSON.stringify(sample);
};
window.showMetrics(metrics());

// Di layar HP, sentuh video untuk memunculkan tombol lagi.
const footer = document.querySelector('footer');
let hideTimer;
function revealControls() {
  clearTimeout(hideTimer);
  footer.hidden = false;
  if (document.fullscreenElement && !control.hidden && !panel.open) {
    hideTimer = setTimeout(() => { footer.hidden = true; }, 2500);
  }
}
document.addEventListener('fullscreenchange', revealControls);
document.addEventListener('pointerdown', revealControls);
document.addEventListener('keydown', revealControls);
panel.addEventListener('toggle', revealControls);
