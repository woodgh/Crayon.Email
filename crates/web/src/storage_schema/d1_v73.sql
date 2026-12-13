CREATE TABLE settings(key TEXT PRIMARY KEY, value TEXT NOT NULL);

CREATE TABLE domains(id INTEGER PRIMARY KEY, name TEXT NOT NULL UNIQUE, active INTEGER NOT NULL DEFAULT 1,
    quota INTEGER NOT NULL CHECK(quota>=0), used INTEGER NOT NULL DEFAULT 0 CHECK(used>=0), daily_limit INTEGER NOT NULL DEFAULT 0 CHECK(daily_limit>=0), send_day INTEGER NOT NULL DEFAULT 0, sent INTEGER NOT NULL DEFAULT 0 CHECK(sent>=0), description TEXT NOT NULL DEFAULT '');

CREATE TABLE principals(id INTEGER PRIMARY KEY, login TEXT NOT NULL UNIQUE, verifier TEXT NOT NULL, server_admin INTEGER NOT NULL DEFAULT 0);

CREATE TABLE domain_admins(principal INTEGER NOT NULL REFERENCES principals, domain INTEGER NOT NULL REFERENCES domains, PRIMARY KEY(principal,domain));

CREATE TABLE accounts(id INTEGER PRIMARY KEY, domain INTEGER NOT NULL REFERENCES domains, owner INTEGER NOT NULL REFERENCES principals,
    local TEXT NOT NULL, active INTEGER NOT NULL DEFAULT 1, quota INTEGER NOT NULL CHECK(quota>=0), used INTEGER NOT NULL DEFAULT 0 CHECK(used>=0), daily_limit INTEGER NOT NULL DEFAULT 0 CHECK(daily_limit>=0), send_day INTEGER NOT NULL DEFAULT 0, sent INTEGER NOT NULL DEFAULT 0 CHECK(sent>=0), invited INTEGER NOT NULL DEFAULT 0 CHECK(invited IN (0,1)), UNIQUE(domain,local));

CREATE TABLE mailboxes(id INTEGER PRIMARY KEY AUTOINCREMENT CHECK(id BETWEEN 1 AND 4294967295), account INTEGER NOT NULL REFERENCES accounts,
    name TEXT NOT NULL, next_uid INTEGER NOT NULL DEFAULT 1, first_recent_uid INTEGER NOT NULL DEFAULT 1, UNIQUE(account,name));

CREATE TABLE originals(id TEXT PRIMARY KEY, bytes INTEGER NOT NULL CHECK(bytes>=0), sha256 BLOB CHECK (sha256 IS NULL OR (typeof(sha256) = 'blob' AND length(sha256) = 32)));

CREATE TABLE entries(mailbox INTEGER NOT NULL REFERENCES mailboxes, uid INTEGER NOT NULL CHECK(uid BETWEEN 1 AND 4294967295),
    original TEXT NOT NULL REFERENCES originals, flags INTEGER NOT NULL DEFAULT 0, internal_date INTEGER NOT NULL DEFAULT 0, internal_offset_minutes INTEGER NOT NULL DEFAULT 0
    CHECK(internal_offset_minutes BETWEEN -1439 AND 1439), PRIMARY KEY(mailbox,uid));

CREATE VIEW active_principals AS
SELECT p.* FROM principals p LEFT JOIN accounts a ON a.owner=p.id LEFT JOIN domains d ON d.id=a.domain
WHERE a.id IS NULL OR (a.active=1 AND d.active=1);

CREATE UNIQUE INDEX accounts_owner ON accounts(owner);

CREATE INDEX mailboxes_account ON mailboxes(account);

CREATE UNIQUE INDEX accounts_domain_id ON accounts(domain,id);

CREATE TABLE local_addresses (
    domain INTEGER NOT NULL,
    local TEXT NOT NULL,
    account INTEGER NOT NULL,
    PRIMARY KEY(domain,local),
    FOREIGN KEY(domain,account) REFERENCES accounts(domain,id) ON DELETE CASCADE
);

CREATE TRIGGER register_primary_address AFTER INSERT ON accounts BEGIN
    INSERT INTO local_addresses(domain,local,account) VALUES(NEW.domain,NEW.local,NEW.id);
END;

