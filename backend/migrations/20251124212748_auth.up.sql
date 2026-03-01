-- Add up migration script here

CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

CREATE TABLE users (
		id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
		username VARCHAR(50) UNIQUE NOT NULL,
		email VARCHAR(100) UNIQUE NOT NULL,
		password_hash VARCHAR(255) NOT NULL,
		created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE sessions (
  id               UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id          UUID NOT NULL REFERENCES users(id),
  device_info      TEXT,
  ip_address       TEXT, -- Can be INET
  created_at       TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT now(),
  last_used_at     TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT now(),
  current_refresh_token_hash TEXT NOT NULL,         -- hashed current refresh token (e.g. SHA-256 or HMAC)
  token_family_id  UUID NOT NULL DEFAULT gen_random_uuid(),  -- group id used for reuse detection across rotations
  expires_at       TIMESTAMP WITH TIME ZONE NOT NULL,  -- session expiration
  revoked          BOOLEAN NOT NULL DEFAULT false,
  revoked_at       TIMESTAMP WITH TIME ZONE
);

CREATE TABLE refresh_token_history (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  session_id UUID REFERENCES sessions(id) NOT NULL,
  token_hash TEXT NOT NULL,
  created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT now(),
  replaced_by UUID NULL, -- id of token that replaced this one (for rooted chain)
  used BOOLEAN NOT NULL DEFAULT false,
  used_at TIMESTAMP WITH TIME ZONE
);

CREATE INDEX idx_session_user_id ON sessions(user_id);
CREATE INDEX idx_refresh_token_history_token_hash ON refresh_token_history(token_hash);

CREATE TABLE password_reset_tokens (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id UUID NOT NULL REFERENCES users(id),
  token_hash TEXT NOT NULL UNIQUE,
  created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT now(),
  expires_at TIMESTAMP WITH TIME ZONE NOT NULL,
  used BOOLEAN NOT NULL DEFAULT false,
  used_at TIMESTAMP WITH TIME ZONE
);

CREATE INDEX idx_password_reset_tokens_user_id ON password_reset_tokens(user_id);
CREATE INDEX idx_password_reset_tokens_token_hash ON password_reset_tokens(token_hash);

