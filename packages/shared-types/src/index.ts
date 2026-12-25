export type ThemeId = "cyberpunk" | "midnight" | "aurora";
export type VisualMode = "ambient" | "reactive" | "pulse" | "flow" | "spectrum" | "cinematic" | "cyber";
export type PerformanceMode = "eco" | "balanced" | "performance";

export interface AudioAnalysis {
  rms: number;
  peak: number;
  subBass: number;
  bass: number;
  lowMid: number;
  mid: number;
  highMid: number;
  treble: number;
  spectralCentroid: number;
  spectralFlux: number;
  onset: number;
  beat: number;
  bpm?: number;
  energy: number;
  timestamp: number;
}

export interface LumenSettings {
  enabled: boolean;
  pausedUntil?: number;
  theme: ThemeId;
  mode: VisualMode;
  intensity: number;
  glow: number;
  thickness: number;
  animationSpeed: number;
  sensitivity: number;
  performance: PerformanceMode;
  runInBackground: boolean;
  startWithSystem: boolean;
  autoEnableOnAudio: boolean;
  pauseWhenFullscreen: boolean;
  pauseWhenBatteryLow: boolean;
}

export interface ReactiveState {
  intensity: number;
  pulse: number;
  speed: number;
  glow: number;
  gradientPosition: number;
  cornerIntensity: number;
  bassWeight: number;
  trebleSpark: number;
}
