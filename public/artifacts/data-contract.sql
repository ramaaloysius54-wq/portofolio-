-- Contoh untuk PostgreSQL di database uji. Seluruh perubahan di-rollback.
BEGIN;
CREATE TEMP TABLE release_log (
  revision text PRIMARY KEY,
  environment text NOT NULL CHECK (environment IN ('lab','staging','production'))
);
INSERT INTO release_log VALUES ('trial-01','lab');
INSERT INTO release_log VALUES ('trial-01','lab') ON CONFLICT DO NOTHING;
SELECT COUNT(*) AS expected_one FROM release_log;
ROLLBACK;
