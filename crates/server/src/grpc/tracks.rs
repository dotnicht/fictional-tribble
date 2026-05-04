use chrono::{DateTime, Utc};
use sqlx::FromRow;
use tonic::{Request, Response, Status};
use uuid::Uuid;
use crate::grpc::proto::{
    track_service_server::TrackService,
    ListTracksRequest, ListTracksResponse,
    GetTrackRequest, GetTrackResponse,
    UpdateTrackRequest, UpdateTrackResponse,
    DeleteTrackRequest, DeleteTrackResponse,
    RecordPlayRequest, RecordPlayResponse,
    Track, Pagination,
};
use crate::state::AppState;

/// Flat DB row returned by the standard track JOIN query.
#[derive(Debug, FromRow)]
pub struct TrackRow {
    pub id: Uuid,
    pub title: String,
    pub title_sort: String,
    pub track_number: Option<i16>,
    pub disc_number: Option<i16>,
    pub year: Option<i16>,
    pub duration_secs: f32,
    pub bitrate_kbps: Option<i16>,
    pub codec: Option<String>,
    pub play_count: i32,
    pub last_played: Option<DateTime<Utc>>,
    pub artist_id: Option<Uuid>,
    pub artist_name: Option<String>,
    pub album_id: Option<Uuid>,
    pub album_title: Option<String>,
    pub genre_id: Option<Uuid>,
    pub genre_name: Option<String>,
}

pub const TRACK_SELECT: &str = r#"
    SELECT t.id, t.title, t.title_sort, t.track_number, t.disc_number, t.year,
           t.duration_secs, t.bitrate_kbps, t.codec, t.play_count, t.last_played,
           ar.id AS artist_id, ar.name AS artist_name,
           al.id AS album_id, al.title AS album_title,
           g.id AS genre_id, g.name AS genre_name
    FROM tracks t
    LEFT JOIN artists ar ON ar.id = t.artist_id
    LEFT JOIN albums  al ON al.id = t.album_id
    LEFT JOIN genres  g  ON g.id  = t.genre_id
"#;

pub fn row_to_proto(r: TrackRow) -> Track {
    Track {
        id: r.id.to_string(),
        title: r.title,
        title_sort: r.title_sort,
        track_number: r.track_number.map(|n| n as i32).unwrap_or(0),
        disc_number: r.disc_number.map(|n| n as i32).unwrap_or(0),
        year: r.year.map(|y| y as i32).unwrap_or(0),
        duration_secs: r.duration_secs,
        bitrate_kbps: r.bitrate_kbps.map(|b| b as i32).unwrap_or(0),
        codec: r.codec.unwrap_or_default(),
        play_count: r.play_count,
        last_played: r.last_played.map(|t| t.to_rfc3339()).unwrap_or_default(),
        artist_id: r.artist_id.map(|id| id.to_string()).unwrap_or_default(),
        artist_name: r.artist_name.unwrap_or_default(),
        album_id: r.album_id.map(|id| id.to_string()).unwrap_or_default(),
        album_title: r.album_title.unwrap_or_default(),
        genre_id: r.genre_id.map(|id| id.to_string()).unwrap_or_default(),
        genre_name: r.genre_name.unwrap_or_default(),
    }
}

// Keep the old free function name so it compiles if referenced elsewhere.
#[allow(clippy::too_many_arguments)]
pub fn track_row_to_proto(
    id: Uuid, title: String, title_sort: String,
    track_number: Option<i16>, disc_number: Option<i16>, year: Option<i16>,
    duration_secs: f32, bitrate_kbps: Option<i16>, codec: Option<String>,
    play_count: i32, last_played: Option<DateTime<Utc>>,
    artist_id: Option<Uuid>, artist_name: Option<String>,
    album_id: Option<Uuid>, album_title: Option<String>,
    genre_id: Option<Uuid>, genre_name: Option<String>,
) -> Track {
    row_to_proto(TrackRow {
        id, title, title_sort, track_number, disc_number, year,
        duration_secs, bitrate_kbps, codec, play_count, last_played,
        artist_id, artist_name, album_id, album_title, genre_id, genre_name,
    })
}

pub struct TrackServiceImpl {
    pub state: AppState,
}