CREATE TABLE delivery_queue(
    id INTEGER PRIMARY KEY,
    owner INTEGER NOT NULL REFERENCES principals,
    original TEXT NOT NULL REFERENCES originals,
    sender TEXT NOT NULL,
    recipient TEXT NOT NULL,
    state TEXT NOT NULL DEFAULT 'pending' CHECK(state IN ('pending','sending','delivered','failed','cancelled')),
    attempts INTEGER NOT NULL DEFAULT 0,
    created INTEGER NOT NULL DEFAULT(unixepoch()),
    expires INTEGER NOT NULL DEFAULT(unixepoch()+432000),
    due INTEGER NOT NULL DEFAULT(unixepoch()),
    last_code INTEGER,
    reported INTEGER NOT NULL DEFAULT 0,
    report_due INTEGER NOT NULL DEFAULT 0, last_attempt_at INTEGER, failure_status TEXT CHECK (
    failure_status IS NULL OR (
        failure_status GLOB '[45].[0-9]*.[0-9]*'
        AND failure_status NOT GLOB '*[^0-9.]*'
        AND length(failure_status) - length(replace(failure_status, '.', '')) = 2
        AND length(failure_status) BETWEEN 5 AND 9
    )
),
    UNIQUE(original,recipient)
);

CREATE INDEX delivery_due ON delivery_queue(state,due,id);

CREATE INDEX entries_original ON entries(original);

CREATE TABLE file_gc(id TEXT PRIMARY KEY);

CREATE TRIGGER release_mailbox_entry AFTER DELETE ON entries BEGIN
    UPDATE accounts SET used=used-(SELECT bytes FROM originals WHERE id=OLD.original)
        WHERE id=(SELECT account FROM mailboxes WHERE id=OLD.mailbox);
    UPDATE domains SET used=used-(SELECT bytes FROM originals WHERE id=OLD.original)
        WHERE id=(SELECT a.domain FROM accounts a JOIN mailboxes m ON m.account=a.id WHERE m.id=OLD.mailbox);
    DELETE FROM originals WHERE id=OLD.original
        AND NOT EXISTS(SELECT 1 FROM entries WHERE original=OLD.original)
        AND NOT EXISTS(SELECT 1 FROM delivery_queue WHERE original=OLD.original);
END;

CREATE TRIGGER schedule_file_removal AFTER DELETE ON originals BEGIN
    INSERT OR IGNORE INTO file_gc(id) VALUES(OLD.id);
END;

CREATE TABLE subscriptions (
    account INTEGER NOT NULL REFERENCES accounts ON DELETE CASCADE,
    name TEXT NOT NULL,
    PRIMARY KEY (account, name)
);

CREATE TABLE ui_preferences (
    principal INTEGER PRIMARY KEY REFERENCES principals(id) ON DELETE CASCADE,
    locale TEXT NOT NULL
);

CREATE TABLE catch_all (
    domain INTEGER PRIMARY KEY,
    account INTEGER NOT NULL,
    FOREIGN KEY(domain,account) REFERENCES accounts(domain,id) ON DELETE CASCADE
);

CREATE TABLE sessions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    digest BLOB NOT NULL UNIQUE,
    principal INTEGER NOT NULL REFERENCES principals,
    expires INTEGER NOT NULL,
    created INTEGER,
    source TEXT NOT NULL CHECK(source IN ('unknown','web','imap','smtp'))
, app_password INTEGER REFERENCES app_passwords(id) ON DELETE CASCADE);

CREATE INDEX sessions_principal ON sessions(principal,id);

CREATE INDEX sessions_expiry ON sessions(expires);

CREATE TABLE login_history (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    principal INTEGER NOT NULL REFERENCES principals ON DELETE CASCADE,
    occurred INTEGER NOT NULL DEFAULT(unixepoch()),
    source TEXT NOT NULL CHECK(source IN ('unknown','web','imap','smtp')),
    success INTEGER NOT NULL CHECK(success IN (0,1))
, app_label TEXT);

CREATE INDEX login_history_principal ON login_history(principal,id);

CREATE TABLE domain_dns(
    domain INTEGER PRIMARY KEY REFERENCES domains(id) ON DELETE CASCADE,
    hostname TEXT NOT NULL,
    ipv4 TEXT,
    ipv6 TEXT,
    ipv6_confirmed INTEGER NOT NULL CHECK(ipv6_confirmed IN (0,1) AND (ipv6_confirmed=0 OR ipv6 IS NOT NULL))
, dkim_public BLOB CHECK(dkim_public IS NULL OR length(dkim_public)=32));

