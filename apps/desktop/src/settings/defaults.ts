import type { LumenSettings } from "@lumen/shared-types";

export const DEFAULT_SETTINGS: LumenSettings = {
  enabled: true,
  theme: "cyberpunk",
  mode: "reactive",
  intensity: 0.42,
  glow: 0.36,
  thickness: 0.12,
  animationSpeed: 0.52,
  sensitivity: 0.78,
  performance: "balanced",
  runInBackground: true,
  startWithSystem: false,
  autoEnableOnAudio: true,
  pauseWhenFullscreen: false,
  pauseWhenBatteryLow: false
};
