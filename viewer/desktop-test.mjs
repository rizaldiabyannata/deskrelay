import { createServer } from "node:net";
import { chromium } from "playwright-core";
import { spawn, execFileSync } from "node:child_process";
import { networkInterfaces } from "node:os";
import { createInterface } from "node:readline";
import { existsSync } from "node:fs";
import assert from "node:assert/strict";
import { once } from "node:events";
const dir = process.env.XDG_RUNTIME_DIR;
assert.deepEqual(Object.keys(networkInterfaces()).sort(), ["drtest", "lo"]);
assert.equal(process.env.WLR_BACKENDS, "headless");
const gnome = process.env.H4 === "gnome";
if (gnome) assert.equal(process.env.WAYLAND_DISPLAY, "wayland-test");
else assert.ok(process.env.SWAYSOCK.startsWith(dir + "/sway-ipc."));
execFileSync("bash", ["scripts/desktop-install.sh", "--built"]);
const base = dir + "/.local/share/deskrelay";
execFileSync("install", ["desktop/target/debug/examples/lab", base + "/lab"]);
const server = createServer();
server.listen(dir + "/lab.sock");
await once(server, "listening");
const connected = once(server, "connection");
const host = spawn(base + "/lab", [], {
  stdio: ["pipe", "ignore", "inherit"],
  cwd: dir,
  env: {
    ...process.env,
    PATH: base + ":/usr/bin:/bin",
    GST_PLUGIN_PATH: base + "/gst",
  },
});
const [input] = await connected;
server.close();
const lines = createInterface({ input })[Symbol.asyncIterator]();
let browser, pattern;
try {
  browser = await chromium.launch({
    executablePath: process.env.CHROME_BIN || "/usr/bin/google-chrome",
    args: ["--no-proxy-server"],
  });
  const ui = await browser.newPage({ viewport: { width: 1000, height: 730 } });
  await ui.exposeFunction("bridge", async (cmd, req) => {
    // Panel Kendali Bersama (F16) diuji di desktop/src/share.rs, bukan di lab siaran.
    if (cmd === "share") return { phase: "off", found: [] };
    assert.equal(cmd, "control");
    host.stdin.write(JSON.stringify(req) + "\n");
    const { value } = await lines.next();
    const reply = JSON.parse(value);
    if (req.action !== "status")
      console.log(req.action, reply.error || reply.state.phase);
    if (reply.error) throw Error(reply.error);
    return { ...reply.state, token: "fake", hostname: "lab", app: "lab", image: "dummy", extra: 42 };
  });
  await ui.addInitScript(() => {
    window.__TAURI_INTERNALS__ = {
      invoke: (...args) => window.bridge(...args),
    };
  });
  await ui.route("https://desktop.test/**", (route) => {
    const path = new URL(route.request().url()).pathname;
    if (path !== "/" && !path.startsWith("/assets/")) return route.abort();
    return route.fulfill({
      path: "desktop/dist" + (path === "/" ? "/index.html" : path),
    });
  });
  await ui.goto("https://desktop.test/");
  const click = (name) => ui.getByRole("button", { name, exact: true }).click();
  const phase = (name) =>
    ui.locator(".badge").filter({ hasText: name }).waitFor();
  await phase("Belum siaran");
  if (!gnome) {
    await ui.getByText(/Jaringan dan sertifikat/).click();
    await ui.getByLabel("Mode sertifikat").selectOption("manual");
    await ui.locator("#cert").fill(dir + "/ca.pem");
    await ui.locator("#key").fill(dir + "/key.pem");
    await click("Mulai siaran");
    await ui.getByRole("alert").waitFor();
    assert.ok(!existsSync(dir + "/deskrelay-output.json"));
    await ui.waitForFunction(
      () => document.querySelectorAll(".screen").length === 1,
    );
    await ui.locator("details:not([open]) summary").click();
    await ui.locator("#cert").fill(dir + "/cert.pem");
  }
  await click("Mulai siaran");
  await phase("Undangan aktif");
  if (gnome) {
    await ui.getByText("GNOME · Eksperimental").waitFor();
    pattern = spawn("python3", ["scripts/h3/gnome-pattern.py"], {
      stdio: "inherit",
    });
  }
  assert.ok(await ui.locator("img").evaluate((i) => i.naturalWidth > 0));
  const viewer = await browser.newPage();
  if (gnome) {
    const { connect } = await import("node:tls");
    // Periksa identitas sertifikat lab sebelum menguji dialog Chrome.
    const socket = connect({
      host: "10.42.0.1",
      port: 8443,
      rejectUnauthorized: false,
    });
    await once(socket, "secureConnect");
    const cert = socket.getPeerCertificate();
    socket.end();
    assert.equal(cert.fingerprint256, await ui.locator("samp").textContent());
    assert.equal(cert.subjectaltname, "IP Address:10.42.0.1");
    assert.ok(
      !(await import("node:fs"))
        .readdirSync(dir)
        .some((n) => n.startsWith("deskrelay-tls-")),
    );
    await assert.rejects(
      viewer.goto("https://10.42.0.1:8443"),
      /ERR_CERT_AUTHORITY_INVALID/,
    );
    await viewer.locator("#details-button").click({ timeout: 5000 });
    await viewer.locator("#proceed-link").click({ timeout: 5000 });
    await viewer.locator("form").waitFor();
    console.log("TLS otomatis, sidik jari dan konfirmasi Chrome lulus");
  } else await viewer.goto("https://10.42.0.1:8443");
  const request = async () => {
    const code = await ui.locator("code").textContent();
    assert.ok(/^[0-9]{6}$/.test(code));
    await viewer.locator("input[type=password]").fill(code);
    await viewer.locator("form button:first-of-type").click();
    await phase("Permintaan masuk");
    assert.equal(await ui.locator("code").count(), 0);
    assert.equal(
      await viewer.locator("video").evaluate((v) => v.srcObject),
      null,
    );
  };
  await request();
  await click("Tolak");
  await viewer.getByText(/ditolak/).waitFor();
  await viewer.reload();
  await click("Buat kode baru");
  await viewer.locator("#remember").check();
  await request();
  await click("Izinkan dan ingat HP");
  await phase("Siaran aktif");
  const live = () =>
    viewer.locator("output").filter({ hasText: "Live" }).waitFor();
  await live();
  const verifyVirtual = async () => {
    if (!gnome) return;
    await viewer.waitForFunction(() => {
      const video = document.querySelector("video");
      const ctx = document.createElement("canvas").getContext("2d");
      ctx.drawImage(video, 0, 0, 1, 1);
      const [r, g, b] = ctx.getImageData(0, 0, 1, 1).data;
      return (
        video.videoWidth === 1280 &&
        video.videoHeight === 720 &&
        g > 180 &&
        r < 70 &&
        b < 80
      );
    });
    console.log("Layar virtual hijau 720p lulus");
  };
  await verifyVirtual();
  const hostToggle = ui.getByRole("switch", { name: "Performa host" });
  await ui.locator(".performance b").first().filter({hasText: /[0-9]/}).waitFor();
  await hostToggle.click();
  assert.equal(await ui.locator(".performance").count(), 0);
  await hostToggle.click();
  await phase("Siaran aktif");
  await ui.getByText("Diagnostik host").click();
  const hostData = async () => JSON.parse(await ui.locator(".metrics textarea").inputValue());
  const sample = await hostData();
  assert.deepEqual(Object.keys(sample).sort(), ["depth", "dropped", "fps", "profile", "rssKiB", "version"]);
  assert.ok(sample.depth <= 2 && sample.rssKiB > 0);
  await ui.getByText("Diagnostik host").click();
  await viewer.setViewportSize({width: 390, height: 844});
  const hud = viewer.locator("#hud");
  const toggle = viewer.locator("#performance");
  assert.equal(await hud.isVisible(), false);
  await toggle.click();
  await hud.waitFor();
  await hud.locator("b").first().filter({hasText: /[0-9]/}).waitFor();
  assert.equal(await toggle.getAttribute("aria-pressed"), "true");
  assert.deepEqual(await viewer.evaluate(() => {
    window.showMetrics({version: 1});
    return Array.from(document.querySelectorAll("#hud b"), node => node.textContent);
  }), ["—", "—", "—"]);
  await viewer.waitForFunction(() => document.querySelector("#hud b").textContent !== "—");
  await toggle.click();
  assert.equal(await hud.isVisible(), false);
  await toggle.click();
  await viewer.getByText("Diagnostik", { exact: true }).click();
  await viewer.getByText(/Latensi kamera · tidak tersedia/).waitFor();
  await viewer.waitForFunction(() => JSON.parse(document.querySelector("textarea").value).decodeFps > 0);
  assert.equal(await viewer.evaluate(() => document.documentElement.scrollWidth), 390);
  await viewer.getByText("Diagnostik", { exact: true }).click();
  await viewer.setViewportSize({width: 844, height: 390});
  await viewer.locator("#full").click();
  await viewer.locator("footer").waitFor({state: "hidden", timeout: 6000});
  assert.ok(await hud.isVisible());
  assert.equal(await viewer.evaluate(() => document.documentElement.scrollWidth), 844);
  await viewer.locator("video").click();
  await viewer.locator("#full").click();
  await viewer.waitForFunction(() => !document.fullscreenElement);
  console.log("QR, tolak, izin, layar penuh, video dan diagnostik lulus");
  if (process.env.H5 === "bandwidth") {
    const { bandwidth } = await import("./bandwidth.mjs");
    await bandwidth(viewer, hostData);
  }
  await viewer.context().setOffline(true);
  await phase("Menunggu sambung ulang");
  await hud.waitFor({state:"hidden"});
  await viewer.context().setOffline(false);
  await hud.waitFor();
  await live();
  await verifyVirtual();
  await phase("Siaran aktif");
  {
    await click("Hentikan siaran");
    await phase("Belum siaran");
    await click("Mulai siaran");
    await phase("Undangan aktif");
    try {
      await viewer.reload();
    } catch (error) {
      assert.ok(gnome && /ERR_CERT_AUTHORITY_INVALID/.test(error.message));
      await viewer.locator("#details-button").click({ timeout: 5000 });
      await viewer.locator("#proceed-link").click({ timeout: 5000 });
    }
    await viewer.locator("#saved").click();
    await phase("Permintaan masuk");
    await ui.getByText(/HP tersimpan meminta akses/).waitFor();
    assert.equal(await hud.isVisible(), false);
    assert.equal(await viewer.locator("video").evaluate(v => v.srcObject), null);
    await click("Izinkan");
    await live();
    await phase("Siaran aktif");
    await hud.waitFor();
    console.log("Indikator host, HP, fullscreen dan preferensi lulus");
    console.log("Sesi kedua tanpa kode, izin tetap wajib, lulus");
  }
  await click("Cabut akses");
  await phase("Siap mengundang");
  await viewer.getByText(/Akses dicabut/).waitFor();
  {
    await click("Buat kode baru");
    await viewer.reload();
    await viewer.locator("#saved").click();
    await viewer.getByText(/HP belum dikenali/).waitFor();
    await phase("Undangan aktif");
    await viewer.reload();
    await viewer.locator("#forget").click();
    await viewer.waitForFunction(() => document.querySelector("#saved").hidden);
    console.log("Perangkat dicabut tidak dapat kembali tanpa kode");
  }
  await click("Hentikan siaran");
  await phase("Belum siaran");
  assert.equal(await ui.locator(".screen").count(), 2);
  assert.equal(existsSync(dir + "/deskrelay-output.json"), !gnome);
  await click("Pulihkan jendela");
  await ui.waitForFunction(
    () => document.querySelectorAll(".screen").length === 1,
  );
  assert.ok(!existsSync(dir + "/deskrelay-output.json"));
  if (gnome) {
    const [status] =
      pattern.exitCode === null
        ? await once(pattern, "exit", { signal: AbortSignal.timeout(6000) })
        : [pattern.exitCode];
    assert.equal(status, 0, "Jendela uji tidak kembali ke monitor utama");
  }
  console.log("Sambung ulang, cabut, stop dan pemulihan lulus");
} finally {
  pattern?.kill();
  await browser?.close();
  host.stdin.end();
  if (host.exitCode === null) await once(host, "exit");
}
