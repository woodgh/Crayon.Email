-- A tenant may register a name before its DNS proves ownership. Until the ownership TXT
-- verifies, the domain neither sends nor takes local delivery away from the real mail host.
ALTER TABLE domains ADD COLUMN pending INTEGER NOT NULL DEFAULT 0 CHECK(pending IN (0,1));
