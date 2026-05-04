use axum::{
    body::Body,
    extract::{Path, State},
    http::{header, HeaderMap, StatusCode},
    response::Response,
};
use sqlx::FromRow;
use std::path::PathBuf;
use tokio::io::AsyncSeekExt;
use tokio_util::io::ReaderStream;
use uuid::Uuid;
use crate::state::AppState;

#[derive(FromRow)]
struct TrackFileRow {
    file_path: String,
    #[allow(dead_code)]
    codec: Option<String>,
}

pub async fn stream_audio(
    Path(track_id): Path<Uuid>,
    headers: HeaderMap,
    State(state): State<AppState>,
) -> Result<Response, StatusCode> {
    let row = sqlx::query_as::<_, TrackFileRow>(
        "SELECT file_path, codec FROM tracks WHERE id = $1"
    )
    .bind(track_id)
    .fetch_optional(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::NOT_FOUND)?;

    // Validate path is within music root (prevent path traversal).
    let file_path = PathBuf::from(&row.file_path);
    let music_root = PathBuf::from(&state.music_root);
    if !file_path.starts_with(&music_root) {
        return Err(StatusCode::FORBIDDEN);
    }

    let file = tokio::fs::File::open(&file_path)
        .await
        .map_err(|_| StatusCode::NOT_FOUND)?;

    let metadata = file.metadata().await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let file_size = metadata.len();

    let content_type = mime_guess::from_path(&file_path)
        .first_or_octet_stream()
        .to_string();

    if let Some(range_hdr) = headers.get(header::RANGE) {
        let range_str = range_hdr.to_str().unwrap_or("");
        if let Some((start, end)) = parse_range(range_str, file_size) {
            let length = end - start + 1;
            let mut file = file;
            file.seek(std::io::SeekFrom::Start(start))
                .await
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

            let limited = tokio::io::AsyncReadExt::take(file, length);
            let stream = ReaderStream::new(limited);

            return Ok(Response::builder()
                .status(StatusCode::PARTIAL_CONTENT)
                .header(header::CONTENT_TYPE, content_type)
                .header(header::ACCEPT_RANGES, "bytes")
                .header(header::CONTENT_RANGE, format!("bytes {start}-{end}/{file_size}"))
                .header(header::CONTENT_LENGTH, length.to_string())
                .body(Body::from_stream(stream))
                .unwrap());
        }
        return Err(StatusCode::RANGE_NOT_SATISFIABLE);
    }

    let stream = ReaderStream::new(file);
    Ok(Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, content_type)
        .header(header::ACCEPT_RANGES, "bytes")
        .header(header::CONTENT_LENGTH, file_size.to_string())
        .body(Body::from_stream(stream))
        .unwrap())
}

fn parse_range(range: &str, file_size: u64) -> Option<(u64, u64)> {
    let range = range.strip_prefix("bytes=")?;
    if range.contains(',') { return None; } // reject multi-range
    let mut parts = range.splitn(2, '-');
    let start: u64 = parts.next()?.trim().parse().ok()?;
    let end_str = parts.next()?.trim();
    let end: u64 = if end_str.is_empty() {
        file_size.saturating_sub(1)
    } else {
        end_str.parse().ok()?
    };
    if start > end || end >= file_size { return None; }
    Some((start, end))
}
