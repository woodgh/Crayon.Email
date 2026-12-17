CREATE TABLE IF NOT EXISTS billing_customers (
    principal INTEGER PRIMARY KEY REFERENCES principals(id) ON DELETE CASCADE,
    external_id TEXT NOT NULL UNIQUE DEFAULT (lower(hex(randomblob(16))))
);
