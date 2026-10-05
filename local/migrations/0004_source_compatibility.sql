ALTER TABLE projects ADD COLUMN header_filters TEXT;
ALTER TABLE swagger_sources ADD COLUMN weight INTEGER NOT NULL DEFAULT 0;
ALTER TABLE swagger_sources ADD COLUMN route_prefix TEXT;
ALTER TABLE swagger_sources ADD COLUMN source_type TEXT NOT NULL DEFAULT 'STABLE';
ALTER TABLE swagger_sources ADD COLUMN cache_policy TEXT NOT NULL DEFAULT 'FALLBACK';
ALTER TABLE swagger_sources ADD COLUMN authenticator_type TEXT NOT NULL DEFAULT 'NONE';
ALTER TABLE swagger_sources ADD COLUMN sso_session_url TEXT;
ALTER TABLE swagger_sources ADD COLUMN sso_token_url TEXT;
ALTER TABLE swagger_sources ADD COLUMN sso_app_id TEXT;
ALTER TABLE swagger_sources ADD COLUMN sso_session_account_field TEXT;
ALTER TABLE swagger_sources ADD COLUMN sso_session_app_id_field TEXT;
ALTER TABLE swagger_sources ADD COLUMN sso_session_code_json_path TEXT;
ALTER TABLE swagger_sources ADD COLUMN sso_token_session_code_field TEXT;
ALTER TABLE swagger_sources ADD COLUMN sso_token_app_id_field TEXT;
ALTER TABLE swagger_sources ADD COLUMN sso_token_json_path TEXT;
ALTER TABLE swagger_sources ADD COLUMN fail_count INTEGER NOT NULL DEFAULT 0;
ALTER TABLE swagger_sources ADD COLUMN last_heartbeat_at TEXT;
ALTER TABLE swagger_sources ADD COLUMN last_heartbeat_status TEXT;
ALTER TABLE swagger_sources ADD COLUMN last_fetched_at TEXT;

CREATE INDEX IF NOT EXISTS idx_swagger_sources_project_weight
    ON swagger_sources(project_id, weight DESC, id ASC);
