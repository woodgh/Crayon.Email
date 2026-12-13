CREATE TABLE IF NOT EXISTS account_mail_traffic (
    account INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    utc_day INTEGER NOT NULL,
    received INTEGER NOT NULL DEFAULT 0,
    submitted INTEGER NOT NULL DEFAULT 0,
    spam_deliveries INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY(account, utc_day)
) WITHOUT ROWID;
INSERT OR IGNORE INTO account_mail_traffic(account,utc_day) SELECT id,unixepoch()/86400 FROM accounts;
CREATE TRIGGER IF NOT EXISTS start_account_traffic AFTER INSERT ON accounts BEGIN
    INSERT INTO account_mail_traffic(account,utc_day) VALUES(NEW.id,unixepoch()/86400);
END;
