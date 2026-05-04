CREATE TABLE albums (
    id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    title      TEXT NOT NULL,
    title_sort TEXT NOT NULL,
    artist_id  UUID REFERENCES artists (id) ON DELETE SET NULL,
    year       SMALLINT,
    cover_path TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT uq_albums_title_artist UNIQUE (title, artist_id)
);

CREATE INDEX idx_albums_artist ON albums (artist_id);
CREATE INDEX idx_albums_year   ON albums (year);
