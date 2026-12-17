CREATE TABLE IF NOT EXISTS domain_requests (
    principal INTEGER NOT NULL REFERENCES principals(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    secret TEXT NOT NULL,
    registration TEXT NOT NULL,
    PRIMARY KEY(principal, name)
);
