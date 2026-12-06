/**
 * Generated from Rust endpoints by Orval. DO NOT EDIT.
 * Regenerate: npm run api:generate
 */

/**
 * How an endpoint takes a structured reply, best first.
 */
export type JsonMode = typeof JsonMode[keyof typeof JsonMode];


export const JsonMode = {
  json_schema: 'json_schema',
  json_object: 'json_object',
  text: 'text',
} as const;
