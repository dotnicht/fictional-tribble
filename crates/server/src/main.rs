mod config;
mod error;
mod grpc;
mod handlers;
mod state;

use axum::{routing::get, Router};
use sqlx::postgres::PgPoolOptions;
use futures::TryFutureExt;
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::ServeDir;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use grpc::proto::{
    artist_service_server::ArtistServiceServer,
    album_service_server::AlbumServiceServer,
    genre_service_server::GenreServiceServer,
    track_service_server::TrackServiceServer,
    search_service_server::SearchServiceServer,
    playlist_service_server::PlaylistServiceServer,
    scan_service_server::ScanServiceServer,
};
use grpc::{
    artists::ArtistServiceImpl,
    albums::AlbumServiceImpl,
    genres::GenreServiceImpl,
    tracks::TrackServiceImpl,
    search::SearchServiceImpl,
    playlists::PlaylistServiceImpl,
    scan::ScanServiceImpl,
};
use state::AppState;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| "server=info,tower_http=debug".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = config::Config::from_env()?;

    let pool = PgPoolOptions::new()
        .max_connections(20)
        .connect(&config.database_url)
        .await?;

    sqlx::migrate!("../../migrations").run(&pool).await?;
    tracing::info!("migrations applied");

    let state = AppState::new(pool, config.music_root.clone());

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_headers(Any)
        .allow_methods(Any)
        .expose_headers(Any);

    // ── HTTP server (Axum) on port 3000 ─────────────────────────────────────
    // Serves: audio streaming, SSE scan progress, cover art, static frontend
    let http_app = Router::new()
        .route("/health", get(handlers::health::health))
        .route("/stream/:id", get(handlers::stream::stream_audio))
        .route("/events/scan/:job_id", get(handlers::scan_sse::scan_progress_sse))
        .route("/albums/:id/cover", get(handlers::cover::album_cover))
        .fallback_service(ServeDir::new(&config.frontend_dist))
        .with_state(state.clone())
        .layer(cors);

    // ── gRPC server (tonic) on port 3001 ────────────────────────────────────
    // All tonic-web services run here; the frontend calls :3001 for gRPC-Web
    let grpc_server = tonic::transport::Server::builder()
        .accept_http1(true)  // required for gRPC-Web (HTTP/1.1)
        .layer(tonic_web::GrpcWebLayer::new())
        .add_service(ArtistServiceServer::new(ArtistServiceImpl { state: state.clone() }))
        .add_service(AlbumServiceServer::new(AlbumServiceImpl { state: state.clone() }))
        .add_service(GenreServiceServer::new(GenreServiceImpl { state: state.clone() }))
        .add_service(TrackServiceServer::new(TrackServiceImpl { state: state.clone() }))
        .add_service(SearchServiceServer::new(SearchServiceImpl { state: state.clone() }))
        .add_service(PlaylistServiceServer::new(PlaylistServiceImpl { state: state.clone() }))
        .add_service(ScanServiceServer::new(ScanServiceImpl { state }));

    tracing::info!("HTTP server on {}", config.http_addr);
    tracing::info!("gRPC server on {}", config.grpc_addr);

    tokio::try_join!(
        async {
            let listener = tokio::net::TcpListener::bind(config.http_addr).await?;
            axum::serve(listener, http_app).await.map_err(anyhow::Error::from)
        },
        grpc_server.serve(config.grpc_addr).map_err(anyhow::Error::from),
    )?;

    Ok(())
}
