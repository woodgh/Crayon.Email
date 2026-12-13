CREATE TABLE IF NOT EXISTS berry_original_chunks (
            original TEXT NOT NULL REFERENCES originals(id) ON DELETE CASCADE,
            part INTEGER NOT NULL CHECK(part >= 0),
            content BLOB NOT NULL CHECK(typeof(content)='blob' AND length(content) BETWEEN 1 AND 65536),
            PRIMARY KEY(original,part)) WITHOUT ROWID;
