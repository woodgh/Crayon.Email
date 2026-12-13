CREATE TABLE web_mail_creators (
    account INTEGER PRIMARY KEY REFERENCES accounts ON DELETE CASCADE,
    creator INTEGER NOT NULL REFERENCES principals ON DELETE CASCADE
);
CREATE INDEX web_mail_creators_principal ON web_mail_creators(creator, account);

-- Attached personal mailboxes retain the principal's independent dashboard login.
-- Historical invite redemptions have the same audit event as direct provisioning.
INSERT INTO web_mail_creators(account,creator)
SELECT a.id,a.owner FROM accounts a
JOIN principals p ON p.id=a.owner JOIN domains d ON d.id=a.domain
WHERE a.invited=0 AND p.login<>a.local||'@'||d.name
AND (p.server_admin=1 OR EXISTS(SELECT 1 FROM tenants t WHERE t.principal=p.id));
