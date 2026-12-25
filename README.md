# LUMEN

Let your screen feel the music.

LUMEN is a privacy-first, music-reactive ambient screen-border application. Phase 1 focuses on the desktop MVP: a native background app, transparent click-through border overlay, local audio analysis, reactive rendering, and tray controls.

## Status

Phase 1 desktop MVP is implemented in `apps/desktop`.

Current platform scope:

- Windows: primary target. Uses native WASAPI loopback capture for local system-audio analysis.
- macOS/Linux: app shell and overlay are present, but system audio capture requires platform-specific capture work before it can be claimed as supported.

## Run

```powershell
npm install
npm run desktop:dev
```

## Build

```powershell
npm run desktop:build
```

## Privacy

LUMEN processes audio locally. It does not upload audio, store recordings, require an account, or access the microphone for Phase 1.
"# LightVibe" 
