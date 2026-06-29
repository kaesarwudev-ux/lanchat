pub const SCHEMA_SQL: &str = r#"
-- Core Identifiers and Peers
CREATE TABLE IF NOT EXISTS peers (
    peer_id TEXT PRIMARY KEY,
    username TEXT,
    display_name TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'offline',
    last_seen INTEGER NOT NULL,
    ip_address TEXT,
    port INTEGER,
    public_key BLOB,
    app_version TEXT
);

-- Chat Rooms / Channels
CREATE TABLE IF NOT EXISTS channels (
    channel_id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    description TEXT,
    topic TEXT,
    invite_code TEXT UNIQUE,
    creator_id TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    is_direct_message BOOLEAN NOT NULL DEFAULT 0,
    is_public BOOLEAN NOT NULL DEFAULT 1,
    password_hash TEXT
);

-- Channel Memberships
CREATE TABLE IF NOT EXISTS channel_members (
    channel_id TEXT NOT NULL,
    peer_id TEXT NOT NULL,
    role TEXT NOT NULL DEFAULT 'member',
    joined_at INTEGER NOT NULL,
    PRIMARY KEY (channel_id, peer_id),
    FOREIGN KEY (channel_id) REFERENCES channels(channel_id) ON DELETE CASCADE,
    FOREIGN KEY (peer_id) REFERENCES peers(peer_id) ON DELETE CASCADE
);

-- Messages
CREATE TABLE IF NOT EXISTS messages (
    message_id TEXT PRIMARY KEY,
    channel_id TEXT NOT NULL,
    author_id TEXT NOT NULL,
    content TEXT NOT NULL,
    timestamp INTEGER NOT NULL,
    is_delivered BOOLEAN NOT NULL DEFAULT 0,
    is_edited BOOLEAN NOT NULL DEFAULT 0,
    is_deleted BOOLEAN NOT NULL DEFAULT 0,
    reply_to_id TEXT,
    FOREIGN KEY (channel_id) REFERENCES channels(channel_id) ON DELETE CASCADE,
    FOREIGN KEY (author_id) REFERENCES peers(peer_id) ON DELETE CASCADE
);

-- Message Edits History
CREATE TABLE IF NOT EXISTS message_edits (
    edit_id TEXT PRIMARY KEY,
    message_id TEXT NOT NULL,
    old_content TEXT NOT NULL,
    edited_at INTEGER NOT NULL,
    FOREIGN KEY (message_id) REFERENCES messages(message_id) ON DELETE CASCADE
);

-- Reactions
CREATE TABLE IF NOT EXISTS reactions (
    reaction_id TEXT PRIMARY KEY,
    message_id TEXT NOT NULL,
    user_id TEXT NOT NULL,
    emoji TEXT NOT NULL,
    timestamp INTEGER NOT NULL,
    FOREIGN KEY (message_id) REFERENCES messages(message_id) ON DELETE CASCADE,
    FOREIGN KEY (user_id) REFERENCES peers(peer_id) ON DELETE CASCADE,
    UNIQUE(message_id, user_id, emoji)
);

-- Pinned Messages
CREATE TABLE IF NOT EXISTS pinned_messages (
    pin_id TEXT PRIMARY KEY,
    channel_id TEXT NOT NULL,
    message_id TEXT NOT NULL,
    pinned_by TEXT NOT NULL,
    pinned_at INTEGER NOT NULL,
    FOREIGN KEY (channel_id) REFERENCES channels(channel_id) ON DELETE CASCADE,
    FOREIGN KEY (message_id) REFERENCES messages(message_id) ON DELETE CASCADE,
    UNIQUE(channel_id, message_id)
);

-- DM Conversations
CREATE TABLE IF NOT EXISTS dm_conversations (
    dm_id TEXT PRIMARY KEY,
    user_a TEXT NOT NULL,
    user_b TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    last_message_at INTEGER,
    FOREIGN KEY (user_a) REFERENCES peers(peer_id) ON DELETE CASCADE,
    FOREIGN KEY (user_b) REFERENCES peers(peer_id) ON DELETE CASCADE,
    UNIQUE(user_a, user_b)
);

