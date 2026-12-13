CREATE TABLE IF NOT EXISTS sso_providers (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL CHECK(length(name) BETWEEN 1 AND 64),
    issuer TEXT NOT NULL CHECK(length(issuer) BETWEEN 9 AND 512),
    client_id TEXT NOT NULL CHECK(length(client_id) BETWEEN 1 AND 512),
    client_secret TEXT NOT NULL CHECK(length(client_secret) BETWEEN 1 AND 1024)
);
