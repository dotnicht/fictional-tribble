use sqlx::FromRow;
use tonic::{Request, Response, Status};
use crate::grpc::proto::{
    genre_service_server::GenreService,
    ListGenresRequest, ListGenresResponse,
    GetGenreTracksRequest, GetGenreTracksResponse,
    Genre, Pagination,
};
use crate::grpc::tracks::{TrackRow, row_to_proto, TRACK_SELECT};
use crate::state::AppState;

pub struct GenreServiceImpl {
    pub state: AppState,
}

#[derive(FromRow)]
struct GenreRow {
    id: uuid::Uuid,
    name: String,
    track_count: i64,
}

#[tonic::async_trait]
impl GenreService for GenreServiceImpl {
    async fn list_genres(
        &self,
        _request: Request<ListGenresRequest>,
    ) -> Result<Response<ListGenresResponse>, Status> {
        let rows = sqlx::query_as::<_, GenreRow>(
            r#"SELECT g.id, g.name, COUNT(t.id) AS track_count
               FROM genres g
               LEFT JOIN tracks t ON t.genre_id = g.id
               GROUP BY g.id
               ORDER BY g.name"#
        )
        .fetch_all(&self.state.db)
        .await
        .map_err(db_err)?;

        let genres = rows.into_iter().map(|r| Genre {
            id: r.id.to_string(),
            name: r.name,
            track_count: r.track_count as i32,
        }).collect();

        Ok(Response::new(ListGenresResponse { genres }))
    }

    async fn get_genre_tracks(
        &self,
        request: Request<GetGenreTracksRequest>,
    ) -> Result<Response<GetGenreTracksResponse>, Status> {
        let req = request.into_inner();
        let genre_id: uuid::Uuid = req.id.parse()
            .map_err(|_| Status::invalid_argument("invalid genre id"))?;
        let (page, per_page) = pagination(req.pagination);
        let offset = (page * per_page) as i64;
        let limit = per_page as i64;

        let sql = format!(
            "{TRACK_SELECT}
             WHERE t.genre_id = $1
             ORDER BY ar.name_sort, t.title_sort
             LIMIT $2 OFFSET $3"
        );

        let rows = sqlx::query_as::<_, TrackRow>(&sql)
            .bind(genre_id).bind(limit).bind(offset)
            .fetch_all(&self.state.db)
            .await
            .map_err(db_err)?;

        let total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM tracks WHERE genre_id = $1")
            .bind(genre_id)
            .fetch_one(&self.state.db)
            .await
            .map_err(db_err)?;

        Ok(Response::new(GetGenreTracksResponse {
            tracks: rows.into_iter().map(row_to_proto).collect(),
            total: total as i32,
        }))
    }
}

fn pagination(p: Option<Pagination>) -> (i32, i32) {
    let p = p.unwrap_or(Pagination { page: 0, per_page: 50 });
    (p.page.max(0), p.per_page.max(1).min(200))
}

fn db_err(e: sqlx::Error) -> Status {
    tracing::error!("db error: {:?}", e);
    Status::internal("database error")
}