-- Drafts
CREATE TABLE IF NOT EXISTS drafts (
    user_id TEXT NOT NULL,
    channel_id TEXT NOT NULL,
    content TEXT NOT NULL,
    updated_at INTEGER NOT NULL,
    PRIMARY KEY (user_id, channel_id)
);

-- Settings
CREATE TABLE IF NOT EXISTS settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    updated_at INTEGER NOT NULL
);

-- Event Log for Sync
CREATE TABLE IF NOT EXISTS event_log (
    event_id TEXT PRIMARY KEY,
    event_type TEXT NOT NULL,
    payload TEXT NOT NULL,
    timestamp INTEGER NOT NULL,
    vector_clock TEXT,
    channel_id TEXT,
    author_id TEXT
);

-- Sync Cursors
CREATE TABLE IF NOT EXISTS sync_cursors (
    peer_id TEXT NOT NULL,
    channel_id TEXT NOT NULL,
    last_event_id TEXT,
    updated_at INTEGER NOT NULL,
    PRIMARY KEY (peer_id, channel_id)
);

-- Favorites
CREATE TABLE IF NOT EXISTS favorites (
    user_id TEXT NOT NULL,
    channel_id TEXT NOT NULL,
    added_at INTEGER NOT NULL,
    PRIMARY KEY (user_id, channel_id)
);

-- User Profiles (local cache of remote profiles)
CREATE TABLE IF NOT EXISTS user_profiles (
    user_id TEXT PRIMARY KEY,
    username TEXT,
    display_name TEXT,
    color TEXT,
    status TEXT,
    bio TEXT,
    last_updated INTEGER NOT NULL
);

-- Room Categories
CREATE TABLE IF NOT EXISTS room_categories (
    category_id TEXT PRIMARY KEY,
    user_id TEXT NOT NULL,
    name TEXT NOT NULL,
    sort_order INTEGER NOT NULL DEFAULT 0
);

-- Category Rooms
CREATE TABLE IF NOT EXISTS category_rooms (
    category_id TEXT NOT NULL,
    room_id TEXT NOT NULL,
    sort_order INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (category_id, room_id),
    FOREIGN KEY (category_id) REFERENCES room_categories(category_id) ON DELETE CASCADE,
    FOREIGN KEY (room_id) REFERENCES channels(channel_id) ON DELETE CASCADE
);

-- Create indexes for performance
CREATE INDEX IF NOT EXISTS idx_messages_channel ON messages(channel_id);
CREATE INDEX IF NOT EXISTS idx_messages_timestamp ON messages(timestamp);
CREATE INDEX IF NOT EXISTS idx_messages_author ON messages(author_id);
CREATE INDEX IF NOT EXISTS idx_channel_members_peer ON channel_members(peer_id);
CREATE INDEX IF NOT EXISTS idx_reactions_message ON reactions(message_id);
CREATE INDEX IF NOT EXISTS idx_pinned_channel ON pinned_messages(channel_id);
CREATE INDEX IF NOT EXISTS idx_event_log_timestamp ON event_log(timestamp);
CREATE INDEX IF NOT EXISTS idx_event_log_channel ON event_log(channel_id);
CREATE INDEX IF NOT EXISTS idx_sync_cursors_peer ON sync_cursors(peer_id);
CREATE INDEX IF NOT EXISTS idx_dm_conversations_users ON dm_conversations(user_a, user_b);
CREATE INDEX IF NOT EXISTS idx_user_profiles_username ON user_profiles(username);
"#;

pub const MIGRATION_V2: &str = r#"
-- Add vector_clock column if missing
ALTER TABLE event_log ADD COLUMN vector_clock TEXT;
ALTER TABLE event_log ADD COLUMN channel_id TEXT;
ALTER TABLE event_log ADD COLUMN author_id TEXT;
"#;
