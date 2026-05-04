use sqlx::FromRow;
use tonic::{Request, Response, Status};
use crate::grpc::proto::{
    artist_service_server::ArtistService,
    ListArtistsRequest, ListArtistsResponse,
    GetArtistRequest, GetArtistResponse,
    Artist, Album, Pagination,
};
use crate::state::AppState;

pub struct ArtistServiceImpl {
    pub state: AppState,
}

#[derive(FromRow)]
struct ArtistRow {
    id: uuid::Uuid,
    name: String,
    name_sort: String,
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

#[tonic::async_trait]
impl ArtistService for ArtistServiceImpl {
    async fn list_artists(
        &self,
        request: Request<ListArtistsRequest>,
    ) -> Result<Response<ListArtistsResponse>, Status> {
        let req = request.into_inner();
        let (page, per_page) = pagination(req.pagination);
        let offset = (page * per_page) as i64;
        let limit = per_page as i64;

        let rows = sqlx::query_as::<_, ArtistRow>(
            "SELECT id, name, name_sort FROM artists ORDER BY name_sort LIMIT $1 OFFSET $2"
        )
        .bind(limit).bind(offset)
        .fetch_all(&self.state.db)
        .await
        .map_err(db_err)?;

        let total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM artists")
            .fetch_one(&self.state.db)
            .await
            .map_err(db_err)?;

        let artists = rows.into_iter().map(|r| Artist {
            id: r.id.to_string(),
            name: r.name,
            name_sort: r.name_sort,
        }).collect();

        Ok(Response::new(ListArtistsResponse { artists, total: total as i32 }))
    }

    async fn get_artist(
        &self,
        request: Request<GetArtistRequest>,
    ) -> Result<Response<GetArtistResponse>, Status> {
        let artist_id: uuid::Uuid = request.into_inner().id.parse()
            .map_err(|_| Status::invalid_argument("invalid artist id"))?;

        let row = sqlx::query_as::<_, ArtistRow>(
            "SELECT id, name, name_sort FROM artists WHERE id = $1"
        )
        .bind(artist_id)
        .fetch_optional(&self.state.db)
        .await
        .map_err(db_err)?
        .ok_or_else(|| Status::not_found("artist not found"))?;

        let album_rows = sqlx::query_as::<_, AlbumRow>(
            r#"SELECT a.id, a.title, a.title_sort, a.year, a.cover_path,
                      ar.id AS artist_id, ar.name AS artist_name
               FROM albums a
               LEFT JOIN artists ar ON ar.id = a.artist_id
               WHERE a.artist_id = $1
               ORDER BY a.year, a.title_sort"#,
        )
        .bind(artist_id)
        .fetch_all(&self.state.db)
        .await
        .map_err(db_err)?;

        let artist = Artist { id: row.id.to_string(), name: row.name, name_sort: row.name_sort };

        let albums = album_rows.into_iter().map(|r| Album {
            id: r.id.to_string(),
            title: r.title,
            title_sort: r.title_sort,
            artist_id: r.artist_id.map(|id| id.to_string()).unwrap_or_default(),
            artist_name: r.artist_name.unwrap_or_default(),
            year: r.year.map(|y| y as i32).unwrap_or(0),
            has_cover: r.cover_path.is_some(),
        }).collect();

        Ok(Response::new(GetArtistResponse { artist: Some(artist), albums }))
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
