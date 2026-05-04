mod walker;
mod tagger;
mod importer;

use clap::Parser;
use rayon::prelude::*;
use sqlx::postgres::PgPoolOptions;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Debug, Parser)]
#[command(name = "scanner", about = "Scan a music library and index it into PostgreSQL")]
struct Args {
    /// Root directory of the music library to scan.
    #[arg(short, long)]
    root: String,

    /// PostgreSQL connection URL (or set DATABASE_URL env var).
    #[arg(short, long)]
    database_url: Option<String>,

    /// Number of parallel tag-extraction threads.
    #[arg(short, long, default_value = "8")]
    threads: usize,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| "scanner=info".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let args = Args::parse();

    let db_url = args.database_url
        .or_else(|| std::env::var("DATABASE_URL").ok())
        .ok_or_else(|| anyhow::anyhow!("--database-url or DATABASE_URL required"))?;

    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&db_url)
        .await?;

    // Run pending migrations before scanning.
    sqlx::migrate!("../../migrations").run(&pool).await?;

    tracing::info!("scanning {}", args.root);
    let files = walker::find_audio_files(&args.root);
    tracing::info!("found {} audio files", files.len());

    let pool = Arc::new(pool);
    let importer = Arc::new(importer::Importer::new((*pool).clone()));
    let scanned = Arc::new(AtomicUsize::new(0));
    let total = files.len();

    rayon::ThreadPoolBuilder::new()
        .num_threads(args.threads)
        .build_global()
        .ok();

    // Extract all metadata in parallel (CPU-bound work).
    let metadata_vec: Vec<_> = files
        .par_iter()
        .filter_map(|path| {
            match tagger::extract_metadata(path) {
                Ok(meta) => Some(meta),
                Err(e) => {
                    tracing::warn!("skipping {:?}: {}", path, e);
                    None
                }
            }
        })
        .collect();

    tracing::info!("extracted metadata for {}/{} files", metadata_vec.len(), total);

    // Upsert in batches (async, back on the tokio runtime).
    let batch_size = importer::batch_size();
    let mut inserted_total = 0usize;
    let mut skipped_total  = 0usize;

    for chunk in metadata_vec.chunks(batch_size) {
        let (inserted, skipped) = importer.upsert_batch(chunk).await?;
        inserted_total += inserted;
        skipped_total  += skipped;
        let done = scanned.fetch_add(chunk.len(), Ordering::Relaxed) + chunk.len();
        tracing::info!("{}/{} processed ({} new, {} unchanged)", done, total, inserted, skipped);
    }

    tracing::info!(
        "scan complete: {} inserted/updated, {} unchanged",
        inserted_total, skipped_total
    );

    Ok(())
}
