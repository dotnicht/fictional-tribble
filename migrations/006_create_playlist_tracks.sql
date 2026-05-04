CREATE TABLE playlist_tracks (
    playlist_id UUID NOT NULL REFERENCES playlists (id) ON DELETE CASCADE,
    track_id    UUID NOT NULL REFERENCES tracks    (id) ON DELETE CASCADE,
    position    INT  NOT NULL,
    added_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (playlist_id, track_id)
);

CREATE INDEX idx_playlist_tracks_pos ON playlist_tracks (playlist_id, position);
