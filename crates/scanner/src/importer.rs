use sqlx::PgPool;
use shared::models::TrackMetadata;

pub const BATCH_SIZE: usize = 200;

pub struct Importer {
    pool: PgPool,
}

impl Importer {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Upsert a batch of track metadata records. Returns (inserted, skipped) counts.
    pub async fn upsert_batch(&self, batch: &[TrackMetadata]) -> anyhow::Result<(usize, usize)> {
        let mut inserted = 0usize;
        let mut skipped = 0usize;

        // Check which files have changed since last scan (mtime comparison).
        let paths: Vec<&str> = batch.iter().map(|m| m.file_path.as_str()).collect();
        let existing: Vec<(String, i64)> = sqlx::query_as(
            "SELECT file_path, file_mtime FROM tracks WHERE file_path = ANY($1)"
        )
        .bind(&paths as &[&str])
        .fetch_all(&self.pool)
        .await?;

        let mtime_map: std::collections::HashMap<String, i64> = existing
            .into_iter()
            .collect();

        for meta in batch {
            if let Some(&existing_mtime) = mtime_map.get(&meta.file_path) {
                if existing_mtime == meta.file_mtime {
                    skipped += 1;
                    continue;
                }
            }

            if let Err(e) = self.upsert_one(meta).await {
                tracing::warn!("failed to upsert {}: {}", meta.file_path, e);
            } else {
                inserted += 1;
            }
        }

        Ok((inserted, skipped))
    }

    async fn upsert_one(&self, meta: &TrackMetadata) -> anyhow::Result<()> {
        let mut tx = self.pool.begin().await?;

        // Resolve or create artist.
        let artist_name = meta.album_artist.as_deref().or(meta.artist.as_deref());
        let artist_id: Option<uuid::Uuid> = if let Some(name) = artist_name {
            let name_sort = sort_name(name);
            let id: uuid::Uuid = sqlx::query_scalar(
                r#"INSERT INTO artists (name, name_sort)
                   VALUES ($1, $2)
                   ON CONFLICT (name) DO UPDATE SET name_sort = EXCLUDED.name_sort
                   RETURNING id"#,
            )
            .bind(name)
            .bind(name_sort)
            .fetch_one(&mut *tx)
            .await?;
            Some(id)
        } else {
            None
        };

        // Resolve or create album.
        let album_id: Option<uuid::Uuid> = if let Some(album_title) = &meta.album {
            let id: uuid::Uuid = sqlx::query_scalar(
                r#"INSERT INTO albums (title, title_sort, artist_id, year)
                   VALUES ($1, $2, $3, $4)
                   ON CONFLICT (title, artist_id) DO UPDATE SET year = EXCLUDED.year
                   RETURNING id"#,
            )
            .bind(album_title)
            .bind(album_title) // title_sort same as title for now
            .bind(artist_id)
            .bind(meta.year.map(|y| y as i16))
            .fetch_one(&mut *tx)
            .await?;
            Some(id)
        } else {
            None
        };

        // Resolve or create genre.
        let genre_id: Option<uuid::Uuid> = if let Some(genre_name) = &meta.genre {
            let id: uuid::Uuid = sqlx::query_scalar(
                "INSERT INTO genres (name) VALUES ($1) ON CONFLICT (name) DO UPDATE SET name = EXCLUDED.name RETURNING id"
            )
            .bind(genre_name)
            .fetch_one(&mut *tx)
            .await?;
            Some(id)
        } else {
            None
        };

        let title = meta.title.clone().unwrap_or_else(|| "Unknown".to_string());

        sqlx::query(
            r#"INSERT INTO tracks
               (file_path, file_size, file_mtime, duration_secs, title, title_sort,
                track_number, disc_number, artist_id, album_id, genre_id, year,
                bitrate_kbps, sample_rate, channels, codec, replay_gain, updated_at)
               VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, now())
               ON CONFLICT (file_path) DO UPDATE SET
                 file_size     = EXCLUDED.file_size,
                 file_mtime    = EXCLUDED.file_mtime,
                 duration_secs = EXCLUDED.duration_secs,
                 title         = EXCLUDED.title,
                 title_sort    = EXCLUDED.title_sort,
                 track_number  = EXCLUDED.track_number,
                 disc_number   = EXCLUDED.disc_number,
                 artist_id     = EXCLUDED.artist_id,
                 album_id      = EXCLUDED.album_id,
                 genre_id      = EXCLUDED.genre_id,
                 year          = EXCLUDED.year,
                 bitrate_kbps  = EXCLUDED.bitrate_kbps,
                 sample_rate   = EXCLUDED.sample_rate,
                 channels      = EXCLUDED.channels,
                 codec         = EXCLUDED.codec,
                 replay_gain   = EXCLUDED.replay_gain,
                 updated_at    = now()"#,
        )
        .bind(&meta.file_path)
        .bind(meta.file_size)
        .bind(meta.file_mtime)
        .bind(meta.duration_secs)
        .bind(&title)
        .bind(&title) // title_sort
        .bind(meta.track_number.map(|n| n as i16))
        .bind(meta.disc_number.map(|n| n as i16))
        .bind(artist_id)
        .bind(album_id)
        .bind(genre_id)
        .bind(meta.year.map(|y| y as i16))
        .bind(meta.bitrate_kbps.map(|b| b as i16))
        .bind(meta.sample_rate.map(|r| r as i32))
        .bind(meta.channels.map(|c| c as i16))
        .bind(&meta.codec)
        .bind(meta.replay_gain)
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;
        Ok(())
    }
}

pub const fn batch_size() -> usize {
    BATCH_SIZE
}

fn sort_name(name: &str) -> String {
    for article in &["The ", "A ", "An "] {
        if let Some(rest) = name.strip_prefix(article) {
            return format!("{}, {}", rest, article.trim());
        }
    }
    name.to_string()
}
