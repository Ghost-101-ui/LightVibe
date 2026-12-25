import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { Activity, Gauge, Moon, Pause, Power, Settings2, Sparkles, Zap } from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import { THEMES } from "@lumen/color-engine";
import type { AudioAnalysis, LumenSettings, PerformanceMode, ThemeId, VisualMode } from "@lumen/shared-types";
import { SILENCE_ANALYSIS } from "@lumen/audio-engine";
import { DEFAULT_SETTINGS } from "./defaults";

const modes: VisualMode[] = ["ambient", "reactive", "pulse", "flow", "spectrum", "cinematic", "cyber"];
const performanceModes: PerformanceMode[] = ["eco", "balanced", "performance"];
interface AudioStatus {
  ok: boolean;
  message: string;
  sampleRate?: number;
  channels?: number;
  bitsPerSample?: number;
  formatTag?: number;
}
interface MediaStatus {
  ok: boolean;
  source?: string;
  title?: string;
  artist?: string;
  playbackStatus?: string;
  message: string;
}

export function App() {
  const [settings, setSettings] = useState<LumenSettings>(DEFAULT_SETTINGS);
  const [audio, setAudio] = useState<AudioAnalysis>(SILENCE_ANALYSIS);
  const [audioStatus, setAudioStatus] = useState<AudioStatus>({ ok: false, message: "Waiting for system audio capture" });
  const [mediaStatus, setMediaStatus] = useState<MediaStatus>({ ok: false, message: "Waiting for media session metadata" });
  const active = settings.enabled && (!settings.pausedUntil || settings.pausedUntil < Date.now());
  const theme = THEMES[settings.theme];

  useEffect(() => {
    invoke<LumenSettings>("get_settings").then(setSettings).catch(() => undefined);
    const unlistenSettings = listen<LumenSettings>("settings-updated", (event) => setSettings(event.payload));
    const unlistenAudio = listen<AudioAnalysis>("audio-analysis", (event) => setAudio(event.payload));
    const unlistenAudioStatus = listen<AudioStatus>("audio-status", (event) => setAudioStatus(event.payload));
    const unlistenMediaStatus = listen<MediaStatus>("media-status", (event) => setMediaStatus(event.payload));
    return () => {
      unlistenSettings.then((fn) => fn());
      unlistenAudio.then((fn) => fn());
      unlistenAudioStatus.then((fn) => fn());
      unlistenMediaStatus.then((fn) => fn());
    };
  }, []);

  const meters = useMemo(
    () => [
      ["Bass", audio.bass],
      ["Energy", audio.energy],
      ["Beat", audio.beat],
      ["Treble", audio.treble]
    ],
    [audio]
  );

  const update = (patch: Partial<LumenSettings>) => {
    const next = { ...settings, ...patch };
    setSettings(next);
    invoke("update_settings", { settings: next }).catch(() => undefined);
  };

  return (
    <main className="app-shell">
      <section className="topbar">
        <div>
          <p className="tagline">Let your screen feel the music.</p>
          <h1>LUMEN</h1>
        </div>
        <button
          className={`power ${active ? "on" : ""}`}
          onClick={() => update({ enabled: !settings.enabled, pausedUntil: undefined })}
          title={active ? "Turn off" : "Turn on"}
        >
          <Power size={18} />
          <span>{active ? "Active" : "Off"}</span>
        </button>
      </section>

      <section className="dashboard">
        <div className="panel live">
          <div className="panel-title">
            <Activity size={17} />
            <span>Live Audio</span>
          </div>
          <div className={`audio-status ${audioStatus.ok ? "ok" : "warn"}`}>
            <span>{audioStatus.ok ? "System capture" : "No capture"}</span>
            <small>{audioStatus.message}</small>
          </div>
          <div className={`media-status ${mediaStatus.ok ? "ok" : "warn"}`}>
            <span>{mediaStatus.title || mediaStatus.source || "No media metadata"}</span>
            <small>
              {[mediaStatus.artist, mediaStatus.playbackStatus, mediaStatus.source].filter(Boolean).join(" · ") || mediaStatus.message}
            </small>
          </div>
          <div className="meters">
            {meters.map(([label, value]) => (
              <div className="meter" key={label}>
                <span>{label}</span>
                <div className="track">
                  <i style={{ width: `${Math.round(Number(value) * 100)}%` }} />
                </div>
              </div>
            ))}
          </div>
          <div className="quick-row">
            <button onClick={() => invoke("pause_30_minutes")} title="Pause for 30 minutes">
              <Pause size={16} />
              <span>Pause 30 min</span>
            </button>
            <button onClick={() => invoke("show_overlay")} title="Show overlay">
              <Sparkles size={16} />
              <span>Overlay</span>
            </button>
          </div>
        </div>

        <div className="preview">
          <BorderPreview settings={settings} audio={audio} />
        </div>

        <div className="panel controls">
          <div className="panel-title">
            <Settings2 size={17} />
            <span>Controls</span>
          </div>
          <ThemeSelector value={settings.theme} onChange={(themeId) => update({ theme: themeId })} />
          <Segmented value={settings.mode} values={modes} onChange={(mode) => update({ mode })} />
          <Slider label="Intensity" icon={<Zap size={15} />} value={settings.intensity} onChange={(intensity) => update({ intensity })} />
          <Slider label="Glow" icon={<Sparkles size={15} />} value={settings.glow} onChange={(glow) => update({ glow })} />
          <Slider label="Thickness" icon={<Gauge size={15} />} value={settings.thickness} onChange={(thickness) => update({ thickness })} />
          <Slider label="Animation" icon={<Activity size={15} />} value={settings.animationSpeed} onChange={(animationSpeed) => update({ animationSpeed })} />
          <Slider label="Sensitivity" icon={<Moon size={15} />} value={settings.sensitivity} onChange={(sensitivity) => update({ sensitivity })} />
          <Segmented value={settings.performance} values={performanceModes} onChange={(performance) => update({ performance })} />
          <label className="toggle">
            <input checked={settings.runInBackground} onChange={(event) => update({ runInBackground: event.target.checked })} type="checkbox" />
            <span>Run in background</span>
          </label>
          <label className="toggle">
            <input checked={settings.autoEnableOnAudio} onChange={(event) => update({ autoEnableOnAudio: event.target.checked })} type="checkbox" />
            <span>Auto-enable when audio starts</span>
          </label>
        </div>
      </section>
      <div className="theme-glow" style={{ background: `radial-gradient(circle, ${theme.colors[1]}44, transparent 58%)` }} />
    </main>
  );
}

