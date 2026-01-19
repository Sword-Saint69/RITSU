import { getCurrentWindow } from '@tauri-apps/api/window';
import { useNowPlaying } from '../hooks/useNowPlaying';
import { invoke } from '@tauri-apps/api/core';

import './NowPlaying.css';

export function NowPlaying() {
    const { mediaInfo } = useNowPlaying();

    // Handle window dragging
    const handleMouseDown = (e: React.MouseEvent) => {
        e.preventDefault();
        e.stopPropagation();
        getCurrentWindow().startDragging();
    };

    // Use album art when available, fallback to default image
    const albumArtUrl = mediaInfo?.album_art || 'https://lh3.googleusercontent.com/aida-public/AB6AXuAuJA-RkL0LQjrl-bSmB4kjhkhU5GEnJPu_pOwsFrEFkm-ADiU6HefYQlqJOjpgib4hQ2OF2olfnDZrDtl0fsqvtsSs6BwHPi9jfnookgszV1e3ME06TFkQQZihj50Cc6_jeVT61-W468_kRBpxZIpUPkK3pHWTL3Jc3iab_AVBSG-N61QN64GsSJFsMJSPVqRwWmsWBHcjEkQvxyZhIP0UPGiOWQbrbYNIixmPSKXTU9Y-3X141Urvnr2uAbHTBIMcdtYmG2MCrc8';

    return (
        <div className="widget-container">
            {/* Background layer with blur effect */}
            <div 
                className="background-layer"
                style={{
                    backgroundImage: `url('${albumArtUrl}')`,
                    opacity: 0.7
                }}
            />
            
            {/* Noise texture overlay */}
            <div className="noise-overlay" />
            
            {/* Gradient overlay */}
            <div className="gradient-overlay" />
            
            {/* Active device indicator */}
            <div className="active-device">
                <div className="device-dot"></div>
                <span className="device-label">Ritsu</span>
            </div>
            
            {/* Main content layout */}
            <div className="content-layout">
                {/* Top header with drag region */}
                <div className="top-header" onMouseDown={handleMouseDown}>
                    <div className="drag-area">
                        {/* Context icon and more options removed */}
                    </div>
                </div>
                
                {/* Middle transport controls */}
                <div className="transport-controls">
                    <button 
                        className="transport-btn no-drag"
                        onClick={() => {
                            invoke('previous_track').catch(console.error);
                        }}
                    >
                        <span className="material-symbols-outlined text-[28px]">skip_previous</span>
                    </button>
                    <button 
                        className="play-btn no-drag"
                        onClick={() => {
                            invoke('play_pause_media').catch(console.error);
                        }}
                    >
                        <span className="material-symbols-outlined text-white text-[32px] fill-current">
                            {mediaInfo?.is_playing ? 'pause' : 'play_arrow'}
                        </span>
                    </button>
                    <button 
                        className="transport-btn no-drag"
                        onClick={() => {
                            invoke('next_track').catch(console.error);
                        }}
                    >
                        <span className="material-symbols-outlined text-[28px]">skip_next</span>
                    </button>
                </div>
                
                {/* Bottom section */}
                <div className="bottom-section">
                    <div className="track-info">
                        <h1 className="track-title">{mediaInfo?.title || "Nothing playing"}</h1>
                        <p className="track-artist">{mediaInfo?.artist || "Spotify"}</p>
                    </div>
                    
                    <div className="progress-container">
                        <div className="progress-bar">
                            <div className="progress-filled" style={{ width: `${mediaInfo?.progress || 0}%` }}></div>
                        </div>
                        <div className="time-info">
                            <span>{mediaInfo?.position || "0:00"}</span>
                            <span>{mediaInfo?.duration || "0:00"}</span>
                        </div>
                    </div>
                </div>
            </div>
        </div>
    );
}
