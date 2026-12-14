CREATE TABLE IF NOT EXISTS crayon_mail_envelopes (
    original TEXT PRIMARY KEY REFERENCES originals(id) ON DELETE CASCADE,
    summary TEXT NOT NULL
);
