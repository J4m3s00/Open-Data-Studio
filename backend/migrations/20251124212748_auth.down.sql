-- Add down migration script here
DROP INDEX IF EXISTS idx_password_reset_tokens_user_id;
DROP INDEX IF EXISTS idx_password_reset_tokens_token_hash;
DROP INDEX IF EXISTS idx_session_user_id;
DROP INDEX IF EXISTS idx_refresh_token_history_token_hash;

DROP TABLE IF EXISTS password_reset_tokens;
DROP TABLE IF EXISTS refresh_token_history;
DROP TABLE IF EXISTS sessions;
DROP TABLE IF EXISTS users;
