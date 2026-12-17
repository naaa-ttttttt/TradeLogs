-- Add migration script here
CREATE TABLE auth_tokens (
    token_id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    purpose VARCHAR(30) NOT NULL,
    token_hash TEXT NOT NULL UNIQUE,
    expires_at TIMESTAMPTZ NOT NULL,
    used_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT auth_tokens_purpose_check
        CHECK (purpose IN ('email_verification', 'password_reset'))
);

CREATE INDEX auth_tokens_user_purpose_idx
    ON auth_tokens (user_id, purpose);
