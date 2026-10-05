export type RequestFilterScope = 'header' | 'body';

export interface RequestFilter {
  id: string;
  path: string;
  enabled: boolean;
}

interface StoredRequestFilter {
  id?: unknown;
  path?: unknown;
  value?: unknown;
  name?: unknown;
  enabled?: unknown;
  active?: unknown;
}

export function parseRequestFilters(raw?: string | null): RequestFilter[] {
  if (!raw) {
    return [];
  }
  try {
    const parsed: unknown = JSON.parse(raw);
    if (!Array.isArray(parsed)) {
      return [];
    }
    return parsed
      .map((item, index) => normalizeStoredFilter(item, index))
      .filter((item): item is RequestFilter => Boolean(item));
  } catch {
    return raw.split(',')
      .map((item, index) => normalizeStoredFilter(item.trim(), index))
      .filter((item): item is RequestFilter => Boolean(item));
  }
}

export function serializeRequestFilters(filters: RequestFilter[]) {
  return JSON.stringify(normalizeRequestFilters(filters));
}

export function normalizeRequestFilters(filters: RequestFilter[]) {
  const seen = new Set<string>();
  return filters
    .map((filter, index) => {
      const path = normalizeRequestFilterPath(filter.path);
      if (!path) {
        return null;
      }
      const key = path.toLowerCase();
      if (seen.has(key)) {
        return null;
      }
      seen.add(key);
      return {
        id: filter.id || `request-filter-${index + 1}`,
        path,
        enabled: filter.enabled !== false
      } satisfies RequestFilter;
    })
    .filter((item): item is RequestFilter => Boolean(item));
}

export function normalizeRequestFilterPath(value: string) {
  const trimmed = value.trim().replace(/\s+/g, '');
  if (!trimmed) {
    return '';
  }
  const withoutPrefix = trimmed.replace(/^\$\.?/, '');
  const segments = withoutPrefix.split('.').filter(Boolean);
  if (!segments.length) {
    return '';
  }
  const scope = segments[0].toLowerCase();
  if (scope === 'headers') {
    segments[0] = 'header';
  } else if (scope !== 'header' && scope !== 'body') {
    // Keep old values usable: a bare name was always a Header filter.
    segments.unshift('header');
  } else {
    segments[0] = scope;
  }
  if ((segments[0] === 'header' || segments[0] === 'body') && segments.length < 2) {
    return '';
  }
  return segments.join('.');
}

export function filterScope(filter: RequestFilter): RequestFilterScope | null {
  const scope = normalizeRequestFilterPath(filter.path).split('.')[0];
  return scope === 'header' || scope === 'body' ? scope : null;
}

export function filterPathSegments(filter: RequestFilter, scope: RequestFilterScope) {
  const normalized = normalizeRequestFilterPath(filter.path).split('.');
  if (normalized[0] !== scope) {
    return [];
  }
  return normalized.slice(1);
}

export function filterHeaderName(filter: RequestFilter) {
  const segments = filterPathSegments(filter, 'header');
  return segments.length === 1 ? segments[0] : '';
}

export function filterBodyValue(value: unknown, filters: RequestFilter[]): unknown {
  const bodyPaths = filters
    .filter((filter) => filter.enabled && filterScope(filter) === 'body')
    .map((filter) => filterPathSegments(filter, 'body'))
    .filter((segments) => segments.length);
  if (!bodyPaths.length) {
    return value;
  }
  return pruneValue(value, bodyPaths, 0);
}

export function hasFilterTarget(value: unknown, filter: RequestFilter) {
  const segments = filterPathSegments(filter, 'body');
  return segments.length > 0 && hasPath(value, segments, 0);
}

export function readFilterTarget(value: unknown, filter: RequestFilter) {
  const segments = filterPathSegments(filter, 'body');
  return segments.length > 0 ? readPath(value, segments, 0) : undefined;
}

