import type { AudioAnalysis, LumenSettings, ReactiveState } from "@lumen/shared-types";

const clamp = (value: number, min = 0, max = 1) => Math.min(max, Math.max(min, value));

export function createReactiveState(
  audio: AudioAnalysis,
  settings: LumenSettings,
  previous: ReactiveState,
  deltaSeconds: number
): ReactiveState {
  const performanceScale = settings.performance === "eco" ? 0.72 : settings.performance === "performance" ? 1.18 : 1;
  const sensitivity = settings.sensitivity;
  const energy = clamp(audio.energy * sensitivity);
  const bass = clamp(audio.bass * sensitivity);
  const treble = clamp(audio.treble * sensitivity);
  const beat = clamp(audio.beat);
  const quietBrake = energy < 0.035 ? 0.35 : 1;

  const targetIntensity = clamp((energy * 0.62 + beat * 0.18 + bass * 0.2) * settings.intensity);
  const targetPulse = clamp(previous.pulse * 0.86 + beat * 0.7 + audio.onset * 0.22);
  const speed = clamp((0.08 + energy * 0.72 + settings.animationSpeed * 0.35) * performanceScale * quietBrake, 0.02, 2);

  return {
    intensity: previous.intensity * 0.82 + targetIntensity * 0.18,
    pulse: clamp(targetPulse),
    speed,
    glow: clamp((0.22 + energy * 0.56 + beat * 0.16) * settings.glow),
    gradientPosition: (previous.gradientPosition + deltaSeconds * speed * 0.18) % 1,
    cornerIntensity: clamp(0.18 + treble * 0.68 + beat * 0.24),
    bassWeight: clamp(bass * 0.9 + beat * 0.12),
    trebleSpark: clamp(treble * 0.8 + audio.highMid * 0.2)
  };
}

export const INITIAL_REACTIVE_STATE: ReactiveState = {
  intensity: 0,
  pulse: 0,
  speed: 0.1,
  glow: 0.2,
  gradientPosition: 0,
  cornerIntensity: 0.2,
  bassWeight: 0,
  trebleSpark: 0
};
