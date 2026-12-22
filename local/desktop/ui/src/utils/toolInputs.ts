import type { ToolParameter } from '../api/client';

export function withInputDefaults(fields: ToolParameter[], values: Record<string, unknown>): Record<string, unknown> {
  const input = { ...values };
  for (const field of fields) {
    if (input[field.key] === undefined) {
      if (field.default !== undefined && field.default !== null) input[field.key] = field.default;
      else if (field.type === 'boolean') input[field.key] = false;
    }
  }
  return input;
}