CREATE TABLE web_drafts(
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    account INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    revision INTEGER NOT NULL DEFAULT 1,
    updated INTEGER NOT NULL DEFAULT (unixepoch()),
    recipient TEXT NOT NULL, cc TEXT NOT NULL, bcc TEXT NOT NULL,
    subject TEXT NOT NULL, markdown TEXT NOT NULL,
    bytes INTEGER NOT NULL CHECK(bytes>=0)
, plain_text INTEGER NOT NULL DEFAULT 0 CHECK (plain_text IN (0,1)), thread_ids TEXT NOT NULL DEFAULT '');

CREATE INDEX web_drafts_account ON web_drafts(account,id);

CREATE TABLE account_signatures (
    account INTEGER PRIMARY KEY REFERENCES accounts(id) ON DELETE CASCADE,
    markdown TEXT NOT NULL
);

CREATE TABLE sender_rules (
    domain INTEGER NOT NULL REFERENCES domains(id) ON DELETE CASCADE,
    sender TEXT NOT NULL,
    spam INTEGER NOT NULL CHECK(spam IN (0,1)),
    PRIMARY KEY(domain,sender)
) WITHOUT ROWID;

CREATE TABLE search_documents(
    id INTEGER PRIMARY KEY,
    original TEXT NOT NULL UNIQUE REFERENCES originals(id) ON DELETE CASCADE,
    content TEXT NOT NULL
);

CREATE VIRTUAL TABLE message_search USING fts5(content, content='search_documents', content_rowid='id', tokenize='trigram');

CREATE TRIGGER index_search_document AFTER INSERT ON search_documents BEGIN
    INSERT INTO message_search(rowid,content) VALUES(new.id,new.content);
END;

CREATE TRIGGER release_search_document AFTER DELETE ON search_documents BEGIN
    INSERT INTO message_search(message_search,rowid,content) VALUES('delete',old.id,old.content);
END;

