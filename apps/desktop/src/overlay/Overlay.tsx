import { listen } from "@tauri-apps/api/event";
import { useEffect, useRef } from "react";
import { THEMES } from "@lumen/color-engine";
import { createReactiveState, INITIAL_REACTIVE_STATE } from "@lumen/reactive-engine";
import type { AudioAnalysis, LumenSettings, ReactiveState } from "@lumen/shared-types";
import { SILENCE_ANALYSIS } from "@lumen/audio-engine";
import { DEFAULT_SETTINGS } from "../settings/defaults";

export function Overlay() {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const settingsRef = useRef<LumenSettings>(DEFAULT_SETTINGS);
  const audioRef = useRef<AudioAnalysis>(SILENCE_ANALYSIS);
  const stateRef = useRef<ReactiveState>(INITIAL_REACTIVE_STATE);

  useEffect(() => {
    const unlistenAudio = listen<AudioAnalysis>("audio-analysis", (event) => {
      audioRef.current = event.payload;
    });
    const unlistenSettings = listen<LumenSettings>("settings-updated", (event) => {
      settingsRef.current = event.payload;
    });
    return () => {
      unlistenAudio.then((fn) => fn());
      unlistenSettings.then((fn) => fn());
    };
  }, []);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext("2d", { alpha: true });
    if (!ctx) return;

    let raf = 0;
    let last = performance.now();

    const resize = () => {
      const dpr = window.devicePixelRatio || 1;
      canvas.width = Math.floor(window.innerWidth * dpr);
      canvas.height = Math.floor(window.innerHeight * dpr);
      canvas.style.width = `${window.innerWidth}px`;
      canvas.style.height = `${window.innerHeight}px`;
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    };

    const render = (now: number) => {
      const delta = Math.min(0.05, (now - last) / 1000);
      last = now;
      const settings = settingsRef.current;
      const audio = withIdleMotion(audioRef.current, now / 1000);
      stateRef.current = createReactiveState(audio, settings, stateRef.current, delta);
      drawBorder(ctx, window.innerWidth, window.innerHeight, settings, stateRef.current, now / 1000);
      raf = requestAnimationFrame(render);
    };

    resize();
    window.addEventListener("resize", resize);
    raf = requestAnimationFrame(render);

    return () => {
      cancelAnimationFrame(raf);
      window.removeEventListener("resize", resize);
    };
  }, []);

  return <canvas className="overlay-canvas" ref={canvasRef} />;
}

function withIdleMotion(audio: AudioAnalysis, time: number): AudioAnalysis {
  if (audio.energy > 0.012 || Date.now() - audio.timestamp < 900) return audio;
  const breath = (Math.sin(time * 1.2) + 1) * 0.5;
  const travel = (Math.sin(time * 0.7 + 1.6) + 1) * 0.5;
  return {
    ...audio,
    bass: 0.018 + breath * 0.018,
    mid: 0.014 + travel * 0.014,
    highMid: 0.012 + breath * 0.012,
    treble: 0.014 + travel * 0.018,
    onset: 0.004 + Math.max(0, Math.sin(time * 1.8)) * 0.014,
    beat: 0.006 + Math.max(0, Math.sin(time * 0.9)) * 0.018,
    energy: 0.022 + breath * 0.022
  };
}

