import { useEffect, useState, useRef } from "react";
import { createRoot } from "react-dom/client";
import { invoke } from "@tauri-apps/api/core";
import {
  Monitor,
  MonitorUp,
  FolderOpen,
  Power,
  RotateCcw,
  Radio,
  ShieldCheck,
  Settings2,
  Square,
  CircleAlert,
  Cable,
  Check,
  X,
} from "lucide-react";
import { SharePanel } from "./Share";
import "./style.css";

const labels = {
  off: "Belum siaran",
  idle: "Siap mengundang",
  invited: "Undangan aktif",
  waiting: "Permintaan masuk",
  connecting: "Menghubungkan",
  live: "Siaran aktif",
  parked: "Menunggu sambung ulang",
  closing: "Memutus akses",
};
type View = {
  phase: keyof typeof labels;
  monitors: { name: string; width: number; height: number }[];
  ips?: string[];
  gnome: boolean;
  tray: boolean;
  platform?: "windows";
  output?: string;
  url?: string;
  code?: string;
  qr?: string;
  fingerprint?: string;
  serial?: number;
  peer?: string;
  saved?: boolean;
  canRemember?: boolean;
  known?: boolean;
  storageError?: boolean;
  remaining?: number;
  fps?: number;
  dropped?: number;
  depth?: number;
  rssKiB?: number;
};

function hostMetrics(view: View) {
  const data: Record<string, number | string> = {
    version: 1,
    profile: "720p60-x264",
  };
  for (const key of ["fps", "dropped", "depth", "rssKiB"] as const) {
    const value = view[key];
    if (typeof value === "number" && Number.isFinite(value) && value >= 0)
      data[key] = value;
  }
  return data;
}

