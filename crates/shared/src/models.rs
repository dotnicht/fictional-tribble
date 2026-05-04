use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Artist {
    pub id: Uuid,
    pub name: String,
    pub name_sort: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Album {
    pub id: Uuid,
    pub title: String,
    pub title_sort: String,
    pub artist_id: Option<Uuid>,
    pub artist_name: Option<String>,
    pub year: Option<i16>,
    pub has_cover: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Genre {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Track {
    pub id: Uuid,
    pub file_path: String,
    pub title: String,
    pub title_sort: String,
    pub artist_id: Option<Uuid>,
    pub artist_name: Option<String>,
    pub album_id: Option<Uuid>,
    pub album_title: Option<String>,
    pub genre_id: Option<Uuid>,
    pub genre_name: Option<String>,
    pub track_number: Option<i16>,
    pub disc_number: Option<i16>,
    pub year: Option<i16>,
    pub duration_secs: f32,
    pub bitrate_kbps: Option<i16>,
    pub sample_rate: Option<i32>,
    pub channels: Option<i16>,
    pub codec: Option<String>,
    pub play_count: i32,
    pub last_played: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Playlist {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaylistTrack {
    pub playlist_id: Uuid,
    pub track_id: Uuid,
    pub position: i32,
    pub added_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanJob {
    pub id: Uuid,
    pub root_path: String,
    pub status: String,
    pub total_files: Option<i32>,
    pub scanned_files: i32,
    pub error_msg: Option<String>,
    pub started_at: Option<DateTime<Utc>>,
    pub finished_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

/// Metadata extracted from a file during scanning (before DB upsert).
#[derive(Debug, Clone)]
pub struct TrackMetadata {
    pub file_path: String,
    pub file_size: i64,
    pub file_mtime: i64,
    pub duration_secs: f32,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album_artist: Option<String>,
    pub album: Option<String>,
    pub genre: Option<String>,
    pub track_number: Option<u32>,
    pub disc_number: Option<u32>,
    pub year: Option<i32>,
    pub bitrate_kbps: Option<u32>,
    pub sample_rate: Option<u32>,
    pub channels: Option<u8>,
    pub codec: Option<String>,
    pub replay_gain: Option<f32>,
}
