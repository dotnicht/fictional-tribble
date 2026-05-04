use axum::{
    body::Body,
    extract::{Path, State},
    http::{header, StatusCode},
    response::Response,
};
use sqlx::FromRow;
use tokio_util::io::ReaderStream;
use uuid::Uuid;
use crate::state::AppState;

#[derive(FromRow)]
struct AlbumCoverRow {
    cover_path: Option<String>,
}

pub async fn album_cover(
    Path(album_id): Path<Uuid>,
    State(state): State<AppState>,
) -> Result<Response, StatusCode> {
    let row = sqlx::query_as::<_, AlbumCoverRow>(
        "SELECT cover_path FROM albums WHERE id = $1"
    )
    .bind(album_id)
    .fetch_optional(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::NOT_FOUND)?;

    let cover_path = row.cover_path.ok_or(StatusCode::NOT_FOUND)?;
    let file = tokio::fs::File::open(&cover_path)
        .await
        .map_err(|_| StatusCode::NOT_FOUND)?;

    let content_type = mime_guess::from_path(&cover_path)
        .first_or(mime_guess::mime::IMAGE_JPEG)
        .to_string();

    let stream = ReaderStream::new(file);

    Ok(Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, content_type)
        .header(header::ETAG, format!("\"{}\"", album_id))
        .header(header::CACHE_CONTROL, "public, max-age=86400")
        .body(Body::from_stream(stream))
        .unwrap())
}
