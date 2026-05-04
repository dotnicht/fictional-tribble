CREATE TABLE scan_jobs (
    id             UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    root_path      TEXT NOT NULL,
    status         TEXT NOT NULL DEFAULT 'pending',
    total_files    INT,
    scanned_files  INT NOT NULL DEFAULT 0,
    error_msg      TEXT,
    started_at     TIMESTAMPTZ,
    finished_at    TIMESTAMPTZ,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now()
);
