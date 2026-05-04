use sqlx::PgPool;
use tokio::sync::broadcast;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub music_root: String,
    /// Broadcast channel for real-time scan progress events.
    /// Key is job_id (string). Receivers subscribe per-job via SSE.
    pub scan_tx: broadcast::Sender<ScanEvent>,
}

#[derive(Debug, Clone)]
pub struct ScanEvent {
    pub job_id: String,
    pub scanned: i32,
    pub total: Option<i32>,
    pub current_file: Option<String>,
    pub done: bool,
}

impl AppState {
    pub fn new(db: PgPool, music_root: String) -> Self {
        let (scan_tx, _) = broadcast::channel(1024);
        Self { db, music_root, scan_tx }
    }
}
