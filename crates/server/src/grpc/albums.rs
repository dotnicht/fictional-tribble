use tonic::{Request, Response, Status};
use crate::grpc::proto::{
    album_service_server::AlbumService,
    ListAlbumsRequest, ListAlbumsResponse,
    GetAlbumRequest, GetAlbumResponse,
    Album, Track, Pagination,
};
use crate::grpc::tracks::{TrackRow, row_to_proto, TRACK_SELECT};
use crate::state::AppState;

pub struct AlbumServiceImpl {
    pub state: AppState,
}

#[derive(sqlx::FromRow)]
struct AlbumRow {
    id: uuid::Uuid,
    title: String,
    title_sort: String,
    year: Option<i16>,
    cover_path: Option<String>,
    artist_id: Option<uuid::Uuid>,
    artist_name: Option<String>,
}

fn album_row_to_proto(r: AlbumRow) -> Album {
    Album {
        id: r.id.to_string(),
        title: r.title,
        title_sort: r.title_sort,
        artist_id: r.artist_id.map(|id| id.to_string()).unwrap_or_default(),
        artist_name: r.artist_name.unwrap_or_default(),
        year: r.year.map(|y| y as i32).unwrap_or(0),
        has_cover: r.cover_path.is_some(),
    }
}

const ALBUM_SELECT: &str = r#"
    SELECT a.id, a.title, a.title_sort, a.year, a.cover_path, ar.id AS artist_id, ar.name AS artist_name
    FROM albums a
    LEFT JOIN artists ar ON ar.id = a.artist_id
"#;

#[tonic::async_trait]
impl AlbumService for AlbumServiceImpl {
    async fn list_albums(
        &self,
        request: Request<ListAlbumsRequest>,
    ) -> Result<Response<ListAlbumsResponse>, Status> {
        let req = request.into_inner();
        let (page, per_page) = pagination(req.pagination);
        let offset = (page * per_page) as i64;
        let limit = per_page as i64;

        let artist_filter: Option<uuid::Uuid> = parse_opt_uuid(&req.artist_id)?;
        let year_filter: Option<i16> = if req.year == 0 { None } else { Some(req.year as i16) };

        let sql = format!(
            "{ALBUM_SELECT}
             WHERE ($3::uuid IS NULL OR a.artist_id = $3)
               AND ($4::smallint IS NULL OR a.year = $4)
             ORDER BY a.title_sort
             LIMIT $1 OFFSET $2"
        );

        let rows = sqlx::query_as::<_, AlbumRow>(&sql)
            .bind(limit).bind(offset).bind(artist_filter).bind(year_filter)
            .fetch_all(&self.state.db)
            .await
            .map_err(db_err)?;

        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM albums WHERE ($1::uuid IS NULL OR artist_id = $1) AND ($2::smallint IS NULL OR year = $2)"
        )
        .bind(artist_filter).bind(year_filter)
        .fetch_one(&self.state.db)
        .await
        .map_err(db_err)?;

        Ok(Response::new(ListAlbumsResponse {
            albums: rows.into_iter().map(album_row_to_proto).collect(),
            total: total as i32,
        }))
    }

    async fn get_album(
        &self,
        request: Request<GetAlbumRequest>,
    ) -> Result<Response<GetAlbumResponse>, Status> {
        let album_id: uuid::Uuid = request.into_inner().id.parse()
            .map_err(|_| Status::invalid_argument("invalid album id"))?;

        let row = sqlx::query_as::<_, AlbumRow>(&format!("{ALBUM_SELECT} WHERE a.id = $1"))
            .bind(album_id)
            .fetch_optional(&self.state.db)
            .await
            .map_err(db_err)?
            .ok_or_else(|| Status::not_found("album not found"))?;

        let tracks = fetch_album_tracks(&self.state, album_id).await?;
        Ok(Response::new(GetAlbumResponse {
            album: Some(album_row_to_proto(row)),
            tracks,
        }))
    }
}

pub async fn fetch_album_tracks(state: &AppState, album_id: uuid::Uuid) -> Result<Vec<Track>, Status> {
    let sql = format!("{TRACK_SELECT} WHERE t.album_id = $1 ORDER BY t.disc_number, t.track_number");
    let rows = sqlx::query_as::<_, TrackRow>(&sql)
        .bind(album_id)
        .fetch_all(&state.db)
        .await
        .map_err(db_err)?;
    Ok(rows.into_iter().map(row_to_proto).collect())
}

fn pagination(p: Option<Pagination>) -> (i32, i32) {
    let p = p.unwrap_or(Pagination { page: 0, per_page: 50 });
    (p.page.max(0), p.per_page.max(1).min(200))
}

fn parse_opt_uuid(s: &str) -> Result<Option<uuid::Uuid>, Status> {
    if s.is_empty() { return Ok(None); }
    s.parse::<uuid::Uuid>().map(Some)
        .map_err(|_| Status::invalid_argument("invalid uuid"))
}

fn db_err(e: sqlx::Error) -> Status {
    tracing::error!("db error: {:?}", e);
    Status::internal("database error")
}