function ThemeSelector({ value, onChange }: { value: ThemeId; onChange: (value: ThemeId) => void }) {
  return (
    <div className="themes">
      {Object.values(THEMES).map((theme) => (
        <button className={value === theme.id ? "selected" : ""} key={theme.id} onClick={() => onChange(theme.id)} title={theme.label}>
          <span>{theme.label}</span>
          <i>
            {theme.colors.map((color) => (
              <b key={color} style={{ backgroundColor: color }} />
            ))}
          </i>
        </button>
      ))}
    </div>
  );
}

function Segmented<T extends string>({ value, values, onChange }: { value: T; values: T[]; onChange: (value: T) => void }) {
  return (
    <div className="segmented">
      {values.map((item) => (
        <button className={value === item ? "selected" : ""} key={item} onClick={() => onChange(item)}>
          {item}
        </button>
      ))}
    </div>
  );
}

function Slider({ label, icon, value, onChange }: { label: string; icon: React.ReactNode; value: number; onChange: (value: number) => void }) {
  return (
    <label className="slider">
      <span>
        {icon}
        {label}
      </span>
      <input min="0" max="1" step="0.01" value={value} onChange={(event) => onChange(Number(event.target.value))} type="range" />
    </label>
  );
}

function BorderPreview({ settings, audio }: { settings: LumenSettings; audio: AudioAnalysis }) {
  const theme = THEMES[settings.theme];
  const pulse = 1 + audio.beat * 0.12;
  return (
    <div className="mini-screen" style={{ transform: `scale(${pulse})` }}>
      <div
        className="mini-border"
        style={{
          boxShadow: `0 0 ${18 + settings.glow * 44}px ${theme.colors[0]}, inset 0 0 ${8 + audio.bass * 24}px ${theme.colors[1]}`,
          borderColor: theme.colors[2]
        }}
      />
    </div>
  );
}
