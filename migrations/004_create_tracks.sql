CREATE TABLE tracks (
    id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    file_path     TEXT NOT NULL UNIQUE,
    file_size     BIGINT NOT NULL,
    file_mtime    BIGINT NOT NULL,
    duration_secs REAL NOT NULL,
    title         TEXT NOT NULL,
    title_sort    TEXT NOT NULL,
    track_number  SMALLINT,
    disc_number   SMALLINT,
    artist_id     UUID REFERENCES artists (id) ON DELETE SET NULL,
    album_id      UUID REFERENCES albums  (id) ON DELETE SET NULL,
    genre_id      UUID REFERENCES genres  (id) ON DELETE SET NULL,
    year          SMALLINT,
    bitrate_kbps  SMALLINT,
    sample_rate   INT,
    channels      SMALLINT,
    codec         TEXT,
    replay_gain   REAL,
    play_count    INT NOT NULL DEFAULT 0,
    last_played   TIMESTAMPTZ,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    search_vector TSVECTOR
);

CREATE INDEX idx_tracks_artist ON tracks (artist_id);
CREATE INDEX idx_tracks_album  ON tracks (album_id);
CREATE INDEX idx_tracks_genre  ON tracks (genre_id);
CREATE INDEX idx_tracks_year   ON tracks (year);
CREATE INDEX idx_tracks_fts    ON tracks USING GIN (search_vector);

CREATE FUNCTION tracks_search_vector_update() RETURNS trigger AS $$
BEGIN
    NEW.search_vector :=
        setweight(to_tsvector('english', coalesce(NEW.title, '')), 'A') ||
        setweight(to_tsvector('english', coalesce(
            (SELECT name FROM artists WHERE id = NEW.artist_id), '')), 'B') ||
        setweight(to_tsvector('english', coalesce(
            (SELECT title FROM albums WHERE id = NEW.album_id), '')), 'C');
    RETURN NEW;
END
$$ LANGUAGE plpgsql;

CREATE TRIGGER trg_tracks_search_vector
    BEFORE INSERT OR UPDATE ON tracks
    FOR EACH ROW EXECUTE FUNCTION tracks_search_vector_update();