export function filterSchemaNode<T extends { name: string; path?: string; children?: T[] }>(node: T | null, filters: RequestFilter[]): T | null {
  if (!node) {
    return null;
  }
  const bodyPaths = filters
    .filter((filter) => filter.enabled && filterScope(filter) === 'body')
    .map((filter) => filterPathSegments(filter, 'body'))
    .filter((segments) => segments.length);
  if (!bodyPaths.length) {
    return node;
  }
  const rootPath = node.path?.startsWith('body.') ? node.path.slice('body.'.length).split('.') : [];
  return pruneSchemaNode(node, bodyPaths, rootPath);
}

function normalizeStoredFilter(value: unknown, index: number): RequestFilter | null {
  if (typeof value === 'string') {
    const path = normalizeRequestFilterPath(value);
    return path ? { id: `request-filter-${index + 1}`, path, enabled: true } : null;
  }
  if (!value || typeof value !== 'object') {
    return null;
  }
  const item = value as StoredRequestFilter;
  const candidate = typeof item.path === 'string' ? item.path : typeof item.value === 'string' ? item.value : item.name;
  if (typeof candidate !== 'string') {
    return null;
  }
  const path = normalizeRequestFilterPath(candidate);
  return path
    ? { id: typeof item.id === 'string' && item.id ? item.id : `request-filter-${index + 1}`, path, enabled: item.enabled !== false && item.active !== false }
    : null;
}

function pruneValue(value: unknown, paths: string[][], depth: number): unknown {
  if (Array.isArray(value)) {
    return value.map((item) => pruneValue(item, paths, depth));
  }
  if (!value || typeof value !== 'object') {
    return value;
  }
  const result: Record<string, unknown> = {};
  for (const [key, child] of Object.entries(value)) {
    const matchingPaths = paths.filter((segments) => segments[depth]?.toLowerCase() === key.toLowerCase());
    if (matchingPaths.some((segments) => segments.length === depth + 1)) {
      continue;
    }
    result[key] = matchingPaths.length ? pruneValue(child, matchingPaths, depth + 1) : child;
  }
  return result;
}

function hasPath(value: unknown, segments: string[], depth: number): boolean {
  if (depth >= segments.length) {
    return true;
  }
  if (Array.isArray(value)) {
    return value.some((item) => hasPath(item, segments, depth));
  }
  if (!value || typeof value !== 'object') {
    return false;
  }
  const key = Object.keys(value).find((candidate) => candidate.toLowerCase() === segments[depth].toLowerCase());
  return key ? hasPath((value as Record<string, unknown>)[key], segments, depth + 1) : false;
}

function readPath(value: unknown, segments: string[], depth: number): unknown {
  if (depth >= segments.length) {
    return value;
  }
  if (Array.isArray(value)) {
    return value.map((item) => readPath(item, segments, depth)).filter((item) => item !== undefined);
  }
  if (!value || typeof value !== 'object') {
    return undefined;
  }
  const key = Object.keys(value).find((candidate) => candidate.toLowerCase() === segments[depth].toLowerCase());
  return key ? readPath((value as Record<string, unknown>)[key], segments, depth + 1) : undefined;
}

function pruneSchemaNode<T extends { name: string; path?: string; children?: T[] }>(node: T, paths: string[][], prefix: string[]): T | null {
  const children = node.children ?? [];
  const nextChildren = children.filter((child) => {
    const matchingPaths = paths.filter((segments) => segments[prefix.length]?.toLowerCase() === child.name.toLowerCase());
    return !matchingPaths.some((segments) => segments.length === prefix.length + 1);
  }).map((child) => {
    const matchingPaths = paths.filter((segments) => segments[prefix.length]?.toLowerCase() === child.name.toLowerCase());
    return matchingPaths.length ? pruneSchemaNode(child, paths, [...prefix, child.name]) : child;
  }).filter((child): child is T => Boolean(child));
  return { ...node, ...(children.length ? { children: nextChildren } : {}) };
}
