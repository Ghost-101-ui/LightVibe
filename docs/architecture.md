# LUMEN Architecture

## Product Boundary

LUMEN is not a webpage visualizer. The desktop MVP uses Tauri for a native process, tray/background lifecycle, transparent overlay windows, and native audio capture where the operating system permits it.

## Monorepo Layout

```text
apps/
  desktop/       Tauri desktop app and React settings/overlay UI
  android/       Phase 3 placeholder
  web/           Phase 4/marketing placeholder
  extension/     Phase 4 browser-extension placeholder
packages/
  audio-engine/      Shared analysis contracts and smoothing helpers
  reactive-engine/   Audio-to-visual mapping
  color-engine/      Themes and palette interpolation
  theme-engine/      Theme presets
  shared-types/      Shared TypeScript types
  ui/                Shared UI primitives placeholder
assets/
  themes/        Theme tokens and future artwork-derived palettes
docs/
```

## Desktop Runtime

The desktop app has two windows:

- `main`: settings UI. Closing this window hides it and keeps LUMEN running.
- `overlay`: transparent always-on-top fullscreen border renderer. The center stays transparent. The overlay is configured as click-through at the native window level on Windows.

The Rust backend owns:

- app state
- tray/menu behavior
- overlay visibility
- Windows click-through setup
- local audio capture
- FFT-free Phase 1 audio-band approximation over PCM frames

The frontend owns:

- settings controls
- live audio meters
- canvas overlay rendering
- theme preview

## Audio Path

Windows Phase 1 captures default render-device audio through WASAPI loopback. Samples stay in memory and are converted into:

- RMS
- peak
- bass
- low-mid
- mid
- high-mid
- treble
- onset strength
- beat probability
- overall energy

The Phase 1 native analyzer uses an FFT over recent PCM frames, maps bins into the requested frequency bands, and applies smoothing to keep the visual border stable. The architecture isolates this behind `audio.rs` so FFT size and onset/BPM logic can be improved without touching the UI or reactive engine contract.

## Reactive Path

```text
Native audio capture
  -> AudioAnalysis event
  -> reactive-engine
  -> overlay canvas uniforms
  -> border-only neon rendering
```

Audio drives motion and intensity. Theme/color identity stays separate from movement so future artwork-derived palettes can transition smoothly without coupling color choice to volume.

## Platform Notes

Windows is the only Phase 1 platform where system audio capture is implemented. macOS requires ScreenCaptureKit or an approved system-audio capture entitlement path. Linux support depends on PulseAudio/PipeWire capture and compositor behavior for click-through overlays.
