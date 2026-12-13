-- Preserve the creator for every domain, including those registered by a server administrator.
CREATE TABLE IF NOT EXISTS registered_domains (
    domain INTEGER PRIMARY KEY REFERENCES domains ON DELETE CASCADE,
    principal INTEGER NOT NULL REFERENCES principals ON DELETE CASCADE
);
CREATE INDEX IF NOT EXISTS registered_domains_principal ON registered_domains(principal);
INSERT OR IGNORE INTO registered_domains SELECT domain, principal FROM tenant_domains;
INSERT OR IGNORE INTO registered_domains
SELECT d.id, p.id FROM domains d JOIN principals p ON p.server_admin=1
WHERE p.login=(SELECT actor FROM admin_events WHERE action='domain_created' AND subject=d.name ORDER BY id DESC LIMIT 1);
-- An installation with a single administrator and no creation event predates ownership tracking.
INSERT OR IGNORE INTO registered_domains
SELECT d.id, p.id FROM domains d JOIN principals p ON p.server_admin=1
WHERE (SELECT count(*) FROM principals WHERE server_admin=1)=1
AND NOT EXISTS (SELECT 1 FROM admin_events WHERE action='domain_created' AND subject=d.name);

CREATE TABLE IF NOT EXISTS account_audit_events (
    event INTEGER PRIMARY KEY REFERENCES admin_events ON DELETE CASCADE,
    principal INTEGER NOT NULL REFERENCES principals ON DELETE CASCADE
);
CREATE INDEX IF NOT EXISTS account_audit_principal ON account_audit_events(principal,event);
-- Only backfill identities whose history could not belong to a deleted account.
INSERT OR IGNORE INTO account_audit_events
SELECT e.id,p.id FROM admin_events e JOIN principals p ON p.login=e.actor
WHERE NOT EXISTS (SELECT 1 FROM admin_events old WHERE old.action='account_deleted' AND old.subject=p.login)
AND NOT EXISTS (SELECT 1 FROM admin_events old WHERE old.action='domain_deleted' AND substr(p.login,-length(old.subject)-1)='@'||old.subject);
