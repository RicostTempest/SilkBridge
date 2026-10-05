-- Existing projects created before proxy prefixes were introduced need a
-- stable namespace before the public proxy routes can resolve them.
UPDATE projects
SET proxy_prefix = 'project-' || id
WHERE proxy_prefix IS NULL OR trim(proxy_prefix, '/') = '';

UPDATE projects
SET proxy_prefix = lower(trim(proxy_prefix, '/'))
WHERE proxy_prefix IS NOT NULL;

-- Keep the first occurrence of a legacy duplicate and make the remaining
-- projects addressable without silently sharing a namespace.
UPDATE projects
SET proxy_prefix = proxy_prefix || '-' || id
WHERE proxy_prefix IS NOT NULL
  AND id NOT IN (
    SELECT min(id)
    FROM projects
    WHERE proxy_prefix IS NOT NULL
    GROUP BY proxy_prefix
  );

CREATE UNIQUE INDEX IF NOT EXISTS idx_projects_proxy_prefix_unique
ON projects (lower(trim(proxy_prefix, '/')));
