import assert from 'node:assert/strict';

export async function verify(page, input) {
  const stats = () => page.evaluate(() => window.stats);
  const first = await stats();
  assert.equal(first.codec, 'video/H264');
  assert.deepEqual([first.width, first.height], [1280, 720]);
  console.log('Decode', first);

  // Periksa gerak balok dan warna latar B di memori saja.
  const fps = await page.evaluate(async () => {
    const video = document.querySelector('video');
    const canvas = document.createElement('canvas');
    canvas.width = 1280;
    canvas.height = 200;
    const ctx = canvas.getContext('2d', { willReadFrequently: true });
    const start = performance.now();
    const initial = window.stats.decoded;
    const positions = new Set();
    for (let n = 0; n < 12; n++) {
      ctx.drawImage(video, 0, 0);
      const [r, g, b] = ctx.getImageData(1200, 190, 1, 1).data;
      if (!(r > g + 35 && b > g + 15)) throw Error('Latar B tidak cocok');
      const pixels = ctx.getImageData(0, 40, 1280, 150).data;
      const index = pixels.findIndex((value, i) => i % 4 === 1 && value > 150);
      if (index >= 0) positions.add(Math.floor(index / 4) % 1280);
      await new Promise((resolve) => setTimeout(resolve, 200));
    }
    if (positions.size < 3) throw Error('Pola tidak bergerak');
    return (
      ((window.stats.decoded - initial) * 1000) / (performance.now() - start)
    );
  });
  console.log('Sampel fps decode', fps.toFixed(1));
  const before = await stats();
  await page.evaluate(() => {
    const video = document.querySelector('video');
    window.covered = false;
    window.realRequest = window.requestFrame;
    window.requestFrame = () => setTimeout(window.realRequest, 600);
    new MutationObserver(() => {
      if (video.style.visibility === 'hidden') window.covered = true;
    }).observe(video, { attributes: true, attributeFilter: ['style'] });
  });
  input.write('stall\n');
  await page.waitForFunction(
    (old) =>
      window.stats.requests > old.requests &&
      window.stats.keys > old.keys &&
      window.stats.decoded > old.decoded + 5,
    before,
    { timeout: 8000 },
  );
  assert.equal(await page.evaluate(() => window.covered), false);
  console.log('Jeda singkat tanpa kedipan');
  const recovered = await stats();
  await page.evaluate(() => { window.requestFrame = () => {}; });
  input.write('stall\n');
  await page.waitForFunction(() => window.covered, null, { timeout: 5000 });
  const attempts = (await stats()).requests - recovered.requests;
  assert.ok(attempts >= 1 && attempts <= 3);
  await page.evaluate(() => {
    window.requestFrame = window.realRequest;
    return window.requestFrame();
  });
  await page.waitForFunction(
    (old) => window.stats.keys > old.keys &&
      document.querySelector('video').style.visibility === 'visible',
    recovered,
    { timeout: 8000 },
  );
  console.log('Pemulihan', before, await stats());
  const resolution = () => page.evaluate(() => [screen.width, screen.height]);
  for (const [width, height] of [
    [960, 720],
    [1280, 720],
  ]) {
    await page.setViewportSize({ width, height });
    const initial = await resolution();
    for (const full of [true, false]) {
      await page.locator('button').click();
      await page.waitForFunction(
        (expected) => !!document.fullscreenElement === expected,
        full,
        { timeout: 3000 },
      );
      const box = await page.locator('video').boundingBox();
      assert.deepEqual(box, {
        x: 0,
        y: (height - (width * 9) / 16) / 2,
        width,
        height: (width * 9) / 16,
      });
      assert.deepEqual(await resolution(), initial);
      assert.ok(await page.locator('video').isVisible());
      console.log({ full, box });
    }
  }
}
