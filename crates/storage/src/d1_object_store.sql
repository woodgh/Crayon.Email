CREATE TABLE IF NOT EXISTS originals (
    id TEXT PRIMARY KEY,
    bytes INTEGER NOT NULL CHECK (bytes >= 0),
    sha256 BLOB CHECK (sha256 IS NULL OR (typeof(sha256) = 'blob' AND length(sha256) = 32))
);
CREATE TABLE IF NOT EXISTS crayon_mail_envelopes (
    original TEXT PRIMARY KEY REFERENCES originals(id) ON DELETE CASCADE,
    summary TEXT NOT NULL
);
