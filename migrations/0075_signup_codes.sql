CREATE TABLE IF NOT EXISTS signup_codes (
    email TEXT PRIMARY KEY,
    challenge BLOB NOT NULL,
    verifier BLOB NOT NULL,
    issued INTEGER NOT NULL,
    remaining INTEGER NOT NULL CHECK (remaining BETWEEN 0 AND 5)
);
CREATE INDEX IF NOT EXISTS signup_codes_issued ON signup_codes(issued);
