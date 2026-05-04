use sqlx::FromRow;
use tonic::{Request, Response, Status};
use uuid::Uuid;
use crate::grpc::proto::{
    scan_service_server::ScanService,
    TriggerScanRequest, TriggerScanResponse,
    GetScanJobRequest, GetScanJobResponse,
};
use crate::state::AppState;

pub struct ScanServiceImpl {
    pub state: AppState,
}

#[derive(FromRow)]
struct ScanJobRow {
    id: Uuid,
    status: String,
    total_files: Option<i32>,
    scanned_files: i32,
    error_msg: Option<String>,
}

#[tonic::async_trait]
impl ScanService for ScanServiceImpl {
    async fn trigger_scan(
        &self,
        request: Request<TriggerScanRequest>,
    ) -> Result<Response<TriggerScanResponse>, Status> {
        let root_path = request.into_inner().root_path;
        if root_path.is_empty() {
            return Err(Status::invalid_argument("root_path is required"));
        }

        let job_id: Uuid = sqlx::query_scalar(
            "INSERT INTO scan_jobs (root_path, status, started_at) VALUES ($1, 'running', now()) RETURNING id"
        )
        .bind(&root_path)
        .fetch_one(&self.state.db)
        .await
        .map_err(db_err)?;

        let state = self.state.clone();
        let path = root_path.clone();
        tokio::spawn(async move {
            run_scan(state, job_id, path).await;
        });

        Ok(Response::new(TriggerScanResponse { job_id: job_id.to_string() }))
    }

    async fn get_scan_job(
        &self,
        request: Request<GetScanJobRequest>,
    ) -> Result<Response<GetScanJobResponse>, Status> {
        let job_id: Uuid = request.into_inner().job_id.parse()
            .map_err(|_| Status::invalid_argument("invalid job_id"))?;

        let row = sqlx::query_as::<_, ScanJobRow>(
            "SELECT id, status, total_files, scanned_files, error_msg FROM scan_jobs WHERE id = $1"
        )
        .bind(job_id)
        .fetch_optional(&self.state.db)
        .await
        .map_err(db_err)?
        .ok_or_else(|| Status::not_found("scan job not found"))?;

        Ok(Response::new(GetScanJobResponse {
            job_id: row.id.to_string(),
            status: row.status,
            total_files: row.total_files.unwrap_or(0),
            scanned_files: row.scanned_files,
            error_msg: row.error_msg.unwrap_or_default(),
        }))
    }
}

async fn run_scan(state: AppState, job_id: Uuid, root_path: String) {
    use walkdir::WalkDir;

    let audio_exts = ["mp3", "flac", "ogg", "opus", "m4a", "aac", "wav", "aiff", "ape", "wv"];

    let files: Vec<std::path::PathBuf> = WalkDir::new(&root_path)
        .follow_links(true)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
        .filter(|e| {
            e.path().extension()
                .and_then(|ext| ext.to_str())
                .map(|ext| audio_exts.contains(&ext.to_lowercase().as_str()))
                .unwrap_or(false)
        })
        .map(|e| e.into_path())
        .collect();

    let total = files.len() as i32;

    let _ = sqlx::query("UPDATE scan_jobs SET total_files = $2 WHERE id = $1")
        .bind(job_id)
        .bind(total)
        .execute(&state.db)
        .await;

    for (i, path) in files.iter().enumerate() {
        let path_str = path.to_string_lossy().to_string();
        let scanned = (i + 1) as i32;

        // Update scanned_files count periodically to avoid hammering the DB.
        if scanned % 100 == 0 || scanned == total {
            let _ = sqlx::query(
                "UPDATE scan_jobs SET scanned_files = $2 WHERE id = $1"
            )
            .bind(job_id)
            .bind(scanned)
            .execute(&state.db)
            .await;
        }

        let _ = state.scan_tx.send(crate::state::ScanEvent {
            job_id: job_id.to_string(),
            scanned,
            total: Some(total),
            current_file: Some(path_str),
            done: scanned == total,
        });
    }

    let _ = sqlx::query(
        "UPDATE scan_jobs SET status = 'completed', finished_at = now(), scanned_files = $2 WHERE id = $1"
    )
    .bind(job_id)
    .bind(total)
    .execute(&state.db)
    .await;
}

fn db_err(e: sqlx::Error) -> Status {
    tracing::error!("db error: {:?}", e);
    Status::internal("database error")
}
