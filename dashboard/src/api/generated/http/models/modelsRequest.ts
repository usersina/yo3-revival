/**
 * Generated from Rust endpoints by Orval. DO NOT EDIT.
 * Regenerate: npm run api:generate
 */

/**
 * The models a provider lists: the URL and token given, or the saved ones.
 */
export interface ModelsRequest {
  /** @nullable */
  token?: string | null;
  /** @nullable */
  url?: string | null;
}
