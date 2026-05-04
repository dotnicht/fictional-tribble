CREATE TABLE artists (
    id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name       TEXT NOT NULL,
    name_sort  TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT uq_artists_name UNIQUE (name)
);

CREATE INDEX idx_artists_name_sort ON artists (name_sort);
