import { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { MediaInfo } from '../types';

export function useNowPlaying() {
    const [mediaInfo, setMediaInfo] = useState<MediaInfo | null>(null);
    const [loading, setLoading] = useState(true);
    const [error, setError] = useState<string | null>(null);

    useEffect(() => {
        const fetchMediaInfo = async () => {
            try {
                const result = await invoke<MediaInfo | null>('get_current_media');
                setMediaInfo(result);
                setError(null);
            } catch (err) {
                setError(err instanceof Error ? err.message : 'Failed to fetch media info');
                setMediaInfo(null);
            } finally {
                setLoading(false);
            }
        };

        // Initial fetch
        fetchMediaInfo();

        // Poll every 1.5 seconds
        const interval = setInterval(fetchMediaInfo, 1500);

        return () => clearInterval(interval);
    }, []);

    return { mediaInfo, loading, error };
}
