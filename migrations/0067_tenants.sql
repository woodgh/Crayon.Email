-- Sign-up no longer adds an account to a domain. A visitor becomes a tenant: a sign-in with no
-- mailbox that registers and manages its own domains. Whether sign-up is open is one server-wide
-- setting (settings.key='signup_open'), so the per-domain switch goes away.
DROP TABLE IF EXISTS domain_signup;
CREATE TABLE IF NOT EXISTS tenants(principal INTEGER PRIMARY KEY REFERENCES principals ON DELETE CASCADE);
CREATE TABLE IF NOT EXISTS tenant_domains(domain INTEGER PRIMARY KEY REFERENCES domains ON DELETE CASCADE,
    principal INTEGER NOT NULL REFERENCES tenants(principal) ON DELETE CASCADE);
CREATE INDEX IF NOT EXISTS tenant_domains_principal ON tenant_domains(principal);
