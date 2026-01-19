export interface MediaInfo {
  title: string;
  artist: string;
  album_art: string | null;
  is_playing: boolean;
  progress: number;  // Current progress as a percentage (0.0 to 100.0)
  duration: string;  // Total duration in MM:SS format
  position: string;  // Current position in MM:SS format
}
