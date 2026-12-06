/**
 * Generated from Rust endpoints by Orval. DO NOT EDIT.
 * Regenerate: npm run api:generate
 */

/**
 * A provider's test: the URL, model and token given, or the saved ones.
 */
export interface TestRequest {
  /** @nullable */
  model?: string | null;
  /** @nullable */
  token?: string | null;
  /** @nullable */
  url?: string | null;
}
