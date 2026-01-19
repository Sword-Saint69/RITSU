use serde::{Deserialize, Serialize};


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaInfo {
    pub title: String,
    pub artist: String,
    pub album_art: Option<String>,
    pub is_playing: bool,
    pub progress: f64,  // Current progress as a percentage (0.0 to 100.0)
    pub duration: String,  // Total duration in MM:SS format
    pub position: String,  // Current position in MM:SS format
}

#[cfg(windows)]
pub fn get_current_media_info() -> Result<Option<MediaInfo>, String> {
    use windows::{
        Media::Control::{
            GlobalSystemMediaTransportControlsSessionManager,
            GlobalSystemMediaTransportControlsSessionPlaybackStatus,
        },
    };

    // Get the session manager
    let session_manager = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()
        .map_err(|e| format!("Failed to request session manager: {}", e))?
        .get()
        .map_err(|e| format!("Failed to get session manager: {}", e))?;

    // Get the current session - this may return an error if no session exists
    let current_session = match session_manager.GetCurrentSession() {
        Ok(session) => session,
        Err(_) => return Ok(None), // No active media session
    };

    // Get playback info
    let playback_info = current_session
        .GetPlaybackInfo()
        .map_err(|e| format!("Failed to get playback info: {}", e))?;

    let playback_status = playback_info
        .PlaybackStatus()
        .map_err(|e| format!("Failed to get playback status: {}", e))?;

    let is_playing = playback_status
        == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing;

    // Get media properties
    let media_properties = current_session
        .TryGetMediaPropertiesAsync()
        .map_err(|e| format!("Failed to request media properties: {}", e))?
        .get()
        .map_err(|e| format!("Failed to get media properties: {}", e))?;

    let title = media_properties
        .Title()
        .map_err(|e| format!("Failed to get title: {}", e))?
        .to_string();

    let artist = media_properties
        .Artist()
        .map_err(|e| format!("Failed to get artist: {}", e))?
        .to_string();

    // Get timeline properties to calculate progress
    let timeline_props = current_session
        .GetTimelineProperties()
        .map_err(|e| format!("Failed to get timeline properties: {}", e))?;
    
    let position_ticks = timeline_props.Position().map_err(|e| format!("Failed to get position: {}", e))?;
    let start_time_ticks = timeline_props.StartTime().map_err(|e| format!("Failed to get start time: {}", e))?;
    let end_time_ticks = timeline_props.EndTime().map_err(|e| format!("Failed to get end time: {}", e))?;
    
    // Convert ticks to seconds (Windows uses 100-nanosecond intervals)
    let position_sec = position_ticks.Duration as f64 / 10_000_000.0;
    let start_time_sec = start_time_ticks.Duration as f64 / 10_000_000.0;
    let end_time_sec = end_time_ticks.Duration as f64 / 10_000_000.0;
    
    let duration_total = end_time_sec - start_time_sec;
    let progress_percentage = if duration_total > 0.0 {
        ((position_sec - start_time_sec) / duration_total * 100.0).max(0.0).min(100.0)
    } else {
        0.0
    };
    
    // Format times as MM:SS
    let position_formatted = format!("{:02}:{:02}",
        (position_sec / 60.0) as u32,
        (position_sec % 60.0) as u32
    );
    let duration_formatted = format!("{:02}:{:02}",
        (duration_total / 60.0) as u32,
        (duration_total % 60.0) as u32
    );

    // Try to get album art thumbnail (optional)
    let album_art = match media_properties.Thumbnail() {
        Ok(_thumbnail) => {
            // For now, we'll continue to skip album art encoding due to Windows API complexities
            // The actual implementation would require more complex COM interop to read the thumbnail stream
            // and convert it to a data URL for web display
            None
        }
        Err(_) => None,
    };

    Ok(Some(MediaInfo {
        title,
        artist,
        album_art,
        is_playing,
        progress: progress_percentage,
        duration: duration_formatted,
        position: position_formatted,
    }))
}

#[cfg(windows)]
#[tauri::command]
pub fn play_pause_media() -> Result<(), String> {
    use windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager;
    
    let session_manager = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()
        .map_err(|e| format!("Failed to request session manager: {}", e))?
        .get()
        .map_err(|e| format!("Failed to get session manager: {}", e))?;
    
    let current_session = session_manager.GetCurrentSession()
        .map_err(|_| "No active media session".to_string())?;
    
    // Check current playback state and send appropriate command
    let playback_info = current_session.GetPlaybackInfo()
        .map_err(|e| format!("Failed to get playback info: {}", e))?;
    let playback_status = playback_info.PlaybackStatus()
        .map_err(|e| format!("Failed to get playback status: {}", e))?;
    
    if playback_status == windows::Media::Control::GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing {
        current_session.TryPauseAsync()
            .map_err(|e| format!("Failed to send pause command: {}", e))?
            .get()
            .map_err(|e| format!("Failed to execute pause command: {}", e))?;
    } else {
        current_session.TryPlayAsync()
            .map_err(|e| format!("Failed to send play command: {}", e))?
            .get()
            .map_err(|e| format!("Failed to execute play command: {}", e))?;
    }
    
    Ok(())
}

#[cfg(windows)]
#[tauri::command]
pub fn next_track() -> Result<(), String> {
    use windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager;
    
    let session_manager = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()
        .map_err(|e| format!("Failed to request session manager: {}", e))?
        .get()
        .map_err(|e| format!("Failed to get session manager: {}", e))?;
    
    let current_session = session_manager.GetCurrentSession()
        .map_err(|_| "No active media session".to_string())?;
    
    current_session.TrySkipNextAsync()
        .map_err(|e| format!("Failed to send next command: {}", e))?
        .get()
        .map_err(|e| format!("Failed to execute next command: {}", e))?;
    
    Ok(())
}

#[cfg(windows)]
#[tauri::command]
pub fn previous_track() -> Result<(), String> {
    use windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager;
    
    let session_manager = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()
        .map_err(|e| format!("Failed to request session manager: {}", e))?
        .get()
        .map_err(|e| format!("Failed to get session manager: {}", e))?;
    
    let current_session = session_manager.GetCurrentSession()
        .map_err(|_| "No active media session".to_string())?;
    
    current_session.TrySkipPreviousAsync()
        .map_err(|e| format!("Failed to send previous command: {}", e))?
        .get()
        .map_err(|e| format!("Failed to execute previous command: {}", e))?;
    
    Ok(())
}

#[cfg(not(windows))]
pub fn get_current_media_info() -> Result<Option<MediaInfo>, String> {
    Err("This feature is only available on Windows".to_string())
}

#[tauri::command]
pub fn get_current_media() -> Result<Option<MediaInfo>, String> {
    get_current_media_info()
}
