use gloo_net::http::Request;
use serde::de::DeserializeOwned;

const API: &str = "/api";

async fn get<T: DeserializeOwned>(path: &str) -> Result<T, String> {
    Request::get(&format!("{API}{path}"))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<T>()
        .await
        .map_err(|e| e.to_string())
}

async fn post<B: serde::Serialize, T: DeserializeOwned>(path: &str, body: &B) -> Result<T, String> {
    Request::post(&format!("{API}{path}"))
        .json(body)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<T>()
        .await
        .map_err(|e| e.to_string())
}

// ── Track types ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Track {
    pub id: String,
    pub title: String,
    pub artist_name: String,
    pub album_title: String,
    pub genre_name: String,
    pub track_number: i32,
    pub disc_number: i32,
    pub year: i32,
    pub duration_secs: f32,
    pub bitrate_kbps: i32,
    pub codec: String,
    pub play_count: i32,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TracksResponse {
    pub tracks: Vec<Track>,
    pub total: i32,
}

pub async fn list_tracks(page: i32, per_page: i32, album_id: Option<&str>) -> Result<TracksResponse, String> {
    let mut url = format!("/tracks?page={page}&per_page={per_page}");
    if let Some(id) = album_id { url.push_str(&format!("&album_id={id}")); }
    get::<TracksResponse>(&url).await
}

// ── Album types ───────────────────────────────────────────────────────────────

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Album {
    pub id: String,
    pub title: String,
    pub artist_id: String,
    pub artist_name: String,
    pub year: i32,
    pub has_cover: bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AlbumsResponse {
    pub albums: Vec<Album>,
    pub total: i32,
}

pub async fn list_albums(page: i32, per_page: i32) -> Result<AlbumsResponse, String> {
    get::<AlbumsResponse>(&format!("/albums?page={page}&per_page={per_page}")).await
}

pub async fn get_album(id: &str) -> Result<AlbumDetail, String> {
    get::<AlbumDetail>(&format!("/albums/{id}")).await
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AlbumDetail {
    pub album: Album,
    pub tracks: Vec<Track>,
}

// ── Artist types ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Artist {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ArtistsResponse {
    pub artists: Vec<Artist>,
    pub total: i32,
}

pub async fn list_artists(page: i32, per_page: i32) -> Result<ArtistsResponse, String> {
    get::<ArtistsResponse>(&format!("/artists?page={page}&per_page={per_page}")).await
}

// ── Playlist types ────────────────────────────────────────────────────────────

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Playlist {
    pub id: String,
    pub name: String,
    pub description: String,
    pub track_count: i32,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PlaylistsResponse {
    pub playlists: Vec<Playlist>,
    pub total: i32,
}

pub async fn list_playlists() -> Result<PlaylistsResponse, String> {
    get::<PlaylistsResponse>("/playlists?per_page=200").await
}

pub async fn get_playlist(id: &str) -> Result<PlaylistDetail, String> {
    get::<PlaylistDetail>(&format!("/playlists/{id}")).await
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PlaylistDetail {
    pub playlist: Playlist,
    pub tracks: Vec<Track>,
}

#[derive(serde::Serialize)]
pub struct CreatePlaylistBody { pub name: String, pub description: String }

pub async fn create_playlist(name: &str) -> Result<Playlist, String> {
    #[derive(serde::Deserialize)] struct Resp { playlist: Playlist }
    let r: Resp = post("/playlists", &CreatePlaylistBody {
        name: name.to_string(),
        description: String::new(),
    }).await?;
    Ok(r.playlist)
}

// ── Search ────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SearchResults {
    pub tracks: Vec<Track>,
    pub albums: Vec<Album>,
    pub artists: Vec<Artist>,
}

pub async fn search(q: &str) -> Result<SearchResults, String> {
    get::<SearchResults>(&format!("/search?q={}", urlencoding::encode(q))).await
}

// ── Scan ─────────────────────────────────────────────────────────────────────

#[derive(serde::Serialize)]
pub struct ScanBody { pub root_path: String }

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ScanJobResponse { pub job_id: String }

pub async fn trigger_scan(root_path: &str) -> Result<ScanJobResponse, String> {
    post("/scan", &ScanBody { root_path: root_path.to_string() }).await
}
