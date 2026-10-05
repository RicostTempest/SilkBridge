CREATE TABLE IF NOT EXISTS st_project (
    id BIGINT PRIMARY KEY AUTO_INCREMENT,
    name VARCHAR(128) NOT NULL,
    description VARCHAR(512) NULL,
    base_path VARCHAR(256) NULL,
    header_filters TEXT NULL,
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    deleted TINYINT NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS st_swagger_source (
    id BIGINT PRIMARY KEY AUTO_INCREMENT,
    project_id BIGINT NOT NULL,
    name VARCHAR(128) NOT NULL,
    url VARCHAR(1024) NOT NULL,
    auth_header VARCHAR(64) NULL,
    enabled TINYINT NOT NULL DEFAULT 1,
    weight INT NOT NULL DEFAULT 0,
    route_prefix VARCHAR(128) NULL,
    source_type VARCHAR(16) NOT NULL DEFAULT 'STABLE',
    cache_policy VARCHAR(16) NOT NULL DEFAULT 'STRICT',
    authenticator_type VARCHAR(32) NOT NULL DEFAULT 'NONE',
    sso_session_url VARCHAR(1024) NULL,
    sso_token_url VARCHAR(1024) NULL,
    sso_app_id VARCHAR(128) NULL,
    sso_session_account_field VARCHAR(128) NULL,
    sso_session_app_id_field VARCHAR(128) NULL,
    sso_session_code_json_path VARCHAR(256) NULL,
    sso_token_session_code_field VARCHAR(128) NULL,
    sso_token_app_id_field VARCHAR(128) NULL,
    sso_token_json_path VARCHAR(256) NULL,
    cached_swagger_json LONGTEXT NULL,
    cached_at DATETIME NULL,
    last_fetch_status VARCHAR(16) NULL,
    last_fetch_error TEXT NULL,
    fail_count INT NOT NULL DEFAULT 0,
    last_heartbeat_at DATETIME NULL,
    last_heartbeat_status VARCHAR(16) NULL,
    last_fetched_at DATETIME NULL,
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    deleted TINYINT NOT NULL DEFAULT 0,
    INDEX idx_source_project (project_id),
    CONSTRAINT fk_source_project FOREIGN KEY (project_id) REFERENCES st_project (id)
);

SET @current_schema = DATABASE();

SET @add_authenticator_columns = (
    SELECT IF(
        EXISTS (
            SELECT 1 FROM INFORMATION_SCHEMA.COLUMNS
            WHERE TABLE_SCHEMA = @current_schema
              AND TABLE_NAME = 'st_swagger_source'
              AND COLUMN_NAME = 'authenticator_type'
        ),
        'SELECT 1',
        'ALTER TABLE st_swagger_source
            ADD COLUMN authenticator_type VARCHAR(32) NOT NULL DEFAULT ''NONE'' AFTER cache_policy,
            ADD COLUMN sso_session_url VARCHAR(1024) NULL AFTER authenticator_type,
            ADD COLUMN sso_token_url VARCHAR(1024) NULL AFTER sso_session_url,
            ADD COLUMN sso_app_id VARCHAR(128) NULL AFTER sso_token_url,
            ADD COLUMN sso_session_account_field VARCHAR(128) NULL AFTER sso_app_id,
            ADD COLUMN sso_session_app_id_field VARCHAR(128) NULL AFTER sso_session_account_field,
            ADD COLUMN sso_session_code_json_path VARCHAR(256) NULL AFTER sso_session_app_id_field,
            ADD COLUMN sso_token_session_code_field VARCHAR(128) NULL AFTER sso_session_code_json_path,
            ADD COLUMN sso_token_app_id_field VARCHAR(128) NULL AFTER sso_token_session_code_field,
            ADD COLUMN sso_token_json_path VARCHAR(256) NULL AFTER sso_token_app_id_field'
    )
);
PREPARE stmt_add_authenticator_columns FROM @add_authenticator_columns;
EXECUTE stmt_add_authenticator_columns;
DEALLOCATE PREPARE stmt_add_authenticator_columns;

SET @add_project_header_filters = (
    SELECT IF(
        EXISTS (
            SELECT 1
            FROM INFORMATION_SCHEMA.COLUMNS
            WHERE TABLE_SCHEMA = @current_schema
              AND TABLE_NAME = 'st_project'
              AND COLUMN_NAME = 'header_filters'
        ),
        'SELECT 1',
        'ALTER TABLE st_project ADD COLUMN header_filters TEXT NULL AFTER base_path'
    )
);
PREPARE stmt_add_project_header_filters FROM @add_project_header_filters;
EXECUTE stmt_add_project_header_filters;
DEALLOCATE PREPARE stmt_add_project_header_filters;

SET @add_source_weight = (
    SELECT IF(
        EXISTS (
            SELECT 1
            FROM INFORMATION_SCHEMA.COLUMNS
            WHERE TABLE_SCHEMA = @current_schema
              AND TABLE_NAME = 'st_swagger_source'
              AND COLUMN_NAME = 'weight'
        ),
        'SELECT 1',
        'ALTER TABLE st_swagger_source ADD COLUMN weight INT NOT NULL DEFAULT 0 AFTER enabled'
    )
);
PREPARE stmt_add_source_weight FROM @add_source_weight;
EXECUTE stmt_add_source_weight;
DEALLOCATE PREPARE stmt_add_source_weight;

SET @add_source_type = (
    SELECT IF(
        EXISTS (
            SELECT 1
            FROM INFORMATION_SCHEMA.COLUMNS
            WHERE TABLE_SCHEMA = @current_schema
              AND TABLE_NAME = 'st_swagger_source'
              AND COLUMN_NAME = 'source_type'
        ),
        'SELECT 1',
        'ALTER TABLE st_swagger_source ADD COLUMN source_type VARCHAR(16) NOT NULL DEFAULT ''STABLE'' AFTER route_prefix'
    )
);
PREPARE stmt_add_source_type FROM @add_source_type;
EXECUTE stmt_add_source_type;
DEALLOCATE PREPARE stmt_add_source_type;

SET @add_cache_policy = (
    SELECT IF(
        EXISTS (
            SELECT 1
            FROM INFORMATION_SCHEMA.COLUMNS
            WHERE TABLE_SCHEMA = @current_schema
              AND TABLE_NAME = 'st_swagger_source'
              AND COLUMN_NAME = 'cache_policy'
        ),
        'SELECT 1',
        'ALTER TABLE st_swagger_source ADD COLUMN cache_policy VARCHAR(16) NOT NULL DEFAULT ''STRICT'' AFTER source_type'
    )
);
PREPARE stmt_add_cache_policy FROM @add_cache_policy;
EXECUTE stmt_add_cache_policy;
DEALLOCATE PREPARE stmt_add_cache_policy;

SET @add_cached_swagger_json = (
    SELECT IF(
        EXISTS (
            SELECT 1
            FROM INFORMATION_SCHEMA.COLUMNS
            WHERE TABLE_SCHEMA = @current_schema
              AND TABLE_NAME = 'st_swagger_source'
              AND COLUMN_NAME = 'cached_swagger_json'
        ),
        'SELECT 1',
        'ALTER TABLE st_swagger_source ADD COLUMN cached_swagger_json LONGTEXT NULL AFTER cache_policy'
    )
);
PREPARE stmt_add_cached_swagger_json FROM @add_cached_swagger_json;
EXECUTE stmt_add_cached_swagger_json;
DEALLOCATE PREPARE stmt_add_cached_swagger_json;

SET @add_cached_at = (
    SELECT IF(
        EXISTS (
            SELECT 1
            FROM INFORMATION_SCHEMA.COLUMNS
            WHERE TABLE_SCHEMA = @current_schema
              AND TABLE_NAME = 'st_swagger_source'
              AND COLUMN_NAME = 'cached_at'
        ),
        'SELECT 1',
        'ALTER TABLE st_swagger_source ADD COLUMN cached_at DATETIME NULL AFTER cached_swagger_json'
    )
);
PREPARE stmt_add_cached_at FROM @add_cached_at;
EXECUTE stmt_add_cached_at;
DEALLOCATE PREPARE stmt_add_cached_at;

SET @add_last_fetch_status = (
    SELECT IF(
        EXISTS (
            SELECT 1
            FROM INFORMATION_SCHEMA.COLUMNS
            WHERE TABLE_SCHEMA = @current_schema
              AND TABLE_NAME = 'st_swagger_source'
              AND COLUMN_NAME = 'last_fetch_status'
        ),
        'SELECT 1',
        'ALTER TABLE st_swagger_source ADD COLUMN last_fetch_status VARCHAR(16) NULL AFTER cached_at'
    )
);
PREPARE stmt_add_last_fetch_status FROM @add_last_fetch_status;
EXECUTE stmt_add_last_fetch_status;
DEALLOCATE PREPARE stmt_add_last_fetch_status;

SET @add_last_fetch_error = (
    SELECT IF(
        EXISTS (
            SELECT 1
            FROM INFORMATION_SCHEMA.COLUMNS
            WHERE TABLE_SCHEMA = @current_schema
              AND TABLE_NAME = 'st_swagger_source'
              AND COLUMN_NAME = 'last_fetch_error'
        ),
        'SELECT 1',
        'ALTER TABLE st_swagger_source ADD COLUMN last_fetch_error TEXT NULL AFTER last_fetch_status'
    )
);
PREPARE stmt_add_last_fetch_error FROM @add_last_fetch_error;
EXECUTE stmt_add_last_fetch_error;
DEALLOCATE PREPARE stmt_add_last_fetch_error;

SET @add_fail_count = (
    SELECT IF(
        EXISTS (
            SELECT 1
            FROM INFORMATION_SCHEMA.COLUMNS
            WHERE TABLE_SCHEMA = @current_schema
              AND TABLE_NAME = 'st_swagger_source'
              AND COLUMN_NAME = 'fail_count'
        ),
        'SELECT 1',
        'ALTER TABLE st_swagger_source ADD COLUMN fail_count INT NOT NULL DEFAULT 0 AFTER last_fetch_error'
    )
);
PREPARE stmt_add_fail_count FROM @add_fail_count;
EXECUTE stmt_add_fail_count;
DEALLOCATE PREPARE stmt_add_fail_count;

SET @add_last_heartbeat_at = (
    SELECT IF(
        EXISTS (
            SELECT 1
            FROM INFORMATION_SCHEMA.COLUMNS
            WHERE TABLE_SCHEMA = @current_schema
              AND TABLE_NAME = 'st_swagger_source'
              AND COLUMN_NAME = 'last_heartbeat_at'
        ),
        'SELECT 1',
        'ALTER TABLE st_swagger_source ADD COLUMN last_heartbeat_at DATETIME NULL AFTER fail_count'
    )
);
PREPARE stmt_add_last_heartbeat_at FROM @add_last_heartbeat_at;
EXECUTE stmt_add_last_heartbeat_at;
DEALLOCATE PREPARE stmt_add_last_heartbeat_at;

SET @add_last_heartbeat_status = (
    SELECT IF(
        EXISTS (
            SELECT 1
            FROM INFORMATION_SCHEMA.COLUMNS
            WHERE TABLE_SCHEMA = @current_schema
              AND TABLE_NAME = 'st_swagger_source'
              AND COLUMN_NAME = 'last_heartbeat_status'
        ),
        'SELECT 1',
        'ALTER TABLE st_swagger_source ADD COLUMN last_heartbeat_status VARCHAR(16) NULL AFTER last_heartbeat_at'
    )
);
PREPARE stmt_add_last_heartbeat_status FROM @add_last_heartbeat_status;
EXECUTE stmt_add_last_heartbeat_status;
DEALLOCATE PREPARE stmt_add_last_heartbeat_status;