#[tonic::async_trait]
impl TrackService for TrackServiceImpl {
    async fn list_tracks(
        &self,
        request: Request<ListTracksRequest>,
    ) -> Result<Response<ListTracksResponse>, Status> {
        let req = request.into_inner();
        let (page, per_page) = pagination(req.pagination);
        let offset = (page * per_page) as i64;
        let limit = per_page as i64;

        let artist_id: Option<Uuid> = parse_opt_uuid(&req.artist_id)?;
        let album_id: Option<Uuid>  = parse_opt_uuid(&req.album_id)?;
        let genre_id: Option<Uuid>  = parse_opt_uuid(&req.genre_id)?;
        let year: Option<i16>       = if req.year == 0 { None } else { Some(req.year as i16) };

        let sql = format!(
            "{TRACK_SELECT}
             WHERE ($3::uuid    IS NULL OR t.artist_id = $3)
               AND ($4::uuid    IS NULL OR t.album_id  = $4)
               AND ($5::uuid    IS NULL OR t.genre_id  = $5)
               AND ($6::smallint IS NULL OR t.year     = $6)
             ORDER BY ar.name_sort, al.title_sort, t.disc_number, t.track_number, t.title_sort
             LIMIT $1 OFFSET $2"
        );

        let rows = sqlx::query_as::<_, TrackRow>(&sql)
            .bind(limit).bind(offset)
            .bind(artist_id).bind(album_id).bind(genre_id).bind(year)
            .fetch_all(&self.state.db)
            .await
            .map_err(db_err)?;

        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM tracks t
             WHERE ($1::uuid IS NULL OR t.artist_id = $1)
               AND ($2::uuid IS NULL OR t.album_id  = $2)
               AND ($3::uuid IS NULL OR t.genre_id  = $3)
               AND ($4::smallint IS NULL OR t.year  = $4)"
        )
        .bind(artist_id).bind(album_id).bind(genre_id).bind(year)
        .fetch_one(&self.state.db)
        .await
        .map_err(db_err)?;

        Ok(Response::new(ListTracksResponse {
            tracks: rows.into_iter().map(row_to_proto).collect(),
            total: total as i32,
        }))
    }

    async fn get_track(
        &self,
        request: Request<GetTrackRequest>,
    ) -> Result<Response<GetTrackResponse>, Status> {
        let id: Uuid = request.into_inner().id.parse()
            .map_err(|_| Status::invalid_argument("invalid track id"))?;

        let row = sqlx::query_as::<_, TrackRow>(&format!("{TRACK_SELECT} WHERE t.id = $1"))
            .bind(id)
            .fetch_optional(&self.state.db)
            .await
            .map_err(db_err)?
            .ok_or_else(|| Status::not_found("track not found"))?;

        Ok(Response::new(GetTrackResponse { track: Some(row_to_proto(row)) }))
    }

    async fn update_track(
        &self,
        request: Request<UpdateTrackRequest>,
    ) -> Result<Response<UpdateTrackResponse>, Status> {
        let req = request.into_inner();
        let id: Uuid = req.id.parse()
            .map_err(|_| Status::invalid_argument("invalid track id"))?;

        sqlx::query(
            "UPDATE tracks SET
               title        = COALESCE($2, title),
               track_number = COALESCE($3::smallint, track_number),
               disc_number  = COALESCE($4::smallint, disc_number),
               year         = COALESCE($5::smallint, year),
               updated_at   = now()
             WHERE id = $1"
        )
        .bind(id)
        .bind(req.title)
        .bind(req.track_number.map(|n| n as i16))
        .bind(req.disc_number.map(|n| n as i16))
        .bind(req.year.map(|y| y as i16))
        .execute(&self.state.db)
        .await
        .map_err(db_err)?;

        let row = sqlx::query_as::<_, TrackRow>(&format!("{TRACK_SELECT} WHERE t.id = $1"))
            .bind(id)
            .fetch_one(&self.state.db)
            .await
            .map_err(db_err)?;

        Ok(Response::new(UpdateTrackResponse { track: Some(row_to_proto(row)) }))
    }

    async fn delete_track(
        &self,
        request: Request<DeleteTrackRequest>,
    ) -> Result<Response<DeleteTrackResponse>, Status> {
        let id: Uuid = request.into_inner().id.parse()
            .map_err(|_| Status::invalid_argument("invalid track id"))?;

        sqlx::query("DELETE FROM tracks WHERE id = $1")
            .bind(id)
            .execute(&self.state.db)
            .await
            .map_err(db_err)?;

        Ok(Response::new(DeleteTrackResponse {}))
    }

    async fn record_play(
        &self,
        request: Request<RecordPlayRequest>,
    ) -> Result<Response<RecordPlayResponse>, Status> {
        let id: Uuid = request.into_inner().id.parse()
            .map_err(|_| Status::invalid_argument("invalid track id"))?;

        let play_count: i32 = sqlx::query_scalar(
            "UPDATE tracks SET play_count = play_count + 1, last_played = now() WHERE id = $1 RETURNING play_count"
        )
        .bind(id)
        .fetch_optional(&self.state.db)
        .await
        .map_err(db_err)?
        .ok_or_else(|| Status::not_found("track not found"))?;

        Ok(Response::new(RecordPlayResponse { play_count }))
    }
}

fn pagination(p: Option<Pagination>) -> (i32, i32) {
    let p = p.unwrap_or(Pagination { page: 0, per_page: 50 });
    (p.page.max(0), p.per_page.max(1).min(200))
}

fn parse_opt_uuid(s: &str) -> Result<Option<Uuid>, Status> {
    if s.is_empty() { return Ok(None); }
    s.parse::<Uuid>().map(Some)
        .map_err(|_| Status::invalid_argument("invalid uuid"))
}

fn db_err(e: sqlx::Error) -> Status {
    tracing::error!("db error: {:?}", e);
    Status::internal("database error")
}
