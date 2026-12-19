import { existsSync, readFileSync, writeFileSync } from "node:fs";
import assert from "node:assert/strict";
import { setTimeout as wait } from "node:timers/promises";

export async function bandwidth(page, hostData) {
  const dir = process.env.DR_LAB;
  assert.ok(existsSync("/proc/sys/net/ipv4/conf/drtest") && dir);
  const start = Date.now();
  const rows = [];
  const capture = async () => {
    const position = await page.evaluate(() => {
      const video = document.querySelector("video");
      if (video.style.visibility === "hidden") return null;
      const canvas = document.createElement("canvas");
      canvas.width = 1280;
      const ctx = canvas.getContext("2d");
      ctx.drawImage(video, 0, 0);
      const row = ctx.getImageData(0, 90, 1280, 1).data;
      const index = row.findIndex((v, i) => i % 4 === 0 && v > 180);
      return index === -1 ? -1 : Math.round(index / 48);
    });
    const frame = Number(readFileSync(dir + "/frame", "utf8"));
    const lag = position == null || position < 0 ? null : (frame - position + 100) % 100;
    const phase = existsSync(dir + "/restored") ? "pulih" : existsSync(dir + "/limited") ? "lambat" : "awal";
    const depth = (await hostData()).depth;
    rows.push({ phase, lag, depth, hidden: position === null });
    console.log("H5", Date.now() - start, phase, frame, lag == null ? position === null ? "hidden" : "?" : frame - lag, depth);
  };
  for (let i = 0; i < 4; i++) {
    await capture();
    await wait(200);
  }
  writeFileSync(dir + "/limit", "");
  while (Date.now() - start < 7200) {
    await capture();
    await wait(200);
  }
  assert.ok(rows.some(r => r.phase === "awal" && r.lag != null && r.lag < 10));
  assert.ok(rows.some(r => r.phase === "lambat" && r.hidden));
  const fresh = rows.find(r => r.phase === "pulih" && r.lag != null);
  assert.ok(fresh && fresh.lag < 10, "Gambar awal setelah pemulihan tertinggal");
  assert.ok(rows.every(r => r.depth <= 2));
}
