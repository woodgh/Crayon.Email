CREATE TABLE IF NOT EXISTS disabled_tenants (
    principal INTEGER PRIMARY KEY REFERENCES tenants(principal) ON DELETE CASCADE
);
DROP VIEW active_principals;
CREATE VIEW active_principals AS
SELECT p.* FROM principals p
LEFT JOIN accounts a ON a.owner=p.id LEFT JOIN domains d ON d.id=a.domain
WHERE (a.id IS NULL OR (a.active=1 AND d.active=1))
AND NOT EXISTS (SELECT 1 FROM disabled_tenants t WHERE t.principal=p.id);
