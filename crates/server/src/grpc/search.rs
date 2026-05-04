use sqlx::FromRow;
use tonic::{Request, Response, Status};
use crate::grpc::proto::{
    search_service_server::SearchService,
    SearchRequest, SearchResponse,
    Artist, Album,
};
use crate::grpc::tracks::{TrackRow, row_to_proto, TRACK_SELECT};
use crate::state::AppState;

pub struct SearchServiceImpl {
    pub state: AppState,
}

#[derive(FromRow)]
struct AlbumRow {
    id: uuid::Uuid,
    title: String,
    title_sort: String,
    year: Option<i16>,
    cover_path: Option<String>,
    artist_id: Option<uuid::Uuid>,
    artist_name: Option<String>,
}

#[derive(FromRow)]
struct ArtistRow {
    id: uuid::Uuid,
    name: String,
    name_sort: String,
}

#[tonic::async_trait]
impl SearchService for SearchServiceImpl {
    async fn search(
        &self,
        request: Request<SearchRequest>,
    ) -> Result<Response<SearchResponse>, Status> {
        let req = request.into_inner();
        if req.query.trim().is_empty() {
            return Ok(Response::new(SearchResponse { tracks: vec![], albums: vec![], artists: vec![] }));
        }
        let limit = req.limit.max(1).min(100) as i64;
        let ilike = format!("%{}%", req.query);

        // Tracks via FTS
        let track_sql = format!(
            "{TRACK_SELECT}
             WHERE t.search_vector @@ websearch_to_tsquery('english', $1)
             ORDER BY ts_rank(t.search_vector, websearch_to_tsquery('english', $1)) DESC
             LIMIT $2"
        );
        let track_rows = sqlx::query_as::<_, TrackRow>(&track_sql)
            .bind(&req.query).bind(limit)
            .fetch_all(&self.state.db)
            .await
            .map_err(db_err)?;

        // Albums by title
        let album_rows = sqlx::query_as::<_, AlbumRow>(
            r#"SELECT a.id, a.title, a.title_sort, a.year, a.cover_path, ar.id AS artist_id, ar.name AS artist_name
               FROM albums a
               LEFT JOIN artists ar ON ar.id = a.artist_id
               WHERE a.title ILIKE $1
               LIMIT $2"#
        )
        .bind(&ilike).bind(limit)
        .fetch_all(&self.state.db)
        .await
        .map_err(db_err)?;

        // Artists by name
        let artist_rows = sqlx::query_as::<_, ArtistRow>(
            "SELECT id, name, name_sort FROM artists WHERE name ILIKE $1 LIMIT $2"
        )
        .bind(&ilike).bind(limit)
        .fetch_all(&self.state.db)
        .await
        .map_err(db_err)?;

        let tracks = track_rows.into_iter().map(row_to_proto).collect();

        let albums = album_rows.into_iter().map(|r| Album {
            id: r.id.to_string(),
            title: r.title,
            title_sort: r.title_sort,
            artist_id: r.artist_id.map(|id| id.to_string()).unwrap_or_default(),
            artist_name: r.artist_name.unwrap_or_default(),
            year: r.year.map(|y| y as i32).unwrap_or(0),
            has_cover: r.cover_path.is_some(),
        }).collect();

        let artists = artist_rows.into_iter().map(|r| Artist {
            id: r.id.to_string(),
            name: r.name,
            name_sort: r.name_sort,
        }).collect();

        Ok(Response::new(SearchResponse { tracks, albums, artists }))
    }
}

fn db_err(e: sqlx::Error) -> Status {
    tracing::error!("db error: {:?}", e);
    Status::internal("database error")
}
