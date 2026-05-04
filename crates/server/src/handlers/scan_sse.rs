use axum::{
    body::Body,
    extract::{Path, State},
    http::{header, StatusCode},
    response::Response,
};
use futures::StreamExt;
use tokio_stream::wrappers::BroadcastStream;
use crate::state::AppState;

pub async fn scan_progress_sse(
    Path(job_id): Path<String>,
    State(state): State<AppState>,
) -> Result<Response, StatusCode> {
    let rx = state.scan_tx.subscribe();
    let job_id_filter = job_id.clone();

    let stream = BroadcastStream::new(rx)
        .filter_map(move |result| {
            let job_id_filter = job_id_filter.clone();
            async move {
                let event = result.ok()?;
                if event.job_id != job_id_filter {
                    return None;
                }
                let data = serde_json::json!({
                    "scanned": event.scanned,
                    "total": event.total,
                    "current_file": event.current_file,
                    "done": event.done,
                });
                Some(Ok::<_, std::convert::Infallible>(
                    format!("data: {}\n\n", data)
                ))
            }
        });

    let body = Body::from_stream(stream);

    Ok(Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "text/event-stream")
        .header(header::CACHE_CONTROL, "no-cache")
        .header("X-Accel-Buffering", "no")
        .body(body)
        .unwrap())
}