CREATE TABLE draft_attachments (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    draft INTEGER NOT NULL REFERENCES web_drafts(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    content BLOB NOT NULL
);

CREATE INDEX draft_attachments_draft ON draft_attachments(draft,id);

CREATE TABLE account_sender_rules (
    account INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    sender TEXT NOT NULL,
    spam INTEGER NOT NULL CHECK(spam IN (0,1)),
    PRIMARY KEY(account,sender)
) WITHOUT ROWID;

CREATE TABLE domain_ownership (
    domain INTEGER PRIMARY KEY REFERENCES domains(id) ON DELETE CASCADE,
    value TEXT NOT NULL UNIQUE,
    verified_at INTEGER
);

CREATE TABLE forward_destinations (
    account INTEGER PRIMARY KEY REFERENCES accounts(id) ON DELETE CASCADE,
    verified TEXT,
    pending TEXT,
    digest BLOB,
    requested_at INTEGER NOT NULL
);

CREATE TABLE forward_routes (
    account INTEGER PRIMARY KEY REFERENCES forward_destinations(account) ON DELETE CASCADE,
    destination TEXT NOT NULL
);

CREATE TABLE forwarded_jobs (
    job INTEGER PRIMARY KEY REFERENCES delivery_queue(id) ON DELETE CASCADE,
    original_sender TEXT NOT NULL
);

CREATE TABLE admin_events (
    id INTEGER PRIMARY KEY,
    occurred INTEGER NOT NULL DEFAULT (unixepoch()),
    actor TEXT NOT NULL,
    action TEXT NOT NULL,
    subject TEXT NOT NULL
);

CREATE TABLE daily_mail_traffic (
    utc_day INTEGER PRIMARY KEY,
    received INTEGER NOT NULL DEFAULT 0 CHECK (received >= 0),
    submitted INTEGER NOT NULL DEFAULT 0 CHECK (submitted >= 0)
);

CREATE TABLE daily_spam_deliveries (
    utc_day INTEGER PRIMARY KEY,
    deliveries INTEGER NOT NULL DEFAULT 0 CHECK (deliveries >= 0)
);

CREATE TABLE dns_verification (
    domain INTEGER PRIMARY KEY REFERENCES domains(id) ON DELETE CASCADE,
    expected TEXT NOT NULL,
    results TEXT NOT NULL,
    checked_at INTEGER NOT NULL
);

CREATE TRIGGER invalidate_dns_verification AFTER UPDATE ON domain_dns
WHEN OLD.hostname IS NOT NEW.hostname OR OLD.ipv4 IS NOT NEW.ipv4
  OR OLD.ipv6 IS NOT NEW.ipv6 OR OLD.ipv6_confirmed IS NOT NEW.ipv6_confirmed
BEGIN
    DELETE FROM dns_verification WHERE domain = NEW.domain;
END;

CREATE TABLE dns_schedule (
    domain INTEGER PRIMARY KEY REFERENCES domain_dns(domain) ON DELETE CASCADE,
    due_at INTEGER NOT NULL,
    failures INTEGER NOT NULL DEFAULT 0,
    lease TEXT
);

CREATE INDEX dns_schedule_due ON dns_schedule(due_at);

CREATE TRIGGER schedule_new_dns AFTER INSERT ON domain_dns BEGIN
    INSERT INTO dns_schedule(domain,due_at) VALUES(NEW.domain,unixepoch()+60);
END;

CREATE TRIGGER reschedule_dns AFTER UPDATE ON domain_dns
WHEN OLD.hostname IS NOT NEW.hostname OR OLD.ipv4 IS NOT NEW.ipv4
  OR OLD.ipv6 IS NOT NEW.ipv6 OR OLD.ipv6_confirmed IS NOT NEW.ipv6_confirmed
BEGIN
    UPDATE dns_schedule SET due_at=unixepoch()+60, failures=0, lease=NULL WHERE domain=NEW.domain;
END;

CREATE TRIGGER reschedule_active_domain AFTER UPDATE OF active ON domains
WHEN OLD.active IS NOT NEW.active BEGIN
    UPDATE dns_schedule SET due_at=unixepoch()+60, failures=0, lease=NULL WHERE domain=NEW.id;
END;

CREATE TABLE inbound_dkim (
    original TEXT PRIMARY KEY REFERENCES originals(id) ON DELETE CASCADE,
    results TEXT NOT NULL
);

CREATE TABLE inbound_spf (
    original TEXT PRIMARY KEY REFERENCES originals(id) ON DELETE CASCADE,
    result TEXT NOT NULL
);

CREATE TABLE inbound_dmarc (
    original TEXT PRIMARY KEY REFERENCES originals(id) ON DELETE CASCADE,
    result TEXT NOT NULL
);

CREATE TABLE domain_mail_traffic (
    domain INTEGER NOT NULL REFERENCES domains(id) ON DELETE CASCADE,
    utc_day INTEGER NOT NULL,
    received INTEGER NOT NULL DEFAULT 0 CHECK(received >= 0),
    submitted INTEGER NOT NULL DEFAULT 0 CHECK(submitted >= 0),
    spam_deliveries INTEGER NOT NULL DEFAULT 0 CHECK(spam_deliveries >= 0),
    PRIMARY KEY(domain, utc_day)
) WITHOUT ROWID;

CREATE TRIGGER start_domain_traffic AFTER INSERT ON domains BEGIN
    INSERT INTO domain_mail_traffic(domain, utc_day) VALUES(NEW.id, unixepoch()/86400);
END;

CREATE TABLE draft_senders (
    draft INTEGER PRIMARY KEY REFERENCES web_drafts(id) ON DELETE CASCADE,
    address TEXT NOT NULL
);

CREATE INDEX delivery_pending_expiry
    ON delivery_queue(state,expires) WHERE state='pending';

CREATE TABLE draft_reply_sources (
    draft INTEGER PRIMARY KEY REFERENCES web_drafts(id) ON DELETE CASCADE,
    mailbox INTEGER NOT NULL,
    uid INTEGER NOT NULL,
    FOREIGN KEY (mailbox, uid) REFERENCES entries(mailbox, uid) ON UPDATE CASCADE ON DELETE CASCADE
);

CREATE INDEX draft_reply_entry ON draft_reply_sources(mailbox, uid);

CREATE TABLE app_passwords (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    principal INTEGER NOT NULL REFERENCES principals(id) ON DELETE CASCADE,
    label TEXT NOT NULL,
    digest BLOB NOT NULL UNIQUE,
    created INTEGER NOT NULL DEFAULT (unixepoch())
);

CREATE INDEX app_password_owner ON app_passwords(principal);

CREATE INDEX session_app_password ON sessions(app_password) WHERE app_password IS NOT NULL;

CREATE TABLE two_factor (
    principal INTEGER PRIMARY KEY REFERENCES principals(id) ON DELETE CASCADE,
    secret TEXT NOT NULL,
    last_counter INTEGER NOT NULL CHECK(last_counter >= 0)
);

CREATE INDEX delivery_state_page ON delivery_queue(state, id);

CREATE INDEX delivery_recipient_page ON delivery_queue(recipient, id);

CREATE TABLE server_sender_rules (
    server INTEGER NOT NULL CHECK(server=1),
    sender TEXT NOT NULL,
    spam INTEGER NOT NULL CHECK(spam IN (0,1)),
    PRIMARY KEY(server,sender)
) WITHOUT ROWID;

CREATE TABLE search_addresses (
    id INTEGER PRIMARY KEY,
    original TEXT NOT NULL UNIQUE REFERENCES originals(id) ON DELETE CASCADE,
    sender TEXT NOT NULL,
    recipient TEXT NOT NULL
);

CREATE VIRTUAL TABLE address_search USING fts5(
    sender, recipient, content='search_addresses', content_rowid='id', tokenize='trigram'
);

CREATE TRIGGER index_search_addresses AFTER INSERT ON search_addresses BEGIN
    INSERT INTO address_search(rowid,sender,recipient) VALUES(new.id,new.sender,new.recipient);
END;

CREATE TRIGGER release_search_addresses AFTER DELETE ON search_addresses BEGIN
    INSERT INTO address_search(address_search,rowid,sender,recipient)
        VALUES('delete',old.id,old.sender,old.recipient);
END;

CREATE TABLE domain_forwarded_traffic (
    domain INTEGER NOT NULL REFERENCES domains(id) ON DELETE CASCADE,
    utc_day INTEGER NOT NULL,
    deliveries INTEGER NOT NULL DEFAULT 0 CHECK(deliveries >= 0),
    PRIMARY KEY(domain, utc_day)
) WITHOUT ROWID;

CREATE TRIGGER start_forwarded_traffic AFTER INSERT ON domains BEGIN
    INSERT INTO domain_forwarded_traffic(domain,utc_day) VALUES(NEW.id,unixepoch()/86400);
END;

CREATE TRIGGER count_forwarded_traffic AFTER INSERT ON forwarded_jobs BEGIN
    INSERT INTO domain_forwarded_traffic(domain,utc_day,deliveries)
        SELECT a.domain,q.created/86400,1 FROM delivery_queue q
        JOIN accounts a ON a.owner=q.owner WHERE q.id=NEW.job
        ON CONFLICT(domain,utc_day) DO UPDATE SET deliveries=deliveries+1;
END;

CREATE TABLE queue_temporary_reply (
    job INTEGER PRIMARY KEY REFERENCES delivery_queue(id) ON DELETE CASCADE,
    status TEXT NOT NULL CHECK (
        status GLOB '4.[0-9]*.[0-9]*' AND status NOT GLOB '*[^0-9.]*'
        AND length(status)-length(replace(status,'.',''))=2
        AND length(status) BETWEEN 5 AND 9
    )
);

CREATE TABLE spam_content_policy (
    id INTEGER PRIMARY KEY CHECK(id = 1),
    threshold INTEGER NOT NULL CHECK(threshold BETWEEN 1 AND 3)
);

CREATE TABLE domain_content_policy (
    domain INTEGER PRIMARY KEY REFERENCES domains(id) ON DELETE CASCADE,
    threshold INTEGER NOT NULL CHECK(typeof(threshold) = 'integer' AND threshold BETWEEN 1 AND 3)
);

CREATE TABLE account_content_policy (
    account INTEGER PRIMARY KEY REFERENCES accounts(id) ON DELETE CASCADE,
    threshold INTEGER NOT NULL CHECK(typeof(threshold) = 'integer' AND threshold BETWEEN 1 AND 3)
);

CREATE TABLE backup_schedule (
    id INTEGER PRIMARY KEY CHECK(id=1),
    minute_utc INTEGER NOT NULL CHECK(minute_utc BETWEEN 0 AND 1439),
    retention_days INTEGER CHECK(retention_days BETWEEN 1 AND 4294967295)
) STRICT;

CREATE TABLE ownership_rechecks (
    domain INTEGER PRIMARY KEY REFERENCES domain_ownership(domain) ON DELETE CASCADE,
    rejected INTEGER NOT NULL DEFAULT 0 CHECK(rejected IN (0,1)),
    due_at INTEGER NOT NULL,
    lease TEXT
);

CREATE INDEX ownership_rechecks_due ON ownership_rechecks(due_at,domain);

CREATE TABLE domain_favicons (
    domain INTEGER PRIMARY KEY REFERENCES domains(id) ON DELETE CASCADE,
    image BLOB NOT NULL CHECK(length(image) <= 262144),
    checked_at INTEGER NOT NULL
);

CREATE TABLE sso_providers (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL CHECK(length(name) BETWEEN 1 AND 64),
    issuer TEXT NOT NULL CHECK(length(issuer) BETWEEN 9 AND 512),
    client_id TEXT NOT NULL CHECK(length(client_id) BETWEEN 1 AND 512),
    client_secret TEXT NOT NULL CHECK(length(client_secret) BETWEEN 1 AND 1024)
);

CREATE TABLE mail_images (
    token TEXT PRIMARY KEY CHECK(length(token) BETWEEN 16 AND 128),
    owner INTEGER NOT NULL REFERENCES principals(id) ON DELETE CASCADE,
    content_type TEXT NOT NULL CHECK(content_type IN ('image/png', 'image/jpeg', 'image/gif', 'image/webp')),
    data BLOB NOT NULL CHECK(length(data) BETWEEN 1 AND 5242880),
    created_at INTEGER NOT NULL DEFAULT (unixepoch())
);

CREATE TABLE draft_html (
    draft INTEGER PRIMARY KEY REFERENCES web_drafts(id) ON DELETE CASCADE,
    html TEXT NOT NULL
);

CREATE TABLE tenants(principal INTEGER PRIMARY KEY REFERENCES principals ON DELETE CASCADE);

CREATE TABLE tenant_domains(domain INTEGER PRIMARY KEY REFERENCES domains ON DELETE CASCADE,
    principal INTEGER NOT NULL REFERENCES tenants(principal) ON DELETE CASCADE);

CREATE INDEX tenant_domains_principal ON tenant_domains(principal);

CREATE TABLE account_mail_traffic (
    account INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    utc_day INTEGER NOT NULL,
    received INTEGER NOT NULL DEFAULT 0,
    submitted INTEGER NOT NULL DEFAULT 0,
    spam_deliveries INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY(account, utc_day)
) WITHOUT ROWID;

CREATE TRIGGER start_account_traffic AFTER INSERT ON accounts BEGIN
    INSERT INTO account_mail_traffic(account,utc_day) VALUES(NEW.id,unixepoch()/86400);
END;

CREATE TABLE mailbox_invites (
    digest BLOB PRIMARY KEY,
    domain INTEGER NOT NULL REFERENCES domains(id) ON DELETE CASCADE,
    issuer INTEGER NOT NULL REFERENCES principals(id) ON DELETE CASCADE,
    expires INTEGER NOT NULL
);

CREATE TABLE registered_domains (
    domain INTEGER PRIMARY KEY REFERENCES domains ON DELETE CASCADE,
    principal INTEGER NOT NULL REFERENCES principals ON DELETE CASCADE
);

CREATE INDEX registered_domains_principal ON registered_domains(principal);

CREATE TABLE account_audit_events (
    event INTEGER PRIMARY KEY REFERENCES admin_events ON DELETE CASCADE,
    principal INTEGER NOT NULL REFERENCES principals ON DELETE CASCADE
);

CREATE INDEX account_audit_principal ON account_audit_events(principal,event);

CREATE TABLE web_mail_creators (
    account INTEGER PRIMARY KEY REFERENCES accounts ON DELETE CASCADE,
    creator INTEGER NOT NULL REFERENCES principals ON DELETE CASCADE
);

CREATE INDEX web_mail_creators_principal ON web_mail_creators(creator, account);

CREATE TABLE berry_schema_version (version INTEGER PRIMARY KEY);
INSERT INTO berry_schema_version VALUES (73);
