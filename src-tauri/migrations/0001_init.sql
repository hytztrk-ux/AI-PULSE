PRAGMA journal_mode = WAL;
PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS schema_migrations (
    version INTEGER PRIMARY KEY,
    applied_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS account_groups (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    sort_order INTEGER NOT NULL DEFAULT 0,
    created_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS accounts (
    id TEXT PRIMARY KEY,
    provider_id TEXT NOT NULL,
    display_name TEXT NOT NULL,
    account_identifier TEXT,
    account_mode TEXT NOT NULL CHECK (account_mode IN ('subscription', 'api', 'hybrid')),
    auth_method TEXT NOT NULL CHECK (auth_method IN ('api_key', 'admin_key', 'oauth', 'cli_local', 'session', 'manual')),
    credential_ref TEXT,
    region TEXT,
    group_id TEXT REFERENCES account_groups(id) ON DELETE SET NULL,
    sort_order INTEGER NOT NULL DEFAULT 0,
    is_enabled INTEGER NOT NULL DEFAULT 1,
    show_in_widget INTEGER NOT NULL DEFAULT 1,
    connection_status TEXT NOT NULL DEFAULT 'disconnected'
        CHECK (connection_status IN ('connected', 'degraded', 'disconnected', 'manual_only')),
    last_sync_at INTEGER,
    last_verified_at INTEGER,
    last_error_code TEXT,
    config_json TEXT NOT NULL DEFAULT '{}',
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS subscriptions (
    id TEXT PRIMARY KEY,
    account_id TEXT NOT NULL UNIQUE REFERENCES accounts(id) ON DELETE CASCADE,
    plan_name TEXT NOT NULL,
    billing_cycle TEXT NOT NULL CHECK (billing_cycle IN ('monthly', 'yearly', 'custom', 'free')),
    price_amount REAL NOT NULL DEFAULT 0.0,
    currency TEXT NOT NULL DEFAULT 'USD',
    renewal_date INTEGER,
    auto_renew INTEGER NOT NULL DEFAULT 1,
    notes TEXT,
    updated_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS quota_buckets (
    id TEXT PRIMARY KEY,
    account_id TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    bucket_key TEXT NOT NULL,
    label TEXT NOT NULL,
    category TEXT NOT NULL CHECK (category IN ('subscription_quota', 'api_balance', 'api_spend_limit')),
    window_type TEXT NOT NULL CHECK (window_type IN ('hourly', 'five_hour', 'daily', 'weekly', 'monthly', 'lifetime', 'custom')),
    model_id TEXT,
    unit TEXT NOT NULL CHECK (unit IN ('tokens', 'requests', 'messages', 'credits', 'usd', 'cny', 'eur', 'try', 'percent')),
    limit_value REAL,
    used_value REAL,
    remaining_value REAL,
    remaining_percent REAL,
    reset_at INTEGER,
    data_status TEXT NOT NULL CHECK (data_status IN ('verified', 'estimated', 'manual', 'unavailable', 'disconnected')),
    updated_at INTEGER NOT NULL,
    UNIQUE(account_id, bucket_key)
);

CREATE TABLE IF NOT EXISTS usage_snapshots (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    account_id TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    bucket_key TEXT NOT NULL,
    category TEXT NOT NULL,
    model_id TEXT,
    unit TEXT NOT NULL,
    used_value REAL,
    remaining_value REAL,
    remaining_percent REAL,
    data_status TEXT NOT NULL,
    recorded_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS api_spend_records (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    account_id TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    period_start INTEGER NOT NULL,
    period_end INTEGER NOT NULL,
    model_id TEXT,
    input_tokens INTEGER,
    output_tokens INTEGER,
    cached_tokens INTEGER,
    request_count INTEGER,
    spend_amount REAL,
    balance_remaining REAL,
    currency TEXT NOT NULL DEFAULT 'USD',
    data_status TEXT NOT NULL,
    recorded_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS sync_state (
    account_id TEXT PRIMARY KEY REFERENCES accounts(id) ON DELETE CASCADE,
    consecutive_failures INTEGER NOT NULL DEFAULT 0,
    next_retry_at INTEGER,
    last_duration_ms INTEGER,
    last_http_status INTEGER,
    last_message TEXT
);

CREATE TABLE IF NOT EXISTS notification_rules (
    id TEXT PRIMARY KEY,
    account_id TEXT REFERENCES accounts(id) ON DELETE CASCADE,
    event_type TEXT NOT NULL CHECK (event_type IN (
        'quota_below_pct',
        'quota_exhausted',
        'quota_reset',
        'subscription_renewal_soon',
        'api_balance_low',
        'account_disconnected'
    )),
    threshold_value REAL,
    is_enabled INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE IF NOT EXISTS notification_history (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    account_id TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    event_type TEXT NOT NULL,
    dedup_key TEXT NOT NULL UNIQUE,
    title TEXT NOT NULL,
    body TEXT NOT NULL,
    is_read INTEGER NOT NULL DEFAULT 0,
    sent_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS app_settings (
    key TEXT PRIMARY KEY,
    value_json TEXT NOT NULL,
    updated_at INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_accounts_sort ON accounts(sort_order ASC, created_at ASC);
CREATE INDEX IF NOT EXISTS idx_quota_account ON quota_buckets(account_id);
CREATE INDEX IF NOT EXISTS idx_snapshots_account_time ON usage_snapshots(account_id, recorded_at DESC);
CREATE INDEX IF NOT EXISTS idx_api_spend_account_period ON api_spend_records(account_id, period_start DESC);
CREATE INDEX IF NOT EXISTS idx_notif_history_sent ON notification_history(sent_at DESC);
