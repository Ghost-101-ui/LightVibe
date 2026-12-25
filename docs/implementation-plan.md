# LUMEN Implementation Plan

## Phase 1 - Desktop MVP

Implemented scope:

- Desktop Tauri shell
- Settings window
- Transparent fullscreen border overlay
- Native click-through overlay on Windows
- Tray menu with active state, on/off, pause, settings, quit
- Background mode when closing settings
- Windows WASAPI loopback capture
- Local audio analysis worker
- Bass, beat, energy, and treble reactive canvas border
- Three initial themes: Cyberpunk, Midnight, Aurora
- Intensity, glow, thickness, animation speed, sensitivity, and performance controls

Validation requirements:

- App launches
- Settings window closes without quitting
- Overlay appears only when enabled
- Overlay center is transparent
- Overlay does not consume pointer input on Windows
- Audio data changes when system audio plays
- No network audio upload exists

## Phase 2 - Desktop Polish

- Replace Phase 1 band approximation with configurable FFT analyzer
- Better onset/BPM detection
- Multi-monitor overlay windows per display
- Display selector
- Startup registration
- More effects
- Artwork-derived palettes via legal platform metadata APIs
- Theme editor and preset persistence
- Full macOS capture implementation

## Phase 3 - Android

- Kotlin and Jetpack Compose app
- Overlay permission onboarding
- Foreground service
- Non-touchable screen-border overlay
- Battery mode
- Android-supported audio analysis path

## Phase 4 - Browser Extension

- Chrome/Edge extension first
- Playback metadata and artwork where permitted
- Native messaging or secure localhost IPC
- Quick controls

## Phase 5 - Advanced

- Custom themes
- Preset sharing architecture
- Advanced visual modes
- Optional device/RGB integrations
