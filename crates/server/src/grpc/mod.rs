pub mod tracks;
pub mod albums;
pub mod artists;
pub mod genres;
pub mod search;
pub mod playlists;
pub mod scan;

// Include prost-generated code.
pub mod proto {
    tonic::include_proto!("music");
}
