import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Mouse, Search, Check, X, Square, CircleAlert, KeyRound } from "lucide-react";

type Edge = "left" | "right" | "top" | "bottom";
const edges: Record<Edge, string> = { left: "kiri", right: "kanan", top: "atas", bottom: "bawah" };
const labels = {
  off: "Belum aktif",
  preparing: "Membuka port",
  offering: "Kode aktif",
  searching: "Mencari PC",
  found: "Pilih PC",
  joining: "Menghubungkan",
  approving: "Menunggu persetujuan",
  active: "Terhubung",
};
// Memakai warna badge panel siaran.
const badge: Record<keyof typeof labels, string> = {
  off: "off",
  preparing: "connecting",
  offering: "invited",
  searching: "connecting",
  found: "idle",
  joining: "connecting",
  approving: "waiting",
  active: "live",
};
type Found = { name: string; addr: string };
type ShareView = {
  phase: keyof typeof labels;
  code?: string | null;
  remaining?: number | null;
  found: Found[];
  peer?: string | null;
  edge?: Edge | null;
  local?: boolean | null;
  remote?: boolean | null;
  message?: string | null;
};

export function SharePanel({ ip }: { ip: string }) {
  const [view, set] = useState<ShareView>();
  const [error, report] = useState("");
  const [edge, pickEdge] = useState<Edge>("right");
  const [target, pickTarget] = useState("");
  const [code, type] = useState("");
  const [busy, lock] = useState(false);
  const seq = useRef(0);

  async function run(action: string, args: object = {}) {
    const poll = action === "status";
    const id = ++seq.current;
    if (!poll) {
      lock(true);
      report("");
    }
    try {
      const next = await invoke<ShareView>("share", { action, args });
      if (id !== seq.current) return;
      set(next);
      if (next.found.length && !next.found.some((f) => f.addr === target))
        pickTarget(next.found[0].addr);
    } catch (e) {
      if (id === seq.current) report(String(e));
    } finally {
      if (!poll) lock(false);
    }
  }
  useEffect(() => {
    run("status");
    const timer = setInterval(() => run("status"), view?.phase === "off" ? 3000 : 700);
    return () => clearInterval(timer);
  }, [view?.phase]);

  const phase = view?.phase || "off";
  const peer = view?.peer || "PC lain";
  return (
    <section className="share">
      <div className="bar">
        <h2>
          <Mouse />
          Kendali Bersama <small>Eksperimental · F16</small>
        </h2>
        <span className={"badge " + badge[phase]}>{view ? labels[phase] : "Memeriksa…"}</span>
      </div>
      {(error || view?.message) && (
        <aside role="alert">
          <CircleAlert />
          {error || view?.message}
        </aside>
      )}

      {(phase === "off" || phase === "found") && (
        <>
          <p>
            Satu mouse dan keyboard untuk dua PC di Wi-Fi yang sama. Tawarkan kode di PC utama, lalu
            cari dan ketik kode itu di PC kedua.
          </p>
          <label className="row">
            PC lain berada di sisi
            <select value={edge} onChange={(e) => pickEdge(e.target.value as Edge)}>
              {(Object.keys(edges) as Edge[]).map((e) => (
                <option key={e} value={e}>
                  {edges[e]} layar ini
                </option>
              ))}
            </select>
          </label>
          <div className="actions">
            <button disabled={busy || !ip} onClick={() => run("offer", { ip, edge })}>
              <KeyRound />
              Tawarkan kode
            </button>
            <button disabled={busy || !ip} onClick={() => run("search", { ip })}>
              <Search />
              Cari PC
            </button>
          </div>
          <small>
            {ip ? "LAN " + ip + " · " : "Tidak ada IP privat · "}
            Jika firewalld aktif, Ubuntu meminta izin admin untuk membuka port 8444 hanya bagi LAN ini
            selama pairing dan sesi.
          </small>
        </>
      )}

      {phase === "found" && view && (
        <fieldset>
          <legend>PC yang menawarkan kode</legend>
          {view.found.map((f) => (
            <label key={f.addr} className="row">
              <input
                type="radio"
                name="peer"
                checked={target === f.addr}
                onChange={() => pickTarget(f.addr)}
              />
              {f.name} <small>{f.addr.split(":")[0]}</small>
            </label>
          ))}
          <label className="row">
            Kode 6 angka
            <input
              inputMode="numeric"
              autoComplete="off"
              maxLength={6}
              value={code}
              onChange={(e) => type(e.target.value.replace(/\D/g, ""))}
            />
          </label>
          <button
            disabled={busy || code.length !== 6 || !target}
            onClick={() => {
              run("join", { addr: target, code });
              type("");
            }}
          >
            <Check />
            Hubungkan
          </button>
        </fieldset>
      )}

      {phase === "offering" && view?.code && (
        <>
          <p className="code" aria-label="Kode pairing">
            {view.code}
          </p>
          <p>
            Di PC lain, pilih Cari PC lalu ketik kode ini. Berlaku {view.remaining ?? 0} detik dan
            tetap butuh persetujuan di kedua PC.
          </p>
        </>
      )}

      {(phase === "preparing" || phase === "searching" || phase === "joining") && (
        <p>
          {phase === "preparing"
            ? "Membuka port 8444 untuk LAN ini. Setujui dialog izin Ubuntu jika muncul."
            : phase === "searching"
              ? "Mencari PC dengan kode aktif selama 2 detik…"
              : "Memeriksa kode dengan PC terpilih…"}
        </p>
      )}

      {phase === "approving" && view && (
        <>
          <p>
            Pasangkan dengan <b>{peer}</b>? PC itu berada di sisi {edges[view.edge || "right"]} layar
            ini. Setelah disetujui di kedua PC, mouse dapat berpindah lewat tepi tersebut.
          </p>
          {view.local == null ? (
            <div className="actions">
              <button disabled={busy} onClick={() => run("decide", { ok: true })}>
                <Check />
                Izinkan
              </button>
              <button className="stop" disabled={busy} onClick={() => run("decide", { ok: false })}>
                <X />
                Tolak
              </button>
            </div>
          ) : (
            <small>Menunggu persetujuan di {peer}…</small>
          )}
        </>
      )}

      {phase === "active" && view && (
        <p>
          Terhubung dengan <b>{peer}</b> di sisi {edges[view.edge || "right"]}. Hotkey darurat
          untuk mengembalikan input: Ctrl + Shift + Alt + Super. Di GNOME, dorong kursor melewati tepi
          itu setelah dua dialog izin disetujui. Desktop lain belum mengalirkan input.
        </p>
      )}

      {phase !== "off" && phase !== "found" && (
        <button className="stop" disabled={busy} onClick={() => run("close")}>
          <Square />
          {phase === "active" || phase === "approving" ? "Putuskan" : "Batalkan"}
        </button>
      )}
    </section>
  );
}
