use sqlx::FromRow;
use tonic::{Request, Response, Status};
use uuid::Uuid;
use crate::grpc::proto::{
    playlist_service_server::PlaylistService,
    ListPlaylistsRequest, ListPlaylistsResponse,
    CreatePlaylistRequest, CreatePlaylistResponse,
    GetPlaylistRequest, GetPlaylistResponse,
    UpdatePlaylistRequest, UpdatePlaylistResponse,
    DeletePlaylistRequest, DeletePlaylistResponse,
    AddTracksRequest, AddTracksResponse,
    RemoveTrackRequest, RemoveTrackResponse,
    ReorderRequest, ReorderResponse,
    Playlist, Pagination,
};
use crate::grpc::tracks::{TrackRow, row_to_proto, TRACK_SELECT};
use crate::state::AppState;

pub struct PlaylistServiceImpl {
    pub state: AppState,
}

#[derive(FromRow)]
struct PlaylistRow {
    id: Uuid,
    name: String,
    description: Option<String>,
    track_count: i64,
}

fn row_to_playlist(r: PlaylistRow) -> Playlist {
    Playlist {
        id: r.id.to_string(),
        name: r.name,
        description: r.description.unwrap_or_default(),
        track_count: r.track_count as i32,
    }
}

const PLAYLIST_SELECT: &str = r#"
    SELECT p.id, p.name, p.description, COUNT(pt.track_id) AS track_count
    FROM playlists p
    LEFT JOIN playlist_tracks pt ON pt.playlist_id = p.id
"#;

#[tonic::async_trait]
impl PlaylistService for PlaylistServiceImpl {
    async fn list_playlists(
        &self,
        request: Request<ListPlaylistsRequest>,
    ) -> Result<Response<ListPlaylistsResponse>, Status> {
        let req = request.into_inner();
        let (page, per_page) = pagination(req.pagination);
        let sql = format!("{PLAYLIST_SELECT} GROUP BY p.id ORDER BY p.name LIMIT $1 OFFSET $2");
        let rows = sqlx::query_as::<_, PlaylistRow>(&sql)
            .bind(per_page as i64)
            .bind((page * per_page) as i64)
            .fetch_all(&self.state.db)
            .await
            .map_err(db_err)?;

        let total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM playlists")
            .fetch_one(&self.state.db)
            .await
            .map_err(db_err)?;

        Ok(Response::new(ListPlaylistsResponse {
            playlists: rows.into_iter().map(row_to_playlist).collect(),
            total: total as i32,
        }))
    }

    async fn create_playlist(
        &self,
        request: Request<CreatePlaylistRequest>,
    ) -> Result<Response<CreatePlaylistResponse>, Status> {
        let req = request.into_inner();
        let row = sqlx::query_as::<_, PlaylistRow>(
            "INSERT INTO playlists (name, description) VALUES ($1, $2)
             RETURNING id, name, description, 0::bigint AS track_count"
        )
        .bind(&req.name)
        .bind(if req.description.is_empty() { None } else { Some(req.description) })
        .fetch_one(&self.state.db)
        .await
        .map_err(db_err)?;

        Ok(Response::new(CreatePlaylistResponse { playlist: Some(row_to_playlist(row)) }))
    }

    async fn get_playlist(
        &self,
        request: Request<GetPlaylistRequest>,
    ) -> Result<Response<GetPlaylistResponse>, Status> {
        let id: Uuid = request.into_inner().id.parse()
            .map_err(|_| Status::invalid_argument("invalid playlist id"))?;

        let sql = format!("{PLAYLIST_SELECT} WHERE p.id = $1 GROUP BY p.id");
        let row = sqlx::query_as::<_, PlaylistRow>(&sql)
            .bind(id)
            .fetch_optional(&self.state.db)
            .await
            .map_err(db_err)?
            .ok_or_else(|| Status::not_found("playlist not found"))?;

        let track_sql = format!(
            "{TRACK_SELECT}
             JOIN playlist_tracks pt ON pt.track_id = t.id
             WHERE pt.playlist_id = $1
             ORDER BY pt.position"
        );
        let tracks = sqlx::query_as::<_, TrackRow>(&track_sql)
            .bind(id)
            .fetch_all(&self.state.db)
            .await
            .map_err(db_err)?
            .into_iter()
            .map(row_to_proto)
            .collect();

        Ok(Response::new(GetPlaylistResponse {
            playlist: Some(row_to_playlist(row)),
            tracks,
        }))
    }

