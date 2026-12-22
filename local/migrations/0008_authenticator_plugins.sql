CREATE TABLE authenticator_plugins (
    id TEXT PRIMARY KEY,
    manifest_json TEXT NOT NULL,
    script TEXT NOT NULL,
    enabled INTEGER NOT NULL DEFAULT 1,
    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
CREATE TABLE authenticator_profiles (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    plugin_id TEXT NOT NULL REFERENCES authenticator_plugins(id) ON DELETE RESTRICT,
    name TEXT NOT NULL,
    binding_key TEXT NOT NULL UNIQUE,
    params_json TEXT NOT NULL,
    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    UNIQUE(plugin_id, name)
);
ALTER TABLE swagger_sources ADD COLUMN authenticator_profile_id INTEGER REFERENCES authenticator_profiles(id) ON DELETE RESTRICT;
