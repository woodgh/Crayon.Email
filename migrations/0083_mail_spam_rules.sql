CREATE TABLE IF NOT EXISTS mail_spam_rules (
    account INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    field TEXT NOT NULL CHECK(field IN ('sender','subject')),
    value TEXT NOT NULL,
    PRIMARY KEY(account,field,value)
) WITHOUT ROWID;
