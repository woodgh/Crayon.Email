ALTER TABLE saas_oauth_transactions ADD COLUMN link_id TEXT;
ALTER TABLE saas_oauth_transactions ADD COLUMN link_ticket TEXT;
CREATE UNIQUE INDEX saas_one_provider_per_user ON saas_auth_accounts(provider,user_id);
