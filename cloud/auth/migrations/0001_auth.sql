CREATE TABLE saas_users (
 id TEXT PRIMARY KEY, email TEXT NOT NULL, name TEXT, avatar_url TEXT,
 created_at INTEGER NOT NULL DEFAULT (unixepoch())
);
CREATE TABLE saas_auth_accounts (
 provider TEXT NOT NULL, subject TEXT NOT NULL,
 user_id TEXT NOT NULL REFERENCES saas_users(id) ON DELETE CASCADE,
 PRIMARY KEY(provider, subject)
);
CREATE TABLE saas_sessions (
 token_hash TEXT PRIMARY KEY, user_id TEXT NOT NULL REFERENCES saas_users(id) ON DELETE CASCADE,
 expires_at INTEGER NOT NULL, created_at INTEGER NOT NULL DEFAULT (unixepoch())
);
CREATE INDEX saas_sessions_expiry ON saas_sessions(expires_at);
CREATE INDEX saas_sessions_user ON saas_sessions(user_id);
CREATE TABLE saas_oauth_transactions (
 state_hash TEXT PRIMARY KEY, browser_hash TEXT NOT NULL, nonce TEXT NOT NULL,
 verifier TEXT NOT NULL, expires_at INTEGER NOT NULL
);
CREATE INDEX saas_oauth_expiry ON saas_oauth_transactions(expires_at);
CREATE TABLE saas_subscriptions (
 user_id TEXT PRIMARY KEY REFERENCES saas_users(id) ON DELETE CASCADE,
 customer_id TEXT, subscription_id TEXT UNIQUE, plan TEXT NOT NULL DEFAULT 'free',
 status TEXT NOT NULL DEFAULT 'active', period_end TEXT, details TEXT, event_at TEXT NOT NULL DEFAULT ''
);
CREATE TABLE saas_polar_events (id TEXT PRIMARY KEY, received_at INTEGER NOT NULL DEFAULT (unixepoch()));
