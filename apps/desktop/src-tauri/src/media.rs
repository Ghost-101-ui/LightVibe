use serde::Serialize;
use tauri::{AppHandle, Emitter};

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct MediaStatus {
    ok: bool,
    source: Option<String>,
    title: Option<String>,
    artist: Option<String>,
    playback_status: Option<String>,
    message: String,
}

pub fn spawn_media_worker(app: AppHandle) {
    std::thread::spawn(move || {
        #[cfg(windows)]
        {
            if let Err(error) = run_windows_media_poll(app.clone()) {
                let _ = app.emit(
                    "media-status",
                    MediaStatus {
                        ok: false,
                        source: None,
                        title: None,
                        artist: None,
                        playback_status: None,
                        message: format!("Windows media session lookup failed: {error}"),
                    },
                );
            }
        }

        #[cfg(not(windows))]
        {
            let _ = app.emit(
                "media-status",
                MediaStatus {
                    ok: false,
                    source: None,
                    title: None,
                    artist: None,
                    playback_status: None,
                    message: "Media session metadata is not implemented for this platform yet".to_string(),
                },
            );
        }
    });
}

#[cfg(windows)]
fn run_windows_media_poll(app: AppHandle) -> windows::core::Result<()> {
    use std::time::Duration;
    use windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager;

    let manager = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()?.get()?;

    loop {
        let status = match manager.GetCurrentSession() {
            Ok(session) => {
                let source = session.SourceAppUserModelId().ok().map(|value| value.to_string_lossy());
                let playback_status = session
                    .GetPlaybackInfo()
                    .ok()
                    .and_then(|info| info.PlaybackStatus().ok())
                    .map(status_label);
                let properties = session.TryGetMediaPropertiesAsync().ok().and_then(|operation| operation.get().ok());
                let title = properties
                    .as_ref()
                    .and_then(|props| props.Title().ok())
                    .map(|value| value.to_string_lossy())
                    .filter(|value| !value.trim().is_empty());
                let artist = properties
                    .as_ref()
                    .and_then(|props| props.Artist().ok())
                    .map(|value| value.to_string_lossy())
                    .filter(|value| !value.trim().is_empty());

                MediaStatus {
                    ok: true,
                    message: "Reading Windows media session metadata".to_string(),
                    source,
                    title,
                    artist,
                    playback_status,
                }
            }
            Err(_) => MediaStatus {
                ok: false,
                source: None,
                title: None,
                artist: None,
                playback_status: None,
                message: "No app or browser tab is publishing media metadata to Windows".to_string(),
            },
        };

        let _ = app.emit("media-status", status);
        std::thread::sleep(Duration::from_millis(1200));
    }
}

#[cfg(windows)]
fn status_label(status: windows::Media::Control::GlobalSystemMediaTransportControlsSessionPlaybackStatus) -> String {
    use windows::Media::Control::GlobalSystemMediaTransportControlsSessionPlaybackStatus as PlaybackStatus;

    match status {
        value if value == PlaybackStatus::Playing => "Playing",
        value if value == PlaybackStatus::Paused => "Paused",
        value if value == PlaybackStatus::Stopped => "Stopped",
        value if value == PlaybackStatus::Changing => "Changing",
        value if value == PlaybackStatus::Opened => "Opened",
        value if value == PlaybackStatus::Closed => "Closed",
        _ => "Unknown",
    }
    .to_string()
}
