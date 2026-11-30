import { useEffect, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { invoke } from "@tauri-apps/api/core";
import { Activity, HardDrive, Disc3, ShieldCheck, FolderOpen, RefreshCw, Cpu, Info, AlertTriangle, CheckCircle2 } from "lucide-react";

type Host = { os: string; arch: string; firmware: string; app_version: string };
type Disk = { name: string; model: string; size: string; partition_table: string; removable: boolean };
type IsoReport = { file_name: string; size: string; iso9660: boolean; volume_label: string; el_torito: boolean; boot_platforms: string[]; notes: string[] };

export default function App() {
  const [host, setHost] = useState<Host | null>(null);
  const [disks, setDisks] = useState<Disk[]>([]);
  const [iso, setIso] = useState<IsoReport | null>(null);
  const [isoPath, setIsoPath] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [tab, setTab] = useState<"overview" | "iso" | "disks">("overview");

  async function refresh() {
    setBusy(true); setError("");
    try {
      const [h, d] = await Promise.all([invoke<Host>("get_host_info"), invoke<Disk[]>("list_disks")]);
      setHost(h); setDisks(d);
    } catch (e) { setError(String(e)); }
    finally { setBusy(false); }
  }
  async function chooseIso() {
    const selected = await open({ multiple: false, filters: [{ name: "ISO image", extensions: ["iso"] }] });
    if (!selected || Array.isArray(selected)) return;
    setIsoPath(selected); setBusy(true); setError("");
    try { setIso(await invoke<IsoReport>("inspect_iso", { path: selected })); setTab("iso"); }
    catch (e) { setError(String(e)); setIso(null); }
    finally { setBusy(false); }
  }
  useEffect(() => { refresh(); }, []);

  return <div className="shell">
    <aside className="sidebar">
      <div className="brand"><div className="brand-icon">MT</div><div><b>MT BOOT MANAGER</b><small>UNIVERSAL ISO TOOL</small></div></div>
      <div className="nav-label">WORKSPACE</div>
      <button className={tab==="overview"?"nav active":"nav"} onClick={()=>setTab("overview")}><Activity size={18}/> Overview</button>
      <button className={tab==="iso"?"nav active":"nav"} onClick={()=>setTab("iso")}><Disc3 size={18}/> ISO Inspector</button>
      <button className={tab==="disks"?"nav active":"nav"} onClick={()=>setTab("disks")}><HardDrive size={18}/> Disk Manager</button>
      <div className="side-bottom"><ShieldCheck size={17}/><span>Read-only safety mode</span><i/></div>
    </aside>
    <main className="main">
      <header><div><span className="eyebrow">UNIVERSAL OS DEPLOYMENT</span><h1>{tab==="overview"?"Overview":tab==="iso"?"ISO Inspector":"Disk Manager"}</h1></div>
        <button className="refresh" onClick={refresh} disabled={busy}><RefreshCw size={16}/> Refresh</button>
      </header>
      {error && <div className="error"><AlertTriangle size={18}/>{error}</div>}
      {tab==="overview" && <>
        <section className="hero"><div><span className="pill"><span/> DEVELOPMENT BUILD 0.3.0</span><h2>One tool.<br/><em>Multiple operating systems.</em></h2><p>Inspect ISO images, understand boot compatibility, and prepare a safer path to USB-less OS installation.</p>
          <button className="primary" onClick={chooseIso}><FolderOpen size={18}/> Select ISO image</button></div>
          <div className="hero-art"><div className="orbit orbit-a"/><div className="orbit orbit-b"/><div className="disc"><Disc3 size={76}/><span>ISO</span></div><div className="orbit-dot"/></div></section>
        <div className="section-title">SYSTEM STATUS <span>LIVE DETECTION</span></div>
        <div className="stats">
          <div className="stat"><div className="stat-icon blue"><Cpu/></div><small>HOST PLATFORM</small><b>{host?.os ?? "Detecting..."}</b><span>{host?.arch ?? "—"} architecture</span></div>
          <div className="stat"><div className="stat-icon purple"><Activity/></div><small>FIRMWARE MODE</small><b>{host?.firmware ?? "Detecting..."}</b><span>Current boot environment</span></div>
          <div className="stat"><div className="stat-icon green"><HardDrive/></div><small>DETECTED DISKS</small><b>{disks.length}</b><span>Read-only discovery</span></div>
        </div>
        <div className="notice"><Info size={19}/><div><b>Safety comes first</b><p>This build only reads system and ISO information. It does not format disks, edit partitions, install bootloaders, or change boot settings.</p></div></div>
      </>}
      {tab==="iso" && <section className="panel"><div className="panel-head"><div><h2>ISO image analysis</h2><p>Check filesystem and boot catalog evidence.</p></div><button className="primary" onClick={chooseIso}><FolderOpen size={17}/> Choose ISO</button></div>
        {iso ? <><div className="fileline"><Disc3/><div><b>{iso.file_name}</b><small>{isoPath}</small></div><strong>{iso.size}</strong></div>
          <div className="stats compact"><div className="stat"><small>ISO9660</small><b>{iso.iso9660?"Detected":"Not detected"}</b></div><div className="stat"><small>EL TORITO</small><b>{iso.el_torito?"Found":"Not found"}</b></div><div className="stat"><small>VOLUME LABEL</small><b>{iso.volume_label || "Unavailable"}</b></div></div>
          <h3>Boot platform evidence</h3><div className="chips">{iso.boot_platforms.length?iso.boot_platforms.map(x=><span key={x}>{x}</span>):<span>No boot platform detected</span>}</div>
          <h3>Analysis notes</h3>{iso.notes.map((n,i)=><div className="note" key={i}><CheckCircle2 size={16}/>{n}</div>)}
          <div className="warning"><AlertTriangle size={18}/> Detection is evidence, not a guarantee that this ISO will boot on your computer.</div>
        </>:<div className="empty"><Disc3 size={42}/><b>No ISO selected</b><span>Choose an ISO file to inspect its boot information.</span><button className="secondary" onClick={chooseIso}>Browse ISO files</button></div>}
      </section>}
      {tab==="disks" && <section className="panel"><div className="panel-head"><div><h2>Detected storage devices</h2><p>Information only. No disk changes are available in this build.</p></div></div>
        {disks.length?disks.map((d,i)=><div className="disk-row" key={i}><HardDrive/><div className="disk-info"><b>{d.name} · {d.model || "Unknown model"}</b><small>{d.size} · {d.removable?"Removable":"Internal"} · {d.partition_table}</small></div><span className="readonly">READ ONLY</span></div>):<div className="empty"><HardDrive size={40}/><b>No disks found</b><span>Try Refresh or check platform permissions.</span></div>}
      </section>}
      <footer><span>MT Universal Boot Manager · 0.3.0</span><span>Cross-platform foundation · Experimental</span></footer>
    </main>
  </div>;
}