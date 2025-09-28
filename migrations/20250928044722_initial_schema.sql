-- Users table to store Discord user information
CREATE TABLE IF NOT EXISTS users (
    id INTEGER PRIMARY KEY,
    discord_id TEXT NOT NULL UNIQUE,
    username TEXT NOT NULL,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

-- Timers table to store user timers
CREATE TABLE IF NOT EXISTS timers (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id INTEGER NOT NULL,
    title TEXT NOT NULL,
    description TEXT,
    channel_id TEXT NOT NULL, -- Discord channel where the timer was created
    guild_id TEXT, -- Discord server ID (null for DMs)
    expires_at DATETIME NOT NULL,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    is_active BOOLEAN DEFAULT TRUE,
    is_notified BOOLEAN DEFAULT FALSE,
    FOREIGN KEY (user_id) REFERENCES users (id) ON DELETE CASCADE
);

-- Index for faster lookups on active timers that need to be checked
CREATE INDEX IF NOT EXISTS idx_timers_active_expires
ON timers (is_active, expires_at)
WHERE is_active = TRUE AND is_notified = FALSE;

-- Index for user's timers
CREATE INDEX IF NOT EXISTS idx_timers_user_id ON timers (user_id);

-- Index for Discord user lookups
CREATE INDEX IF NOT EXISTS idx_users_discord_id ON users (discord_id);
