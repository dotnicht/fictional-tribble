use std::net::SocketAddr;

#[derive(Debug, Clone)]
pub struct Config {
    pub database_url: String,
    pub http_addr: SocketAddr,
    pub grpc_addr: SocketAddr,
    pub music_root: String,
    pub frontend_dist: String,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        Ok(Self {
            database_url: std::env::var("DATABASE_URL")
                .unwrap_or_else(|_| "postgres://player:player@localhost:5432/player".into()),
            http_addr: std::env::var("HTTP_ADDR")
                .unwrap_or_else(|_| "0.0.0.0:3000".into())
                .parse()?,
            grpc_addr: std::env::var("GRPC_ADDR")
                .unwrap_or_else(|_| "0.0.0.0:3001".into())
                .parse()?,
            music_root: std::env::var("MUSIC_ROOT").unwrap_or_else(|_| "/music".into()),
            frontend_dist: std::env::var("FRONTEND_DIST")
                .unwrap_or_else(|_| "./dist".into()),
        })
    }
}
