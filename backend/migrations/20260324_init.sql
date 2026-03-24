-- Enable UUID extension
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- Users Table
CREATE TABLE IF NOT EXISTS users (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    username TEXT UNIQUE NOT NULL,
    password_hash TEXT NOT NULL,
    public_key TEXT, -- Base64 X25519 Public Key for E2EE
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW()
);

-- Teams Table
CREATE TABLE IF NOT EXISTS teams (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name TEXT NOT NULL,
    owner_id UUID REFERENCES users(id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ DEFAULT NOW()
);

-- Team Members Table
CREATE TABLE IF NOT EXISTS team_members (
    team_id UUID REFERENCES teams(id) ON DELETE CASCADE,
    user_id UUID REFERENCES users(id) ON DELETE CASCADE,
    role TEXT DEFAULT 'member', -- 'admin', 'member'
    PRIMARY KEY (team_id, user_id)
);

-- Sync Entities Table (The actual host/script data)
CREATE TABLE IF NOT EXISTS sync_entities (
    id UUID PRIMARY KEY, -- The original host/script ID
    user_id UUID REFERENCES users(id) ON DELETE CASCADE,
    entity_type TEXT NOT NULL, -- 'host', 'script'
    data JSONB NOT NULL,
    version INT NOT NULL DEFAULT 1,
    content_hash TEXT NOT NULL,
    modified_at TIMESTAMPTZ NOT NULL,
    created_at TIMESTAMPTZ DEFAULT NOW()
);

-- Team Grants Table (E2EE SDKs for shared entities)
CREATE TABLE IF NOT EXISTS team_grants (
    team_id UUID REFERENCES teams(id) ON DELETE CASCADE,
    entity_id UUID REFERENCES sync_entities(id) ON DELETE CASCADE,
    user_id UUID REFERENCES users(id) ON DELETE CASCADE,
    encrypted_sdk TEXT NOT NULL, -- The SDK encrypted with user's PK
    sdk_iv TEXT NOT NULL,
    PRIMARY KEY (team_id, entity_id, user_id)
);

-- Indices for performance
CREATE INDEX IF NOT EXISTS idx_sync_user ON sync_entities(user_id);
CREATE INDEX IF NOT EXISTS idx_team_members_user ON team_members(user_id);
