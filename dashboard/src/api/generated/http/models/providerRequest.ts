/**
 * Generated from Rust endpoints by Orval. DO NOT EDIT.
 * Regenerate: npm run api:generate
 */

/**
 * A change to the provider.
 */
export type ProviderRequest = {
  kind: 'set';
  model: string;
  /** @nullable */
  token?: string | null;
  url: string;
} | {
  kind: 'clear';
};