    async fn update_playlist(
        &self,
        request: Request<UpdatePlaylistRequest>,
    ) -> Result<Response<UpdatePlaylistResponse>, Status> {
        let req = request.into_inner();
        let id: Uuid = req.id.parse()
            .map_err(|_| Status::invalid_argument("invalid playlist id"))?;

        sqlx::query(
            "UPDATE playlists SET name = $2, description = $3, updated_at = now() WHERE id = $1"
        )
        .bind(id).bind(&req.name)
        .bind(if req.description.is_empty() { None } else { Some(&req.description) })
        .execute(&self.state.db)
        .await
        .map_err(db_err)?;

        let sql = format!("{PLAYLIST_SELECT} WHERE p.id = $1 GROUP BY p.id");
        let row = sqlx::query_as::<_, PlaylistRow>(&sql)
            .bind(id)
            .fetch_one(&self.state.db)
            .await
            .map_err(db_err)?;

        Ok(Response::new(UpdatePlaylistResponse { playlist: Some(row_to_playlist(row)) }))
    }

    async fn delete_playlist(
        &self,
        request: Request<DeletePlaylistRequest>,
    ) -> Result<Response<DeletePlaylistResponse>, Status> {
        let id: Uuid = request.into_inner().id.parse()
            .map_err(|_| Status::invalid_argument("invalid playlist id"))?;

        sqlx::query("DELETE FROM playlists WHERE id = $1")
            .bind(id)
            .execute(&self.state.db)
            .await
            .map_err(db_err)?;

        Ok(Response::new(DeletePlaylistResponse {}))
    }

    async fn add_tracks(
        &self,
        request: Request<AddTracksRequest>,
    ) -> Result<Response<AddTracksResponse>, Status> {
        let req = request.into_inner();
        let playlist_id: Uuid = req.playlist_id.parse()
            .map_err(|_| Status::invalid_argument("invalid playlist id"))?;

        let max_pos: Option<i32> = sqlx::query_scalar(
            "SELECT MAX(position) FROM playlist_tracks WHERE playlist_id = $1"
        )
        .bind(playlist_id)
        .fetch_one(&self.state.db)
        .await
        .map_err(db_err)?;

        let mut pos = max_pos.unwrap_or(-1) + 1;

        for track_id_str in req.track_ids {
            let track_id: Uuid = track_id_str.parse()
                .map_err(|_| Status::invalid_argument("invalid track id"))?;
            sqlx::query(
                "INSERT INTO playlist_tracks (playlist_id, track_id, position)
                 VALUES ($1, $2, $3)
                 ON CONFLICT DO NOTHING"
            )
            .bind(playlist_id).bind(track_id).bind(pos)
            .execute(&self.state.db)
            .await
            .map_err(db_err)?;
            pos += 1;
        }

        let count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM playlist_tracks WHERE playlist_id = $1"
        )
        .bind(playlist_id)
        .fetch_one(&self.state.db)
        .await
        .map_err(db_err)?;

        Ok(Response::new(AddTracksResponse { track_count: count as i32 }))
    }

    async fn remove_track(
        &self,
        request: Request<RemoveTrackRequest>,
    ) -> Result<Response<RemoveTrackResponse>, Status> {
        let req = request.into_inner();
        let playlist_id: Uuid = req.playlist_id.parse()
            .map_err(|_| Status::invalid_argument("invalid playlist id"))?;
        let track_id: Uuid = req.track_id.parse()
            .map_err(|_| Status::invalid_argument("invalid track id"))?;

        sqlx::query(
            "DELETE FROM playlist_tracks WHERE playlist_id = $1 AND track_id = $2"
        )
        .bind(playlist_id).bind(track_id)
        .execute(&self.state.db)
        .await
        .map_err(db_err)?;

        Ok(Response::new(RemoveTrackResponse {}))
    }

    async fn reorder(
        &self,
        request: Request<ReorderRequest>,
    ) -> Result<Response<ReorderResponse>, Status> {
        let req = request.into_inner();
        let playlist_id: Uuid = req.playlist_id.parse()
            .map_err(|_| Status::invalid_argument("invalid playlist id"))?;

        let mut tx = self.state.db.begin().await.map_err(db_err)?;

        for item in req.positions {
            let track_id: Uuid = item.track_id.parse()
                .map_err(|_| Status::invalid_argument("invalid track id"))?;
            sqlx::query(
                "UPDATE playlist_tracks SET position = $3 WHERE playlist_id = $1 AND track_id = $2"
            )
            .bind(playlist_id).bind(track_id).bind(item.position)
            .execute(&mut *tx)
            .await
            .map_err(db_err)?;
        }

        tx.commit().await.map_err(db_err)?;
        Ok(Response::new(ReorderResponse {}))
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
