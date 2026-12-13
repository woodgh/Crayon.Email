CREATE TABLE IF NOT EXISTS mail_images (
    token TEXT PRIMARY KEY CHECK(length(token) BETWEEN 16 AND 128),
    owner INTEGER NOT NULL REFERENCES principals(id) ON DELETE CASCADE,
    content_type TEXT NOT NULL CHECK(content_type IN ('image/png', 'image/jpeg', 'image/gif', 'image/webp')),
    data BLOB NOT NULL CHECK(length(data) BETWEEN 1 AND 5242880),
    created_at INTEGER NOT NULL DEFAULT (unixepoch())
);
