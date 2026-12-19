import { chromium } from 'playwright-core';
import { execFileSync, spawn } from 'node:child_process';
import { once } from 'node:events';
import { readFileSync } from 'node:fs';
import { setTimeout as delay } from 'node:timers/promises';
import assert from 'node:assert/strict';
import { networkInterfaces } from 'node:os';

assert.deepEqual(Object.keys(networkInterfaces()).sort(), ['drtest', 'lo']);
const dir = process.env.XDG_RUNTIME_DIR;
assert.ok(
  process.env.SWAYSOCK.startsWith(dir + '/sway-ipc.') &&
    process.env.WLR_BACKENDS === 'headless',
);
const host = spawn('script', [
  '-qefc',
  'exec target/debug/deskrelay-lan 10.42.0.1 "$HOME/cert.pem" "$HOME/key.pem"',
  '/dev/null',
]);
const exit = once(host, 'exit');
const command = (line) => host.stdin.write(line + '\n');
let terminal = '';
let transcript = '';
host.stdout.on('data', (b) => {
  terminal += b;
  transcript += b;
});
const until = async (pattern) => {
  for (let i = 0; i < 200; i++) {
    const match = terminal.match(pattern);
    if (match) {
      terminal = terminal.slice(match.index + match[0].length);
      return match;
    }
    if (host.exitCode !== null) break;
    await delay(50);
  }
  throw Error(
    'Host tidak siap ' +
      pattern +
      ' ' +
      terminal.replace(/[a-f0-9]{32,}|[0-9]{6}/gi, '[privat]').slice(-250),
  );
};
const sway = (...args) => JSON.parse(execFileSync('swaymsg', ['-r', ...args]));
const url = 'https://10.42.0.1:8443';
let browser;
try {
  await until(/Output terverifikasi/);
  await until(/Siap ·/);
  assert.equal(sway('-t', 'get_outputs').length, 2);
  const record = JSON.parse(readFileSync(dir + '/deskrelay-output.json'));
  assert.equal(record.name, 'HEADLESS-2');
  const listeners = execFileSync('ss', ['-ltnH', 'sport = :8443'], {
    encoding: 'utf8',
  })
    .trim()
    .split('\n');
  assert.equal(listeners.length, 1);
  assert.match(listeners[0], /10\.42\.0\.1:8443/);
  const verify = (ip) =>
    execFileSync(
      'openssl',
      [
        's_client',
        '-connect',
        '10.42.0.1:8443',
        '-verify_return_error',
        '-CAfile',
        dir + '/ca.pem',
        '-verify_ip',
        ip,
      ],
      { stdio: 'ignore', timeout: 5000 },
    );
  verify('10.42.0.1');
  assert.throws(() => verify('10.42.0.2'));
  console.log('TLS dan bind lulus');
  sway('focus output HEADLESS-2');
  const foot = spawn(
    'foot',
    [
      '-o',
      'colors.background=672048',
      'sh',
      '-c',
      'printf "DeskRelay B 42 Il1 O0"; sleep 300',
    ],
    { stdio: 'ignore' },
  );
  browser = await chromium.launch({
    executablePath: process.env.CHROME_BIN || '/usr/bin/google-chrome',
    args: ['--no-proxy-server'],
  });
  const page = await browser.newPage();
  await page.addInitScript(() => {
    window.states = [];
    addEventListener('DOMContentLoaded', () => {
      const status = document.querySelector('output');
      new MutationObserver(() =>
        window.states.push(status.textContent),
      ).observe(status, { childList: true });
    });
  });
  await page.goto(url);
  const state = async (text) =>
    page
      .waitForFunction(
        (t) => document.querySelector('output').textContent.includes(t),
        text,
        { timeout: 15000 },
      )
      .catch(async () => {
        throw Error(
          text +
            ' gagal, status ' +
            (await page.locator('output').textContent()),
        );
      });
  const request = async (token) => {
    await page.locator('input[type=password]').fill(token);
    await page.locator('form button:first-of-type').click();
  };
  const invite = async () => {
    command('undang');
    const [, code] = await until(/90 detik\) ([0-9]{6})/);
    await request(code);
    await state('Menunggu izin');
    assert.equal(
      await page.evaluate(() => document.querySelector('video').srcObject),
      null,
    );
    return code;
  };
  await invite();
  command('tolak');
  await state('ditolak');
  console.log('Penolakan dan nol media lulus');
  await page.reload();
  const start = async (n) => {
    const code = await invite();
    command('izinkan ' + n);
    await state('Live');
    assert.ok(
      await page.evaluate(() => {
        const waiting = window.states.indexOf('Menunggu izin host');
        const connecting = window.states.indexOf('Menghubungkan…', waiting + 1);
        return (
          waiting >= 0 &&
          connecting > waiting &&
          window.states.slice(connecting + 1).some((s) => s.startsWith('Live'))
        );
      }),
    );
    await until(/Siaran aktif/);
    const stats = await page.evaluate(() => window.stats);
    assert.equal(stats.codec, 'video/H264');
    assert.equal(stats.dtls, 'connected');
    assert.ok(stats.srtp);
    console.log('Media', stats.codec, stats.dtls, stats.srtp);
    assert.equal(
      await page.evaluate(() => {
        const ctx = document.createElement('canvas').getContext('2d');
        ctx.drawImage(
          document.querySelector('video'),
          10,
          10,
          1,
          1,
          0,
          0,
          1,
          1,
        );
        const [r, g, b] = ctx.getImageData(0, 0, 1, 1).data;
        return r > g + 35 && b > g + 15;
      }),
      true,
    );
    return code;
  };
  const closed = async (text) => {
    await state(text);
    assert.ok(
      await page.evaluate(() => !document.querySelector('video').srcObject),
    );
  };
  if (process.env.H4 === 'encoder') {
    await invite();
    command('izinkan 2');
    await closed('Media gagal');
    await until(/Gangguan media/);
    assert.equal(sway('-t', 'get_outputs').length, 2);
    console.log('Gangguan encoder, viewer kosong dan host siap pulih');
  } else {
    const used = await start(2);
    assert.ok(!page.url().includes(used));
    await page.locator('#full').click();
    await page.waitForFunction(() => !!document.fullscreenElement);
    await page.locator('#full').click();
    sway('focus output HEADLESS-1');
    const editor = spawn(
      'foot',
      ['--app-id=dr-test', 'sh', '-c', 'printf "DeskRelay Il1 O0"; sleep 300'],
      { stdio: 'ignore' },
    );
    const findEditor = (node) =>
      node.pid === editor.pid
        ? node
        : [...node.nodes, ...node.floating_nodes].map(findEditor).find(Boolean);
    const tree = () => sway('-t', 'get_tree');
    for (let i = 0; i < 80 && !findEditor(tree()); i++) await delay(50);
    sway(
      '[app_id="dr-test"] floating enable, border normal 2, resize set 640 360, move position 180 180',
    );
    await delay(150);
    const { rect, deco_rect } = findEditor(tree());
    const x = rect.x + 100,
      y = deco_rect.y + Math.floor(deco_rect.height / 2);
    const cursor = (action) => sway('seat seat0 cursor ' + action);
    cursor('set ' + x + ' ' + y);
    await delay(100);
    execFileSync(dir + '/drag', [String(x), String(y)], { timeout: 3000 });
    await delay(100);
    assert.ok(
      findEditor(tree().nodes.find((n) => n.name === 'HEADLESS-2')),
      'Drag editor',
    );
    console.log('Drag editor ke output kedua lulus');
    const mode = () =>
      sway('-t', 'get_outputs').map(({ id, name, rect, current_mode }) => ({
        id,
        name,
        rect,
        current_mode,
      }));
    const initial = mode();
    const position = findEditor(tree()).rect;
    if (process.env.H4) {
      if (process.env.H4 === 'tab') {
        await page.close();
        await until(/Parked/);
        assert.deepEqual(mode(), initial);
        command('stop');
        command('keluar');
        await exit;
        const id = findEditor(tree()).id;
        sway('[con_id=' + id + '] move container to output HEADLESS-1');
        sway('[con_id=' + id + '] focus');
        assert.ok(
          findEditor(tree().nodes.find((n) => n.name === 'HEADLESS-1')).focused,
        );
        console.log('Tab ditutup, Parked dan pemindahan manual lulus');
      }
      if (process.env.H4.startsWith('timeout')) {
        await page.reload();
        await until(/Parked/);
        await delay(119500);
        await until(/Waktu habis/);
        assert.deepEqual(mode(), initial);
        assert.deepEqual(findEditor(tree()).rect, position);
        if (process.env.H4 === 'timeout') await start(3);
        assert.deepEqual(mode(), initial);
        console.log('Timeout 120 s, output dan posisi tetap');
      }
      if (process.env.H4.endsWith('button')) {
        sway('focus output HEADLESS-1');
        const dialog = spawn(
          'target/debug/deskrelay',
          ['recover', '--button'],
          { timeout: 15000, stdio: 'inherit' },
        );
        const result = once(dialog, 'exit');
        const findDialog = (n) =>
          n.app_id?.toLowerCase().includes('zenity')
            ? n
            : [...n.nodes, ...n.floating_nodes].map(findDialog).find(Boolean);
        for (let i = 0; i < 100 && !findDialog(tree()); i++) await delay(50);
        await delay(900);
        const r = findDialog(tree())?.rect;
        assert.ok(r, 'Dialog Zenity');

        execFileSync(
          dir + '/drag',
          [
            String(r.x + Math.floor(r.width * 0.68)),
            String(r.y + r.height - 110),
          ],
          { env: { ...process.env, DR_CLICK: '1' } },
        );
        assert.equal((await result)[0], 0);
      } else
        execFileSync('target/debug/deskrelay', ['recover'], { timeout: 20000 });
      await exit;
      if (!page.isClosed() && process.env.H4 !== 'timeout-button')
        await closed('Akses dicabut');
      assert.ok(findEditor(tree().nodes.find((n) => n.name === 'HEADLESS-1')));
      sway('[app_id="dr-test"] focus');
      assert.ok(findEditor(tree()).focused);
      assert.deepEqual(
        mode().filter((i) => i.name === 'HEADLESS-1'),
        initial.slice(0, 1),
      );
      assert.ok(
        !sway('-t', 'get_outputs').some(
          (i) => i.name === 'HEADLESS-2' && i.active,
        ),
      );
      console.log('Recover aktif, fokus editor dan output awal lulus');
      editor.kill();
    } else {
      const outage = performance.now();
      await page.context().setOffline(true);
      await closed('Terputus');
      await until(/Parked/);
      await delay(Math.max(0, 15000 - (performance.now() - outage)));
      assert.deepEqual(mode(), initial);
      assert.deepEqual(findEditor(tree()).rect, position);
      const ready = performance.now();
      await page.context().setOffline(false);
      await state('Live');
      console.log(
        'Offline simulasi 15 s, frame baru setelah',
        Math.round(performance.now() - ready),
        'ms',
      );
      assert.deepEqual(mode(), initial);
      assert.deepEqual(findEditor(tree()).rect, position);
      editor.kill();
      command('cabut');
      command('stop');
      await closed('Akses dicabut');
      await page.reload();
      await request(used);
      await closed('tidak berlaku');
      console.log('Cabut, reload dan replay lulus');
      await page.reload();
      await start(4);
      await page.evaluate(() => window.endMedia());
      await closed('Terputus');
      await until(/Pengiriman berhenti · disconnected/);
      command('stop');
      command('stop');
      await closed('Sesi berakhir');
      console.log('Stop dua kali saat Parked lulus');
      await page.reload();
      await start(5);
      sway('create_output');
      sway('output HEADLESS-3 mode 1280x720@60Hz');
      sway('output HEADLESS-2 disable');
      await closed('Sumber hilang');
      assert.ok(
        sway('-t', 'get_outputs').some(
          (i) => i.name === 'HEADLESS-3' && i.active,
        ),
      );
      console.log('Sumber hilang, viewer kosong, output lain tetap aktif');
      assert.equal(
        transcript.split(used).length - 1,
        1,
        'Kode hanya boleh tampil sekali pada prompt privat',
      );
      assert.ok(!transcript.includes('a=ice-pwd:'));
    }
  }
  foot.kill();
} finally {
  if (host.exitCode === null) command('keluar');
  if (browser) await browser.close();
  await exit;
}
