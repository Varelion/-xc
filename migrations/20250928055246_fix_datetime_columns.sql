-- Add migration script here
-- Drop the existing tables and recreate with proper types
DROP TABLE IF EXISTS timers;
DROP TABLE IF EXISTS users;

-- Users table with TEXT for datetime columns
CREATE TABLE users (
    id INTEGER PRIMARY KEY,
    discord_id TEXT NOT NULL UNIQUE,
    username TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Timers table with TEXT for datetime columns
CREATE TABLE timers (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id INTEGER NOT NULL,
    title TEXT NOT NULL,
    description TEXT,
    channel_id TEXT NOT NULL,
    guild_id TEXT,
    expires_at TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    is_active INTEGER NOT NULL DEFAULT 1,
    is_notified INTEGER NOT NULL DEFAULT 0,
    FOREIGN KEY (user_id) REFERENCES users (id) ON DELETE CASCADE
);

-- Recreate indexes
CREATE INDEX idx_timers_active_expires
ON timers (is_active, expires_at)
WHERE is_active = 1 AND is_notified = 0;

CREATE INDEX idx_timers_user_id ON timers (user_id);

CREATE INDEX idx_users_discord_id ON users (discord_id);
