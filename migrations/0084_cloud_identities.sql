-- Keep a tombstone when an operator removes the local tenant.
CREATE TABLE IF NOT EXISTS cloud_identities (
    cloud_id TEXT PRIMARY KEY,
    principal INTEGER UNIQUE REFERENCES principals(id) ON DELETE SET NULL
);