function App() {
  const [performanceOn, setPerformanceOn] = useState(() => {
    try { return localStorage.getItem("hostPerformance") !== "off"; }
    catch { return true; }
  });
  const [view, set] = useState<View>();
  const [manual, setManual] = useState(false);
  const [files, change] = useState({ ip: "", cert: "", key: "" });
  const [error, report] = useState("");
  const [busy, lock] = useState(false);
  const pending = useRef(false);
  const seq = useRef(0);
  async function run(action: string) {
    const poll = action === "status";
    if (pending.current && poll) return;
    const id = ++seq.current;
    if (!poll) {
      pending.current = true;
      lock(true);
      report("");
    }
    try {
      const next = await invoke<View>("control", {
        action,
        args:
          action === "start"
            ? manual
              ? files
              : { ip: files.ip }
            : { serial: view?.serial },
      });
      if (id !== seq.current) return;
      set(next);
      if (next.ips)
        change((f) => ({
          ...f,
          ip: next.ips!.includes(f.ip) ? f.ip : next.ips![0] || "",
        }));
    } catch (e) {
      if (id === seq.current) {
        report(String(e));
        set(undefined);
      }
    } finally {
      if (!poll) {
        pending.current = false;
        lock(false);
      }
    }
  }
  useEffect(() => {
    run("status");
    const timer = setInterval(
      () => run("status"),
      view?.phase === "off" ? 3000 : 700,
    );
    return () => clearInterval(timer);
  }, [view?.phase]);
  async function pick(field: "cert" | "key") {
    try {
      const path = await invoke<string>("pilih");
      if (path) change((f) => ({ ...f, [field]: path }));
    } catch (e) {
      report(String(e));
    }
  }
  const phase = view?.phase || "off";
  const off = phase === "off";
  const supported = !!view?.monitors.length;
  if (view?.platform === "windows")
    return (
      <>
        <header>
          <strong>
            <MonitorUp />
            DeskRelay
          </strong>
          <button onClick={() => invoke("keluar")}>
            <Power />
            Keluar
          </button>
        </header>
        <main>
          <aside>
            <CircleAlert />
            Monitor kedua belum tersedia di Windows karena butuh driver layar
            virtual (IDD). Kendali Bersama tetap bisa dipakai.
          </aside>
          {error && (
            <aside role="alert">
              <CircleAlert />
              {error}
            </aside>
          )}
          <label>
            IPv4 privat
            <select
              value={files.ip}
              onChange={(e) => change({ ...files, ip: e.target.value })}
            >
              {!files.ip && <option value="">Tidak ada IPv4 privat aktif</option>}
              {view.ips?.map((ip) => (
                <option key={ip}>{ip}</option>
              ))}
            </select>
          </label>
          <SharePanel ip={files.ip} />
        </main>
      </>
    );
  return (
    <>
      <header>
        <strong>
          <MonitorUp />
          DeskRelay
        </strong>
        <button onClick={() => invoke("keluar")}>
          <Power />
          Keluar
        </button>
      </header>
      <main>
        <div className="bar">
          <h1>Monitor kedua</h1>
          <span className={"badge " + phase}>
            {view ? labels[phase] : "Memeriksa host…"}
          </span>
        </div>
        {error && (
          <aside role="alert">
            <CircleAlert />
            {error}
          </aside>
        )}
        {view && !supported && (
          <aside>
            <CircleAlert />
            Monitor tidak terbaca. Pastikan DeskRelay berjalan di GNOME Wayland
            dengan Mutter dan PipeWire, atau di Sway.
          </aside>
        )}
        <div className="grid">
          <div>
            <section>
              <h2>
                <Monitor />
                Monitor aktif{" "}
                {supported && view?.gnome && (
                  <small>GNOME · Eksperimental</small>
                )}
              </h2>
              <div className="screens">
                {view?.monitors.map((m) => (
                  <div
                    key={m.name}
                    className={m.name === view.output ? "remote" : ""}
                  >
                    <div className="screen">
                      {m.name === view.output ? <Radio /> : <Monitor />}
                      {m.name}
                    </div>
                    <small>
                      {m.width} × {m.height}
                    </small>
                  </div>
                ))}
                {!supported && <small>Menunggu monitor</small>}
              </div>
              <p>
                {view?.output
                  ? "Output DeskRelay · " + view.output
                  : "Siaran hanya memakai output virtual DeskRelay."}
              </p>
              <button
                disabled={busy || !supported || !view?.output}
                onClick={() => run("recover")}
              >
                <RotateCcw />
                Pulihkan jendela
              </button>
              {view?.output && (
                <small>
                  {view.gnome
                    ? "Menghentikan siaran dan melepas layar virtual. GNOME mengatur kembali jendela."
                    : "Menghentikan siaran dan memindahkan jendela ke monitor awal."}
                </small>
              )}
            </section>
            <section>
              <h2>
                <Settings2 />
                Pengaturan video
              </h2>
              {["Resolusi", "Target FPS", "Kualitas"].map((key, i) => (
                <label className="row" key={key}>
                  {key}
                  <select disabled>
                    <option>
                      {["1280 × 720", "60 fps", "H.264 · 3 Mbps"][i]}
                    </option>
                  </select>
                </label>
              ))}
              <small>Profil tetap · x264 software</small>
              <button
                className="performance-toggle"
                role="switch"
                aria-label="Performa host"
                aria-checked={performanceOn}
                onClick={() => {
                  setPerformanceOn(!performanceOn);
                  try { localStorage.setItem("hostPerformance", performanceOn ? "off" : "on"); }
                  catch { /* Tetap berlaku selama aplikasi terbuka. */ }
                }}
              >
                Performa host
                <span>{performanceOn ? "Aktif" : "Nonaktif"}</span>
              </button>
              {performanceOn && (
                <div className="performance">
                  {view?.fps == null ? <small>Menunggu data siaran…</small> : <>
                    <div>FPS masuk<b>{view.fps.toFixed(1)}</b></div>
                    <div>Frame dibuang<b>{view.dropped ?? "—"}</b></div>
                    <div>RAM video<b>{view.rssKiB == null ? "—" : Math.round(view.rssKiB / 1024) + " MiB"}</b></div>
                  </>}
                </div>
              )}
              {view && !off && (
                <details className="metrics">
                  <summary>Diagnostik host</summary>
                  <p>
                    1280 × 720 · x264 software
                    <br />
                    {view.fps == null ? "Masukan host tidak tersedia" : `Masukan host ${view.fps.toFixed(1)} fps · ${view.dropped ?? "—"} frame dibuang appsrc`}
                    <br />
                    Antrean raw maksimum teramati ·{" "}
                    {view.depth ?? "tidak tersedia"}
                    <br />
                    RSS proses video ·{" "}
                    {view.rssKiB == null
                      ? "tidak tersedia"
                      : (view.rssKiB / 1024).toFixed(1) + " MiB"}
                  </p>
                  <label>
                    JSON lokal
                    <textarea
                      readOnly
                      onClick={(e) => e.currentTarget.select()}
                      value={JSON.stringify(hostMetrics(view))}
                    />
                  </label>
                </details>
              )}
            </section>
          </div>
          <section className="session">
            <h2>
              <Cable />
              Sesi LAN
            </h2>
            {!view ? (
              <p>Memeriksa sesi…</p>
            ) : off ? (
              <>
                <p>
                  Gunakan jaringan yang sama dengan HP atau laptop kedua. Buka
                  alamat yang muncul di Chrome. Jika diminta, izinkan Ubuntu
                  membuka firewall selama siaran.
                </p>
                <details>
                  <summary>
                    Jaringan dan sertifikat ·{" "}
                    {files.ip || "Tidak ada IP privat"}
                  </summary>
                  <label>
                    IPv4 privat
                    <select
                      value={files.ip}
                      onChange={(e) => change({ ...files, ip: e.target.value })}
                    >
                      {!files.ip && (
                        <option value="">Tidak ada IPv4 privat aktif</option>
                      )}
                      {view.ips?.map((ip) => (
                        <option key={ip}>{ip}</option>
                      ))}
                    </select>
                  </label>
                  <label>
                    Sertifikat
                    <select
                      aria-label="Mode sertifikat"
                      value={manual ? "manual" : "auto"}
                      onChange={(e) => setManual(e.target.value === "manual")}
                    >
                      <option value="auto">Otomatis untuk sesi ini</option>
                      <option value="manual">Gunakan berkas PEM</option>
                    </select>
                  </label>
                  {manual &&
                    (["cert", "key"] as const).map((field, i) => (
                      <div key={field}>
                        <label htmlFor={field}>
                          {i ? "Kunci privat" : "Sertifikat server"}
                        </label>
                        <div className="file">
                          <input
                            id={field}
                            autoComplete="off"
                            placeholder={field + ".pem"}
                            value={files[field]}
                            onChange={(e) =>
                              change({ ...files, [field]: e.target.value })
                            }
                          />
                          <button
                            aria-label={"Pilih " + field}
                            onClick={() => pick(field)}
                          >
                            <FolderOpen />
                          </button>
                        </div>
                      </div>
                    ))}
                </details>
                <small>
                  {manual
                    ? "Pilih sertifikat dan kunci yang sesuai dengan IP ini."
                    : "DeskRelay membuat sertifikat lokal. Chrome dapat meminta konfirmasi di HP atau laptop kedua."}
                </small>
                <button
                  className="primary"
                  disabled={
                    !supported ||
                    busy ||
                    !files.ip ||
                    (manual && (!files.cert || !files.key))
                  }
                  onClick={() => run("start")}
                >
                  <Radio />
                  Mulai siaran
                </button>
              </>
            ) : (
              <>
                {phase === "invited" ? (
                  <div className="invite">
                    {view.qr && (
                      <img
                        width="154"
                        height="154"
                        src={view.qr}
                        alt="QR alamat viewer"
                      />
                    )}
                    <b>{view.url}</b>
                    <p>
                      Buka di Chrome. Masukkan enam angka atau pilih Hubungkan tanpa kode jika HP sudah tersimpan.
                    </p>
                    {view.fingerprint && (
                      <details>
                        <summary>
                          Cek sertifikat jika Chrome memberi peringatan
                        </summary>
                        <small>
                          Cocokkan SHA-256 sertifikat di Chrome. Jika berbeda
                          atau tidak bisa diperiksa, jangan masukkan kode.
                        </small>
                        <samp>{view.fingerprint}</samp>
                      </details>
                    )}
                    <code>{view.code}</code>
                    <small>Berlaku {view.remaining} detik</small>
                  </div>
                ) : phase === "idle" ? (
                  <p>
                    Belum ada penerima. Buat undangan baru untuk menyambungkan
                    perangkat.
                  </p>
                ) : (
                  <>
                    <h3>{view.peer}</h3>
                    {phase === "waiting" ? (
                      <>
                        <p>
                          {view.known ? "HP tersimpan meminta akses." : "Izinkan perangkat ini melihat monitor virtual?"}
                          Cocokkan alamat sebelum memberi akses.
                        </p>
                        {view.canRemember && (
                          <button disabled={busy} onClick={() => run("simpan")}>
                            {view.saved ? "Izinkan dan ganti HP tersimpan" : "Izinkan dan ingat HP"}
                          </button>
                        )}
                        <div className="file">
                          <button disabled={busy} onClick={() => run("tolak")}>
                            <X />
                            Tolak
                          </button>
                          <button
                            className="primary"
                            disabled={busy}
                            onClick={() => run("izinkan")}
                          >
                            <Check />
                            Izinkan
                          </button>
                        </div>
                      </>
                    ) : (
                      <p>
                        {phase === "parked"
                          ? "Pulihkan jaringan dan biarkan tab yang sama terbuka. Sambung ulang otomatis tersisa " +
                            view.remaining +
                            " detik."
                          : phase === "live"
                            ? "Transport media aktif. Periksa tampilan di browser penerima."
                            : "Menunggu perubahan koneksi…"}
                      </p>
                    )}
                  </>
                )}
                {view.storageError && <p role="alert">Gagal mengubah data HP di disk. Periksa izin penyimpanan.</p>}
                {view.saved && ["idle", "invited"].includes(phase) && (
                  <button disabled={busy} onClick={() => run("lupakan")}>Lupakan HP</button>
                )}
                {["idle", "invited"].includes(phase) ? (
                  <button disabled={busy} onClick={() => run("undang")}>
                    Buat kode baru
                  </button>
                ) : (
                  phase !== "waiting" && (
                    <button disabled={busy} onClick={() => run("cabut")}>
                      Cabut akses
                    </button>
                  )
                )}
                <button
                  className="stop"
                  disabled={busy}
                  onClick={() => run("stop")}
                >
                  <Square />
                  Hentikan siaran
                </button>
              </>
            )}
            <footer>
              <ShieldCheck />
              {view?.gnome
                ? "Hentikan siaran mempertahankan layar. Keluar melepas layar virtual GNOME."
                : "Stop dan keluar mempertahankan output virtual."}
            </footer>
          </section>
        </div>
        <SharePanel ip={files.ip} />
        <small>
          {view?.tray ? "Tray aktif" : "Tray tidak terdeteksi saat mulai"} ·
          Menutup jendela akan menghentikan siaran.
        </small>
      </main>
    </>
  );
}
createRoot(document.getElementById("root")!).render(<App />);
