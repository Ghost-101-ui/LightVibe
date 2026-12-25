import type { AudioAnalysis } from "@lumen/shared-types";

export const SILENCE_ANALYSIS: AudioAnalysis = {
  rms: 0,
  peak: 0,
  subBass: 0,
  bass: 0,
  lowMid: 0,
  mid: 0,
  highMid: 0,
  treble: 0,
  spectralCentroid: 0,
  spectralFlux: 0,
  onset: 0,
  beat: 0,
  energy: 0,
  timestamp: Date.now()
};
