ALTER TABLE projects ADD COLUMN proxy_prefix TEXT;

CREATE TABLE IF NOT EXISTS workbench_settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

INSERT OR IGNORE INTO workbench_settings (key, value) VALUES ('listen_port', '7363');
