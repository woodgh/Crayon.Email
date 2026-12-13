CREATE TABLE IF NOT EXISTS berry_mail.berry_original_chunks (
            original TEXT NOT NULL REFERENCES berry_mail.originals(id) ON DELETE CASCADE,
            part INTEGER NOT NULL CHECK(part >= 0),
            content BYTEA NOT NULL CHECK(octet_length(content) BETWEEN 1 AND 65536),
            PRIMARY KEY(original,part));