function drawBorder(ctx: CanvasRenderingContext2D, width: number, height: number, settings: LumenSettings, state: ReactiveState, time: number) {
  ctx.clearRect(0, 0, width, height);
  if (!settings.enabled || (settings.pausedUntil && settings.pausedUntil > Date.now())) return;

  const theme = THEMES[settings.theme];
  const thickness = 1.4 + settings.thickness * 4.8;
  const glow = 4 + settings.glow * 10 + state.glow * 12;
  const pulse = 1 + state.pulse * 0.045;
  const inset = Math.max(1.2, thickness / 2 + 0.7);
  const corner = Math.min(14, 6 + thickness * 1.4);
  const offset = (state.gradientPosition + time * state.speed * 0.12) % 1;

  ctx.save();
  ctx.globalCompositeOperation = "source-over";
  ctx.lineCap = "round";
  ctx.lineJoin = "round";

  const gradient = ctx.createLinearGradient(0, 0, width, height);
  const stops = [
    { position: offset, color: theme.colors[0] },
    { position: (offset + 0.36) % 1, color: theme.colors[1] },
    { position: (offset + 0.72) % 1, color: theme.colors[2] }
  ].sort((a, b) => a.position - b.position);
  gradient.addColorStop(0, stops[0].color);
  stops.forEach((stop) => gradient.addColorStop(stop.position, stop.color));
  gradient.addColorStop(1, stops[stops.length - 1].color);

  ctx.globalAlpha = 0.22 + state.intensity * 0.18;
  ctx.shadowBlur = glow;
  ctx.shadowColor = theme.colors[0];
  ctx.lineWidth = (thickness + 3.2) * pulse;
  ctx.strokeStyle = gradient;
  roundedRectPath(ctx, inset, inset, width - inset * 2, height - inset * 2, corner);
  ctx.stroke();

  ctx.globalAlpha = 0.56 + state.intensity * 0.22;
  ctx.shadowBlur = Math.max(3, glow * 0.45);
  ctx.lineWidth = thickness * pulse;
  ctx.strokeStyle = gradient;
  roundedRectPath(ctx, inset, inset, width - inset * 2, height - inset * 2, corner);
  ctx.stroke();

  ctx.globalAlpha = 0.18 + state.bassWeight * 0.24;
  ctx.shadowColor = theme.colors[1];
  ctx.shadowBlur = glow * (0.6 + state.bassWeight * 0.7);
  ctx.lineWidth = thickness * (0.8 + state.bassWeight * 0.55);
  ctx.beginPath();
  ctx.moveTo(width * 0.22, height - inset);
  ctx.lineTo(width * 0.78, height - inset);
  ctx.stroke();

  ctx.globalAlpha = 0.16 + state.cornerIntensity * 0.18;
  ctx.shadowColor = theme.colors[2];
  ctx.shadowBlur = glow * 0.7;
  ctx.lineWidth = Math.max(1.2, thickness * 0.65);
  const cornerLen = Math.max(22, Math.min(width, height) * 0.035);
  drawCorner(ctx, inset, inset, cornerLen, 1, 1);
  drawCorner(ctx, width - inset, inset, cornerLen, -1, 1);
  drawCorner(ctx, inset, height - inset, cornerLen, 1, -1);
  drawCorner(ctx, width - inset, height - inset, cornerLen, -1, -1);

  const travel = (time * state.speed * 260) % (width * 2 + height * 2);
  ctx.globalAlpha = 0.22 + state.pulse * 0.2;
  ctx.shadowColor = theme.colors[0];
  ctx.shadowBlur = glow * 0.8;
  ctx.fillStyle = theme.colors[0];
  const point = pointOnBorder(width, height, inset, travel);
  ctx.beginPath();
  ctx.arc(point.x, point.y, Math.max(1.4, thickness * 0.42), 0, Math.PI * 2);
  ctx.fill();
  ctx.restore();
}

function roundedRectPath(ctx: CanvasRenderingContext2D, x: number, y: number, width: number, height: number, radius: number) {
  ctx.beginPath();
  ctx.moveTo(x + radius, y);
  ctx.lineTo(x + width - radius, y);
  ctx.quadraticCurveTo(x + width, y, x + width, y + radius);
  ctx.lineTo(x + width, y + height - radius);
  ctx.quadraticCurveTo(x + width, y + height, x + width - radius, y + height);
  ctx.lineTo(x + radius, y + height);
  ctx.quadraticCurveTo(x, y + height, x, y + height - radius);
  ctx.lineTo(x, y + radius);
  ctx.quadraticCurveTo(x, y, x + radius, y);
}

function drawCorner(ctx: CanvasRenderingContext2D, x: number, y: number, length: number, xDir: 1 | -1, yDir: 1 | -1) {
  ctx.beginPath();
  ctx.moveTo(x, y + yDir * length);
  ctx.lineTo(x, y);
  ctx.lineTo(x + xDir * length, y);
  ctx.stroke();
}

function pointOnBorder(width: number, height: number, inset: number, distance: number) {
  const top = width - inset * 2;
  const side = height - inset * 2;
  const perimeter = top * 2 + side * 2;
  let d = distance % perimeter;
  if (d < top) return { x: inset + d, y: inset };
  d -= top;
  if (d < side) return { x: width - inset, y: inset + d };
  d -= side;
  if (d < top) return { x: width - inset - d, y: height - inset };
  d -= top;
  return { x: inset, y: height - inset - d };
}
